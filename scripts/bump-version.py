#!/usr/bin/env python3
"""Bump Nythe Android & Rust workspace versions consistently across all tracked files.

Supports:
  - current : keep current version unchanged
  - patch   : X.Y.(Z+1)
  - minor   : X.(Y+1).0
  - major   : (X+1).0.0
  - auto    : infer patch/minor/major from Conventional Commits since last v* tag
  - X.Y.Z   : explicit SemVer version (optional leading 'v')

Updates:
  - android-app/app/build.gradle.kts (baseVersionName, baseVersionCode)
  - Cargo.toml ([workspace.package] version)
  - Cargo.lock (workspace member package versions only; zero external changes)
  - docs/fdroid/dev.nythe.app.yml (Builds entry + CurrentVersion/CurrentVersionCode)
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

SEMVER_RE = re.compile(r"^v?(?P<major>0|[1-9]\d*)\.(?P<minor>0|[1-9]\d*)\.(?P<patch>0|[1-9]\d*)$")
SEMVER_TAG_RE = re.compile(r"^v\d+\.\d+\.\d+$")
BREAKING_HEADER_RE = re.compile(r"^[a-zA-Z]+(?:\([^)]+\))?!:")
FEAT_HEADER_RE = re.compile(r"^feat(?:\([^)]+\))?:")


@dataclass(frozen=True, order=True)
class SemVer:
    major: int
    minor: int
    patch: int

    @classmethod
    def parse(cls, raw: str) -> "SemVer":
        match = SEMVER_RE.match(raw.strip())
        if not match:
            raise ValueError(f"Invalid SemVer version: '{raw}' (expected X.Y.Z)")
        major = int(match.group("major"))
        minor = int(match.group("minor"))
        patch = int(match.group("patch"))
        if minor >= 100 or patch >= 100:
            raise ValueError(
                f"minor ({minor}) and patch ({patch}) must each be < 100 for versionCode monotonicity"
            )
        return cls(major, minor, patch)

    @property
    def version_name(self) -> str:
        return f"{self.major}.{self.minor}.{self.patch}"

    @property
    def tag_name(self) -> str:
        return f"v{self.version_name}"

    @property
    def version_code(self) -> int:
        return self.major * 100_000_000 + self.minor * 1_000_000 + self.patch * 10_000

    def bump(self, kind: str) -> "SemVer":
        if kind == "patch":
            if self.patch + 1 >= 100:
                raise ValueError("Patch component reached 99; bump minor instead.")
            return SemVer(self.major, self.minor, self.patch + 1)
        if kind == "minor":
            if self.minor + 1 >= 100:
                raise ValueError("Minor component reached 99; bump major instead.")
            return SemVer(self.major, self.minor + 1, 0)
        if kind == "major":
            return SemVer(self.major + 1, 0, 0)
        raise ValueError(f"Unknown bump kind: {kind}")


def run_git(args: list[str], cwd: Path) -> str:
    proc = subprocess.run(
        ["git", *args],
        cwd=str(cwd),
        check=False,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        return ""
    return proc.stdout.strip()


def find_latest_stable_tag(cwd: Path) -> str | None:
    raw = run_git(["tag", "-l", "v*", "--sort=-v:refname"], cwd)
    for line in raw.splitlines():
        tag = line.strip()
        if SEMVER_TAG_RE.match(tag):
            return tag
    return None


def infer_auto_bump(cwd: Path, prev_tag: str | None) -> tuple[str, str]:
    if not prev_tag:
        return ("current", "no prior stable v* tag; publishing current version")

    raw = run_git(["log", "--no-merges", "--format=%s%x1f%b%x1e", f"{prev_tag}..HEAD"], cwd)
    if not raw.strip():
        return ("current", f"no new commits since {prev_tag}")

    has_breaking = False
    has_feat = False
    commit_count = 0
    for record in raw.split("\x1e"):
        record = record.strip()
        if not record:
            continue
        subject, body = (record.split("\x1f", 1) + [""])[:2]
        subject = subject.strip()
        body = body.strip()
        if not subject:
            continue
        if re.match(r"^chore\(release\):\s*(?:bump version|release)\s+v", subject, re.IGNORECASE):
            continue
        commit_count += 1
        if BREAKING_HEADER_RE.match(subject) or "BREAKING CHANGE:" in body or "BREAKING-CHANGE:" in body:
            has_breaking = True
        elif FEAT_HEADER_RE.match(subject):
            has_feat = True

    if commit_count == 0:
        return ("current", f"only release metadata commits since {prev_tag}")
    if has_breaking:
        return ("major", f"detected breaking change among {commit_count} commit(s) since {prev_tag}")
    if has_feat:
        return ("minor", f"detected feat commit among {commit_count} commit(s) since {prev_tag}")
    return ("patch", f"{commit_count} fix/maintenance commit(s) since {prev_tag}")


def read_current_version(repo_root: Path) -> tuple[SemVer, int]:
    gradle_path = repo_root / "android-app" / "app" / "build.gradle.kts"
    gradle_text = gradle_path.read_text(encoding="utf-8")
    name_m = re.search(r'val baseVersionName = "([^"]+)"', gradle_text)
    code_m = re.search(r"val baseVersionCode = (\d+)", gradle_text)
    if not name_m or not code_m:
        raise RuntimeError(f"Could not parse baseVersionName/baseVersionCode in {gradle_path}")
    return SemVer.parse(name_m.group(1)), int(code_m.group(1))


def discover_workspace_crate_names(repo_root: Path) -> set[str]:
    root_cargo = tomllib.loads((repo_root / "Cargo.toml").read_text(encoding="utf-8"))
    members = root_cargo.get("workspace", {}).get("members", [])
    names: set[str] = set()
    for member in members:
        member_toml = repo_root / member / "Cargo.toml"
        if member_toml.is_file():
            pkg = tomllib.loads(member_toml.read_text(encoding="utf-8")).get("package", {})
            if "name" in pkg:
                names.add(str(pkg["name"]))
    return names


def update_gradle_file(gradle_path: Path, new_ver: SemVer) -> None:
    text = gradle_path.read_text(encoding="utf-8")
    text, n_code = re.subn(
        r"(val baseVersionCode = )\d+",
        rf"\g<1>{new_ver.version_code}",
        text,
        count=1,
    )
    text, n_name = re.subn(
        r'(val baseVersionName = ")[^"]+(")',
        rf"\g<1>{new_ver.version_name}\g<2>",
        text,
        count=1,
    )
    if n_code != 1 or n_name != 1:
        raise RuntimeError(f"Failed to update baseVersionCode/baseVersionName in {gradle_path}")
    gradle_path.write_text(text, encoding="utf-8")


def update_cargo_toml(cargo_path: Path, new_ver: SemVer) -> None:
    text = cargo_path.read_text(encoding="utf-8")
    pattern = re.compile(r'(\[workspace\.package\][^\[]*?^version\s*=\s*")[^"]+(")', re.MULTILINE | re.DOTALL)
    updated, count = pattern.subn(rf"\g<1>{new_ver.version_name}\g<2>", text, count=1)
    if count != 1:
        raise RuntimeError(f"Failed to update [workspace.package] version in {cargo_path}")
    cargo_path.write_text(updated, encoding="utf-8")


def update_cargo_lock(lock_path: Path, workspace_crates: set[str], new_ver: SemVer) -> int:
    if not lock_path.is_file():
        return 0
    lines = lock_path.read_text(encoding="utf-8").splitlines(keepends=True)
    in_package = False
    current_crate: str | None = None
    updated_count = 0

    for idx, line in enumerate(lines):
        stripped = line.strip()
        if stripped == "[[package]]":
            in_package = True
            current_crate = None
            continue
        if in_package and stripped.startswith("name = "):
            m = re.match(r'^name = "([^"]+)"$', stripped)
            current_crate = m.group(1) if m else None
            continue
        if in_package and current_crate in workspace_crates and stripped.startswith("version = "):
            lines[idx] = f'version = "{new_ver.version_name}"\n'
            updated_count += 1
            current_crate = None
            in_package = False

    if updated_count != len(workspace_crates):
        raise RuntimeError(
            f"Expected to update {len(workspace_crates)} workspace crates in {lock_path}, updated {updated_count}"
        )
    lock_path.write_text("".join(lines), encoding="utf-8")
    return updated_count


def update_fdroid_metadata(fdroid_path: Path, new_ver: SemVer) -> None:
    if not fdroid_path.is_file():
        return
    text = fdroid_path.read_text(encoding="utf-8")
    text = re.sub(
        r"(  - versionName:\s*)\S+",
        rf"\g<1>{new_ver.version_name}",
        text,
        count=1,
    )
    text = re.sub(
        r"(    versionCode:\s*)\d+",
        rf"\g<1>{new_ver.version_code}",
        text,
        count=1,
    )
    text = re.sub(
        r"(    commit:\s*)v\S+",
        rf"\g<1>{new_ver.tag_name}",
        text,
        count=1,
    )
    text = re.sub(
        r"(^CurrentVersion:\s*)\S+",
        rf"\g<1>{new_ver.version_name}",
        text,
        count=1,
        flags=re.MULTILINE,
    )
    text = re.sub(
        r"(^CurrentVersionCode:\s*)\d+",
        rf"\g<1>{new_ver.version_code}",
        text,
        count=1,
        flags=re.MULTILINE,
    )
    fdroid_path.write_text(text, encoding="utf-8")


def resolve_target_version(
    repo_root: Path,
    current: SemVer,
    mode: str,
) -> tuple[SemVer, str]:
    clean = mode.strip().lower()
    if clean == "current":
        return current, "keeping current version"
    if clean in {"patch", "minor", "major"}:
        return current.bump(clean), f"explicit {clean} bump"
    if clean == "auto":
        prev_tag = find_latest_stable_tag(repo_root)
        inferred, reason = infer_auto_bump(repo_root, prev_tag)
        if inferred == "current":
            return current, reason
        base = SemVer.parse(prev_tag) if prev_tag and SemVer.parse(prev_tag) > current else current
        return base.bump(inferred), f"auto ({inferred}): {reason}"
    explicit = SemVer.parse(mode)
    if explicit < current:
        raise ValueError(
            f"Target version {explicit.version_name} is lower than current version {current.version_name}"
        )
    return explicit, "explicit SemVer target"


def main() -> int:
    parser = argparse.ArgumentParser(description="Bump Nythe Android + Rust workspace versions.")
    parser.add_argument(
        "target",
        help="Bump strategy: current | auto | patch | minor | major | X.Y.Z",
    )
    parser.add_argument("--dry-run", action="store_true", help="Compute next version without editing files")
    parser.add_argument("--repo-root", default=".", help="Path to repository root")
    parser.add_argument("--github-output", default="", help="Optional GITHUB_OUTPUT file path")
    args = parser.parse_args()

    repo_root = Path(args.repo_root).resolve()
    current, _ = read_current_version(repo_root)
    next_ver, reason = resolve_target_version(repo_root, current, args.target)
    changed = next_ver != current

    if changed and not args.dry_run:
        crates = discover_workspace_crate_names(repo_root)
        update_gradle_file(repo_root / "android-app" / "app" / "build.gradle.kts", next_ver)
        update_cargo_toml(repo_root / "Cargo.toml", next_ver)
        update_cargo_lock(repo_root / "Cargo.lock", crates, next_ver)
        update_fdroid_metadata(repo_root / "docs" / "fdroid" / "dev.nythe.app.yml", next_ver)

    print(
        f"Version: {current.version_name} ({current.version_code}) -> "
        f"{next_ver.version_name} ({next_ver.version_code}) "
        f"[changed={'true' if changed else 'false'}; {reason}]"
    )

    if args.github_output:
        with open(args.github_output, "a", encoding="utf-8") as fh:
            fh.write(f"version_name={next_ver.version_name}\n")
            fh.write(f"version_code={next_ver.version_code}\n")
            fh.write(f"tag_name={next_ver.tag_name}\n")
            fh.write(f"changed={'true' if changed else 'false'}\n")
            fh.write(f"bump_reason={reason}\n")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
