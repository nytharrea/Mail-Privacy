#!/usr/bin/env python3
"""Generate structured, categorized Markdown release notes for Nythe Android releases.

Reads commit history between the previous stable v* tag and the target commit,
optionally prepends curated Highlights from CHANGELOG.md, appends an APK selection
table with real file sizes from dist-apks/, and embeds collapsible SHA-256
verification metadata. Uses only the Python standard library.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

CONVENTIONAL_RE = re.compile(
    r"^(?P<kind>[a-zA-Z]+)(?:\((?P<scope>[^)]+)\))?(?P<breaking>!)?:\s*(?P<desc>.+)$"
)
SEMVER_TAG_RE = re.compile(r"^v\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$")

CATEGORY_ORDER = [
    ("features", "✨ Features & Improvements"),
    ("ui", "🎨 UI, Theme & Ergonomics"),
    ("fixes", "🐛 Bug Fixes"),
    ("security", "🔒 Security & Privacy"),
    ("core", "🦀 Rust Core & Architecture"),
    ("maintenance", "🧰 Maintenance, Tests & CI"),
]

APK_HINTS = [
    ("arm64-v8a", "**Most modern Android phones (Recommended)** — smallest download"),
    ("universal", "All Android architectures in one APK (if unsure)"),
    ("armeabi-v7a", "Older 32-bit ARM Android devices"),
    ("x86_64", "64-bit x86 emulators, ChromeOS & x86 tablets"),
    ("x86", "32-bit x86 emulators & legacy devices"),
]


@dataclass(frozen=True)
class CommitEntry:
    sha: str
    short_sha: str
    subject: str
    category: str
    scope: str | None
    description: str
    breaking: bool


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


def find_previous_stable_tag(current_tag: str, cwd: Path) -> str | None:
    raw = run_git(["tag", "-l", "v*", "--sort=-v:refname"], cwd)
    if not raw:
        return None
    for line in raw.splitlines():
        tag = line.strip()
        if not tag or tag == current_tag:
            continue
        if SEMVER_TAG_RE.match(tag):
            return tag
    return None


def normalize_scope(raw_scope: str | None) -> str | None:
    if not raw_scope:
        return None
    parts = [p.strip() for p in raw_scope.split(",") if p.strip()]
    if not parts:
        return None
    formatted = []
    for part in parts:
        low = part.lower()
        if low in {"ui", "ci", "api", "pgp", "totp", "otp", "dns", "abi"}:
            formatted.append(low.upper())
        elif low == "uniffi":
            formatted.append("UniFFI")
        else:
            formatted.append(part.replace("-", " ").replace("_", " ").title())
    return " & ".join(formatted)


def capitalize_first(text: str) -> str:
    clean = text.strip()
    if not clean:
        return clean
    if clean[0].islower():
        return clean[0].upper() + clean[1:]
    return clean


def classify_commit(sha: str, subject: str) -> CommitEntry:
    clean_subject = subject.strip()
    match = CONVENTIONAL_RE.match(clean_subject)
    scope: str | None = None
    breaking = False
    description = clean_subject

    if match:
        kind = match.group("kind").lower()
        raw_scope = match.group("scope")
        scope = normalize_scope(raw_scope)
        breaking = bool(match.group("breaking"))
        description = capitalize_first(match.group("desc"))
        scope_low = (raw_scope or "").lower()

        if kind in {"fix", "bugfix"}:
            category = "fixes"
        elif kind in {"security", "sec"}:
            category = "security"
        elif kind in {"style"} or (
            kind == "feat"
            and any(k in scope_low for k in ("ui", "theme", "icon", "splash", "design"))
        ):
            category = "ui"
        elif kind == "feat":
            category = "features"
        elif kind in {"refactor", "perf"}:
            category = "core"
        elif kind in {"test", "tests", "ci", "build", "chore", "docs", "deps"}:
            category = "maintenance"
        else:
            category = "features"
    else:
        low = clean_subject.lower()
        description = capitalize_first(clean_subject)
        if low.startswith("bump ") or any(
            k in low
            for k in (
                "mocktransport",
                "ci ",
                "cargo.lock",
                "dependabot",
                "unit test",
                "no-default-features",
            )
        ):
            category = "maintenance"
        elif any(
            k in low
            for k in (
                "fix ",
                "fixes ",
                "fixed ",
                "bug",
                "crash",
                "freeze",
                "hang",
                "eliminate blank",
            )
        ):
            category = "fixes"
        elif any(
            k in low
            for k in (
                "security",
                "tos",
                "trademark",
                "hardening",
                "pgp",
                "totp",
                "webauthn",
                "passkey",
                "encrypt",
            )
        ):
            category = "security"
        elif any(
            k in low
            for k in (
                "modularize",
                "refactor",
                "rust-dominant",
                "rust-first",
                "uniffi",
                "schema",
            )
        ):
            category = "core"
        elif any(
            k in low
            for k in (
                "redesign",
                "icon",
                "splash",
                "theme",
                "amoled",
                "color",
                "palette",
                "overview",
                "top bar",
                "login screen",
                "ui",
            )
        ):
            category = "ui"
        elif any(k in low for k in ("readme", "docs", "callout", "workflow")):
            category = "maintenance"
        else:
            category = "features"

    return CommitEntry(
        sha=sha,
        short_sha=sha[:7],
        subject=clean_subject,
        category=category,
        scope=scope,
        description=description,
        breaking=breaking,
    )


def collect_commits(prev_tag: str | None, target_ref: str, cwd: Path) -> list[CommitEntry]:
    rev_range = f"{prev_tag}..{target_ref}" if prev_tag else target_ref
    raw = run_git(
        ["log", "--no-merges", "--format=%H%x1f%s%x1e", rev_range],
        cwd,
    )
    if not raw:
        return []

    seen_subjects: set[str] = set()
    entries: list[CommitEntry] = []
    for record in raw.split("\x1e"):
        record = record.strip()
        if not record or "\x1f" not in record:
            continue
        sha, subject = record.split("\x1f", 1)
        sha = sha.strip()
        subject = subject.strip()
        if not sha or not subject:
            continue
        # Skip noisy placeholder and self-generated release bump commits
        if subject.lower() in {"new update", "wip", "update"}:
            continue
        if re.match(
            r"^chore\(release\):\s*(?:bump version|release)\s+v\d+\.\d+\.\d+",
            subject,
            re.IGNORECASE,
        ):
            continue
        norm_key = subject.lower()
        if norm_key in seen_subjects:
            continue
        seen_subjects.add(norm_key)
        entries.append(classify_commit(sha, subject))
    return entries


def extract_changelog_highlights(changelog_path: Path, version_name: str) -> str | None:
    if not changelog_path.is_file():
        return None
    text = changelog_path.read_text(encoding="utf-8")
    target = version_name.lstrip("v")
    heading_re = re.compile(
        rf"^##[ \t]+\[?v?{re.escape(target)}\]?(?:[ \t]+[-—].*)?$",
        re.MULTILINE,
    )
    match = heading_re.search(text)
    if not match:
        return None
    rest = text[match.end() :]
    next_heading = re.search(r"^##\s+", rest, re.MULTILINE)
    section = rest[: next_heading.start()] if next_heading else rest
    cleaned = section.strip()
    return cleaned or None


def format_size_mb(size_bytes: int) -> str:
    return f"{size_bytes / (1024 * 1024):.1f} MB"


def build_apk_table(apk_dir: Path | None) -> list[str]:
    rows: list[str] = []
    if apk_dir and apk_dir.is_dir():
        apk_files = sorted(apk_dir.glob("*.apk"), key=lambda p: p.name)
        matched: set[str] = set()
        for abi, hint in APK_HINTS:
            for apk in apk_files:
                if apk.name in matched:
                    continue
                if f"-{abi}-" in apk.name or apk.name.endswith(f"-{abi}.apk"):
                    rows.append(
                        f"| `{apk.name}` | {format_size_mb(apk.stat().st_size)} | {hint} |"
                    )
                    matched.add(apk.name)
        for apk in apk_files:
            if apk.name not in matched:
                rows.append(
                    f"| `{apk.name}` | {format_size_mb(apk.stat().st_size)} | Android release APK |"
                )

    if rows:
        return [
            "### 📱 Which APK should I download?",
            "",
            "| File | Size | Best For |",
            "|---|---|---|",
            *rows,
        ]

    return [
        "### 📱 Which APK should I download?",
        "",
        "| File | Best For |",
        "|---|---|",
        "| `app-arm64-v8a-release.apk` | **Most modern Android phones (Recommended)** — smallest download |",
        "| `app-universal-release.apk` | All Android architectures in one APK (if unsure) |",
        "| `app-armeabi-v7a-release.apk` | Older 32-bit ARM Android devices |",
        "| `app-x86_64-release.apk` | 64-bit x86 emulators, ChromeOS & x86 tablets |",
        "| `app-x86-release.apk` | 32-bit x86 emulators & legacy devices |",
    ]


def render_release_notes(
    *,
    tag: str,
    version_name: str,
    version_code: str,
    commit_sha: str,
    repo: str,
    prev_tag: str | None,
    commits: list[CommitEntry],
    highlights: str | None,
    apk_dir: Path | None,
    cert_sha256: str | None,
    is_prerelease: bool,
) -> str:
    lines: list[str] = []
    if is_prerelease:
        lines.append("> **Pre-Release** — early preview build for testing.")
        lines.append("")

    if highlights:
        lines.append("## Highlights")
        lines.append("")
        lines.append(highlights)
        lines.append("")

    grouped: dict[str, list[CommitEntry]] = {key: [] for key, _ in CATEGORY_ORDER}
    for entry in commits:
        grouped.setdefault(entry.category, []).append(entry)

    user_facing_present = any(
        grouped.get(key) for key, _ in CATEGORY_ORDER if key != "maintenance"
    )
    maint_entries = grouped.get("maintenance", [])

    if user_facing_present or maint_entries:
        scope_note = (
            f"Changes since `{prev_tag}`" if prev_tag else f"Included in `{tag}`"
        )
        lines.append(f"## What's Changed ({scope_note})")
        lines.append("")

        for key, heading in CATEGORY_ORDER:
            items = grouped.get(key, [])
            if not items or key == "maintenance":
                continue
            lines.append(f"### {heading}")
            for item in items:
                prefix = "**BREAKING:** " if item.breaking else ""
                scope_prefix = f"**{item.scope}:** " if item.scope else ""
                link = f"[`{item.short_sha}`](https://github.com/{repo}/commit/{item.sha})"
                lines.append(f"- {prefix}{scope_prefix}{item.description} ({link})")
            lines.append("")

        if maint_entries:
            lines.append("<details>")
            lines.append(
                f"<summary>🧰 Maintenance, Tests & CI ({len(maint_entries)} updates)</summary>"
            )
            lines.append("")
            for item in maint_entries:
                scope_prefix = f"**{item.scope}:** " if item.scope else ""
                link = f"[`{item.short_sha}`](https://github.com/{repo}/commit/{item.sha})"
                lines.append(f"- {scope_prefix}{item.description} ({link})")
            lines.append("")
            lines.append("</details>")
            lines.append("")

    lines.extend(build_apk_table(apk_dir))
    lines.append("")

    checksums_text: str | None = None
    if apk_dir and (apk_dir / "SHA256SUMS.txt").is_file():
        checksums_text = (apk_dir / "SHA256SUMS.txt").read_text(encoding="utf-8").strip()

    lines.append("<details>")
    lines.append("<summary>🔐 Verification (SHA-256 Checksums & Signing Certificate)</summary>")
    lines.append("")
    lines.append(
        f"**Build:** `{version_name}` (`versionCode {version_code}`) · 16 KB page-aligned · Signed"
    )
    lines.append("")
    if cert_sha256:
        lines.append(f"**APK Signing Certificate SHA-256:** `{cert_sha256.strip()}`")
        lines.append("")
    if checksums_text:
        lines.append("```text")
        lines.append(checksums_text)
        lines.append("```")
        lines.append("")
    lines.append("Verify locally after download:")
    lines.append("```bash")
    lines.append("sha256sum -c SHA256SUMS.txt --ignore-missing")
    lines.append(f"gh attestation verify app-arm64-v8a-release.apk --repo {repo}")
    lines.append(f"gh attestation verify app-arm64-v8a-release.apk --repo {repo} --predicate-type https://spdx.dev/Document")
    lines.append("```")
    lines.append("")
    lines.append("</details>")
    lines.append("")

    if prev_tag:
        lines.append(
            f"**Full Changelog:** https://github.com/{repo}/compare/{prev_tag}...{tag}"
        )
    else:
        lines.append(
            f"**Commit History:** https://github.com/{repo}/commits/{tag}"
        )

    return "\n".join(lines).strip() + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate Nythe Android release notes.")
    parser.add_argument("--tag", required=True, help="Release tag (e.g. v0.6.0)")
    parser.add_argument("--version-name", required=True, help="Android versionName (e.g. 0.6.0)")
    parser.add_argument("--version-code", required=True, help="Android versionCode (e.g. 6000000)")
    parser.add_argument("--commit", default="HEAD", help="Commit SHA or ref")
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", "nytharrea/Nythe"))
    parser.add_argument("--prev-tag", default="", help="Override previous release tag")
    parser.add_argument("--changelog", default="CHANGELOG.md", help="Path to CHANGELOG.md")
    parser.add_argument("--apk-dir", default="", help="Directory containing built APKs and SHA256SUMS.txt")
    parser.add_argument("--cert-sha256", default="", help="APK signing certificate SHA-256")
    parser.add_argument("--prerelease", action="store_true", help="Mark banner as Pre-Release")
    parser.add_argument("--output", default="-", help="Output markdown path or '-' for stdout")
    args = parser.parse_args()

    cwd = Path.cwd()
    resolved_sha = run_git(["rev-parse", args.commit], cwd) or args.commit
    prev_tag = args.prev_tag.strip() or find_previous_stable_tag(args.tag, cwd)
    commits = collect_commits(prev_tag, resolved_sha, cwd)
    highlights = extract_changelog_highlights(Path(args.changelog), args.version_name)
    apk_dir = Path(args.apk_dir) if args.apk_dir else None

    is_pre = args.prerelease or ("-" in args.tag.lstrip("v"))
    notes = render_release_notes(
        tag=args.tag,
        version_name=args.version_name,
        version_code=args.version_code,
        commit_sha=resolved_sha,
        repo=args.repo,
        prev_tag=prev_tag,
        commits=commits,
        highlights=highlights,
        apk_dir=apk_dir,
        cert_sha256=args.cert_sha256.strip() or None,
        is_prerelease=is_pre,
    )

    if args.output == "-":
        sys.stdout.write(notes)
    else:
        Path(args.output).write_text(notes, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
