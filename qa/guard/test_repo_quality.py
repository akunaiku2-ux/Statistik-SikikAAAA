import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("repo_quality", ROOT / "scripts/check_repo_quality.py")
quality = importlib.util.module_from_spec(spec)
spec.loader.exec_module(quality)


class RepoQualityPolicyTests(unittest.TestCase):
    def test_conventional_commit_titles(self):
        for title in (
            "ci(platform): add quality checks",
            "fix: prevent stale cache writes",
            "docs(platform)!: clarify workflow policy",
        ):
            with self.subTest(title=title):
                self.assertTrue(quality.conventional_title(title))
        for title in ("Add quality checks", "CI: update", "ci(platform): ", "unknown: change"):
            with self.subTest(title=title):
                self.assertFalse(quality.conventional_title(title))

    def test_agent_trailer_required_near_message_end(self):
        self.assertTrue(quality.valid_agent_trailer("ci(platform): check\n\nAgent: PLATFORM\n"))
        self.assertFalse(quality.valid_agent_trailer("ci(platform): check\n\nCo-authored-by: A"))
        self.assertFalse(quality.valid_agent_trailer("Agent: PLATFORM\n\nmore body text"))
        self.assertFalse(quality.valid_agent_trailer("Agent: platform"))

    def test_todo_requires_issue_reference_on_same_line(self):
        with tempfile.TemporaryDirectory() as directory:
            file = Path(directory) / "sample.py"
            file.write_text("# TODO(#42): resolve this\n# FIXME: missing issue\n", encoding="utf-8")
            findings = quality.check_content(file)
        self.assertEqual(len(findings), 1)
        self.assertIn(":2:", findings[0])

    def test_emoji_detection_is_conservative(self):
        self.assertTrue(quality.is_emoji("text \U0001f680"))
        self.assertFalse(quality.is_emoji("Aceh — αβ 123"))

    def test_forbidden_path_names(self):
        findings = quality.check_forbidden_names(
            ["qa/temp/result.json", "docs/misc/notes.md", "src/file.orig", "src/clean.md"]
        )
        self.assertEqual(len(findings), 3)


if __name__ == "__main__":
    unittest.main()
