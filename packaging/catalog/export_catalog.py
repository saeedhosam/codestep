#!/usr/bin/env python3
"""Build public learner assets from explicitly selected, reviewed course exports."""

import argparse
import json
import re
from pathlib import Path

HEADERS = """/v1/catalog.json
  Cache-Control: public, max-age=300
/v1/courses/*
  Cache-Control: public, max-age=31536000, immutable
/*
  X-Content-Type-Options: nosniff
"""
SLUG = re.compile(r"[A-Za-z0-9][A-Za-z0-9_-]*")
TEXT_FIELDS = ("slug", "title", "tagline", "description", "language", "difficulty")
BUNDLE_FIELDS = (
    *TEXT_FIELDS, "accent_color", "version", "runner_kind", "runner_config", "chapters"
)


def json_bytes(value):
    return (json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n").encode()


def atomic_write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    temp = path.with_name(f".{path.name}.tmp")
    temp.write_bytes(value)
    temp.replace(path)


def course_asset(source):
    document = json.loads(source.read_text(encoding="utf-8"))
    if document.get("published") is not True:
        raise ValueError(f"{source}: expected an explicitly published course")

    bundle = {key: document["bundle"][key] for key in BUNDLE_FIELDS}
    slug, version = bundle["slug"], bundle["version"]
    if not isinstance(slug, str) or not SLUG.fullmatch(slug):
        raise ValueError(f"{source}: invalid course slug")
    if any(not isinstance(bundle[key], str) for key in TEXT_FIELDS):
        raise ValueError(f"{source}: invalid course text")
    if type(version) is not int or not 1 <= version <= 2**32 - 1:
        raise ValueError(f"{source}: invalid course version")
    if type(bundle["accent_color"]) is not int or not 0 <= bundle["accent_color"] <= 0xFFFFFF:
        raise ValueError(f"{source}: invalid course accent color")
    if bundle["runner_kind"] not in ("rust_cli", "rust_gpui", "none"):
        raise ValueError(f"{source}: invalid course runner")
    chapters = bundle["chapters"]
    lessons = sum(len(chapter["lessons"]) for chapter in chapters)
    if lessons == 0:
        raise ValueError(f"{source}: expected at least one lesson")

    summary = {
        **{key: bundle[key] for key in (*TEXT_FIELDS, "accent_color", "version", "runner_kind")},
        "chapter_count": len(chapters),
        "lesson_count": lessons,
    }
    return Path("v1", "courses", slug, f"v{version}.json"), json_bytes(bundle), summary


def export_catalog(sources, output):
    assets, slugs = [], set()
    for source in sources:
        path, payload, summary = course_asset(source)
        if summary["slug"] in slugs:
            raise ValueError(f"{source}: duplicate course slug")
        slugs.add(summary["slug"])
        dest = output / path
        if dest.exists() and dest.read_bytes() != payload:
            raise ValueError(f"{dest}: immutable version changed; bump the course version")
        assets.append((dest, payload, summary))

    for dest, payload, _ in assets:
        if not dest.exists():
            atomic_write(dest, payload)

    summaries = sorted((summary for _, _, summary in assets), key=lambda s: s["slug"])
    atomic_write(output / "_headers", HEADERS.encode())
    # Publish the manifest only after every referenced file is present.
    atomic_write(output / "v1" / "catalog.json", json_bytes({"schema_version": 1, "courses": summaries}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("courses", nargs="+", type=Path)
    args = parser.parse_args()
    try:
        export_catalog(args.courses, args.output)
    except (OSError, KeyError, TypeError, AttributeError, ValueError) as error:
        parser.exit(1, f"catalog export failed: {error}\n")


if __name__ == "__main__":
    main()
