import json
import tempfile
import unittest
from pathlib import Path

from export_catalog import export_catalog


class CatalogExportTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.out = self.root / "public"
        self.source = self.root / "sample.json"
        self.document = {
            "published": True,
            "remote_id": "internal-id",
            "bundle": {
                "slug": "example", "version": 7, "runner_kind": "rust_cli", "runner_config": {},
                "title": "Example", "tagline": "", "description": "", "language": "Rust",
                "difficulty": "Beginner", "accent_color": 0xFFFFFF,
                "chapters": [{"lessons": [{"id": "sample"}]}],
            },
        }

    def export(self):
        self.source.write_text(json.dumps(self.document), encoding="utf-8")
        export_catalog([self.source], self.out)

    def test_small_manifest_and_clean_bundle(self):
        self.export()
        manifest = json.loads((self.out / "v1/catalog.json").read_bytes())
        self.assertEqual(manifest["schema_version"], 1)
        self.assertEqual(manifest["courses"][0]["lesson_count"], 1)
        self.assertNotIn("chapters", manifest["courses"][0])
        payload = json.loads((self.out / "v1/courses/example/v7.json").read_bytes())
        self.assertEqual(payload, self.document["bundle"])
        self.assertIn("immutable", (self.out / "_headers").read_text())

    def test_refuses_draft_and_path_traversal(self):
        self.document["published"] = False
        with self.assertRaisesRegex(ValueError, "published course"):
            self.export()
        self.document["published"] = True
        self.document["bundle"]["slug"] = "../escape"
        with self.assertRaisesRegex(ValueError, "invalid course slug"):
            self.export()
        self.assertFalse(self.out.exists())

    def test_prevents_overwrite_and_retains_old_download(self):
        self.export()
        manifest = self.out / "v1/catalog.json"
        original = manifest.read_bytes()
        self.document["bundle"]["title"] = "Changed"
        with self.assertRaisesRegex(ValueError, "immutable"):
            self.export()
        self.assertEqual(manifest.read_bytes(), original)
        self.document["bundle"]["version"] += 1
        self.export()
        self.assertTrue((self.out / "v1/courses/example/v7.json").is_file())
        self.assertTrue((self.out / "v1/courses/example/v8.json").is_file())


if __name__ == "__main__":
    unittest.main()
