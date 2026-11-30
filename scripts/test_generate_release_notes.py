#!/usr/bin/env python3
"""Unit tests for scripts/generate-release-notes.py."""

from __future__ import annotations

import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT_PATH = Path(__file__).resolve().parent / "generate-release-notes.py"
SPEC = importlib.util.spec_from_file_location("generate_release_notes", SCRIPT_PATH)
assert SPEC and SPEC.loader
MOD = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MOD
SPEC.loader.exec_module(MOD)


class ReleaseNotesGeneratorTest(unittest.TestCase):
    def test_conventional_commit_classification(self) -> None:
        ui = MOD.classify_commit(
            "2ec4b34abcd",
            "feat(ui,theme): implement icon-synced AMOLED palettes",
        )
        self.assertEqual(ui.category, "ui")
        self.assertEqual(ui.scope, "UI & Theme")
        self.assertEqual(ui.description, "Implement icon-synced AMOLED palettes")

        feat = MOD.classify_commit(
            "f5d3ea9abcd",
            "feat(settings): add inline recipient creation",
        )
        self.assertEqual(feat.category, "features")
        self.assertEqual(feat.scope, "Settings")

        fix = MOD.classify_commit("1111111abcd", "fix(auth): prevent token loop")
        self.assertEqual(fix.category, "fixes")
        self.assertEqual(fix.scope, "Auth")

        maint = MOD.classify_commit("2222222abcd", "test(ci): add no-default-features matrix")
        self.assertEqual(maint.category, "maintenance")

    def test_freeform_commit_classification(self) -> None:
        self.assertEqual(
            MOD.classify_commit("aaaaaaa", "Bump gradle-wrapper from 9.9.1 to 9.9.2").category,
            "maintenance",
        )
        self.assertEqual(
            MOD.classify_commit("bbbbbbb", "Fix splash hang and double-splash jump").category,
            "fixes",
        )
        self.assertEqual(
            MOD.classify_commit("ccccccc", "Rebrand app to Nythe and resolve ToS trademark risks").category,
            "security",
        )
        self.assertEqual(
            MOD.classify_commit("ddddddd", "Add 5 switchable launcher icons and splash").category,
            "ui",
        )

    def test_changelog_extraction_and_rendering(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            changelog = tmp_path / "CHANGELOG.md"
            changelog.write_text(
                "# Changelog\n\n## [0.6.0]\n- First full stable release.\n- AMOLED Theme Studio.\n\n## [0.5.0]\n- Older.\n",
                encoding="utf-8",
            )
            highlights = MOD.extract_changelog_highlights(changelog, "0.6.0")
            self.assertIsNotNone(highlights)
            assert highlights is not None
            self.assertIn("First full stable release.", highlights)
            self.assertIn("AMOLED Theme Studio.", highlights)
            self.assertNotIn("Older.", highlights)
            self.assertIsNone(MOD.extract_changelog_highlights(changelog, "0.9.9"))

            apk_dir = tmp_path / "dist-apks"
            apk_dir.mkdir()
            (apk_dir / "app-arm64-v8a-release.apk").write_bytes(b"0" * (12 * 1024 * 1024))
            (apk_dir / "app-universal-release.apk").write_bytes(b"0" * (28 * 1024 * 1024))
            (apk_dir / "SHA256SUMS.txt").write_text(
                "deadbeef  app-arm64-v8a-release.apk\n", encoding="utf-8"
            )

            commits = [
                MOD.classify_commit("f5d3ea91234", "feat(settings): add inline recipient creation"),
                MOD.classify_commit("c305ff91234", "test: add MockTransport controller tests"),
            ]
            rendered = MOD.render_release_notes(
                tag="v0.6.0",
                version_name="0.6.0",
                version_code="6000000",
                commit_sha="f5d3ea91234",
                repo="nytharrea/Nythe",
                prev_tag="v0.5.0",
                commits=commits,
                highlights=highlights,
                apk_dir=apk_dir,
                cert_sha256="AA:BB:CC",
                is_prerelease=False,
            )
            self.assertTrue(rendered.startswith("## Highlights\n"))
            self.assertNotIn("> **Stable Release**", rendered)
            self.assertIn("**Build:** `0.6.0` (`versionCode 6000000`)", rendered)
            self.assertIn("### ✨ Features & Improvements", rendered)
            self.assertIn("🧰 Maintenance, Tests & CI (1 updates)", rendered)
            self.assertIn("`app-arm64-v8a-release.apk` | 12.0 MB", rendered)
            self.assertIn("`AA:BB:CC`", rendered)
            self.assertIn("deadbeef  app-arm64-v8a-release.apk", rendered)
            self.assertIn("compare/v0.5.0...v0.6.0", rendered)


if __name__ == "__main__":
    unittest.main()
