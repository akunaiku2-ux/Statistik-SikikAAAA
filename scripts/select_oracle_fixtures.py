#!/usr/bin/env python3
"""Copy a safe, bounded subset of stored oracle fixtures for a dev dispatch."""
import argparse
import json
import re
import shutil
from pathlib import Path

SAFE_SELECTOR = re.compile(r"^[a-z0-9][a-z0-9._-]{0,127}$")


def select_fixtures(source: Path, target: Path, method_id: str, family: str, profile: str) -> int:
    if not method_id and not family:
        raise ValueError("Specify a method_id or family")
    for label, value in (("method_id", method_id), ("family", family), ("profile", profile)):
        if value and not SAFE_SELECTOR.fullmatch(value):
            raise ValueError(f"Unsafe {label} selector")
    if not source.is_dir():
        raise ValueError(f"Fixture source is not a directory: {source}")
    source_resolved = source.resolve()
    target_resolved = target.resolve()
    if target_resolved == source_resolved or source_resolved in target_resolved.parents:
        raise ValueError("Target must be outside the source fixture tree")
    if target.exists():
        raise ValueError(f"Target must not already exist: {target}")
    selected = 0
    for path in sorted(source.rglob("*.json")):
        try:
            fixture = json.loads(path.read_text(encoding="utf-8"))
        except (UnicodeDecodeError, json.JSONDecodeError) as exc:
            raise ValueError(f"Invalid fixture JSON: {path}") from exc
        fixture_method = fixture.get("method_id")
        fixture_profile = fixture.get("profile")
        relative = path.relative_to(source)
        family_match = not family or relative.parts[0].startswith(family)
        if method_id and fixture_method != method_id:
            continue
        if not family_match or (profile and fixture_profile != profile):
            continue
        destination = target / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, destination)
        selected += 1
    if selected == 0:
        raise ValueError("No fixtures match the requested method/family/profile")
    return selected


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=Path)
    parser.add_argument("target", type=Path)
    parser.add_argument("--method-id", default="")
    parser.add_argument("--family", default="")
    parser.add_argument("--profile", default="")
    args = parser.parse_args()
    try:
        count = select_fixtures(args.source, args.target, args.method_id, args.family, args.profile)
    except ValueError as exc:
        parser.error(str(exc))
    print(f"Selected {count} oracle fixture(s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
