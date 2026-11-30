#!/usr/bin/env python3
"""Unit tests for scripts/bump-version.py."""

from __future__ import annotations

import importlib.util
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
SCRIPT_PATH = Path(__file__).resolve().parent / "bump-version.py"
SPEC = importlib.util.spec_from_file_location("bump_version", SCRIPT_PATH)
assert SPEC and SPEC.loader
MOD = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MOD
SPEC.loader.exec_module(MOD)


class BumpVersionTest(unittest.TestCase):
    def test_semver_bumps_and_version_codes(self) -> None:
        v = MOD.SemVer.parse("0.6.0")
        self.assertEqual(v.version_code, 6_000_000)
        self.assertEqual(v.bump("patch").version_name, "0.6.1")
        self.assertEqual(v.bump("patch").version_code, 6_010_000)
        self.assertEqual(v.bump("minor").version_name, "0.7.0")
        self.assertEqual(v.bump("minor").version_code, 7_000_000)
        self.assertEqual(v.bump("major").version_name, "1.0.0")
        self.assertEqual(v.bump("major").version_code, 100_000_000)

    def test_apply_updates_all_four_files_in_temp_copy(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "android-app" / "app").mkdir(parents=True)
            (root / "docs" / "fdroid").mkdir(parents=True)
            shutil.copy2(REPO_ROOT / "Cargo.toml", root / "Cargo.toml")
            shutil.copy2(REPO_ROOT / "Cargo.lock", root / "Cargo.lock")
            shutil.copy2(
                REPO_ROOT / "android-app" / "app" / "build.gradle.kts",
                root / "android-app" / "app" / "build.gradle.kts",
            )
            shutil.copy2(
                REPO_ROOT / "docs" / "fdroid" / "dev.nythe.app.yml",
                root / "docs" / "fdroid" / "dev.nythe.app.yml",
            )
            for member in ("rust-core", "crates/nythe-domain", "crates/nythe-utils", "crates/nythe-security", "crates/nythe-network", "crates/nythe-application", "crates/nythe-runtime"):
                (root / member).mkdir(parents=True)
                shutil.copy2(REPO_ROOT / member / "Cargo.toml", root / member / "Cargo.toml")

            crates = MOD.discover_workspace_crate_names(root)
            self.assertEqual(len(crates), 7)

            target = MOD.SemVer.parse("0.6.1")
            MOD.update_gradle_file(root / "android-app" / "app" / "build.gradle.kts", target)
            MOD.update_cargo_toml(root / "Cargo.toml", target)
            updated = MOD.update_cargo_lock(root / "Cargo.lock", crates, target)
            MOD.update_fdroid_metadata(root / "docs" / "fdroid" / "dev.nythe.app.yml", target)

            self.assertEqual(updated, 7)
            parsed_ver, parsed_code = MOD.read_current_version(root)
            self.assertEqual(parsed_ver.version_name, "0.6.1")
            self.assertEqual(parsed_code, 6_010_000)
            self.assertIn('version = "0.6.1"', (root / "Cargo.toml").read_text(encoding="utf-8"))
            self.assertIn("CurrentVersion: 0.6.1", (root / "docs" / "fdroid" / "dev.nythe.app.yml").read_text(encoding="utf-8"))
            self.assertIn("CurrentVersionCode: 6010000", (root / "docs" / "fdroid" / "dev.nythe.app.yml").read_text(encoding="utf-8"))
            self.assertIn("commit: v0.6.1", (root / "docs" / "fdroid" / "dev.nythe.app.yml").read_text(encoding="utf-8"))

    def test_auto_bump_inference_from_git_history(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            def git(*args: str) -> None:
                subprocess.run(["git", *args], cwd=str(repo), check=True, capture_output=True)

            git("init")
            git("config", "user.name", "Tester")
            git("config", "user.email", "test@nythe.app")
            (repo / "a.txt").write_text("1", encoding="utf-8")
            git("add", ".")
            git("commit", "-m", "feat: initial release")
            git("tag", "v0.6.0")

            # Fix commit -> patch
            (repo / "a.txt").write_text("2", encoding="utf-8")
            git("add", ".")
            git("commit", "-m", "fix(ui): resolve layout glitch")
            kind, _ = MOD.infer_auto_bump(repo, "v0.6.0")
            self.assertEqual(kind, "patch")

            # Feat commit -> minor
            (repo / "a.txt").write_text("3", encoding="utf-8")
            git("add", ".")
            git("commit", "-m", "feat(aliases): add domain badge")
            kind, _ = MOD.infer_auto_bump(repo, "v0.6.0")
            self.assertEqual(kind, "minor")

            # Breaking commit -> major
            (repo / "a.txt").write_text("4", encoding="utf-8")
            git("add", ".")
            git("commit", "-m", "feat(core)!: new backup format")
            kind, _ = MOD.infer_auto_bump(repo, "v0.6.0")
            self.assertEqual(kind, "major")


if __name__ == "__main__":
    unittest.main()
