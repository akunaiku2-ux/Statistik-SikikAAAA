#!/usr/bin/env python3
"""Fail-closed, incremental checks for objective repository-quality rules."""
from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

CONVENTIONAL = re.compile(
    r"^(?:feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)"
    r"(?:\([a-z0-9][a-z0-9._/-]*\))?!?: .+\S$"
)
ISSUE = re.compile(r"#([1-9][0-9]*)\b")
MARKER = re.compile(r"\b(?:TODO|FIXME)(?::|\()", re.IGNORECASE)
# Conservative Unicode blocks containing emoji presentation characters; avoids
# treating ordinary punctuation, mathematical symbols, or accented text as emoji.
EMOJI_RANGES = ((0x1F000, 0x1FAFF), (0x1FC00, 0x1FFFD), (0x1F1E6, 0x1F1FF), (0x2600, 0x27BF))


def is_emoji(text: str) -> bool:
    return any(any(lo <= ord(ch) <= hi for lo, hi in EMOJI_RANGES) for ch in text)


def conventional_title(title: str) -> bool:
    return bool(CONVENTIONAL.fullmatch(title.strip()))


def valid_agent_trailer(message: str) -> bool:
    lines = message.rstrip().splitlines()
    trailers = []
    index = len(lines) - 1
    while index >= 0:
        line = lines[index].strip()
        if not line:
            index -= 1
            continue
        if not re.fullmatch(r"[A-Za-z0-9-]+: .+", line):
            break
        trailers.append(line)
        index -= 1
    return any(re.fullmatch(r"Agent: (?:CORE|APP|PLATFORM)", line) for line in trailers)


def changed_paths(base: str, head: str, root: Path) -> list[str]:
    raw = subprocess.check_output(
        ["git", "diff", "--name-only", "-z", f"{base}...{head}"], cwd=root
    )
    return [entry.decode("utf-8", errors="surrogateescape") for entry in raw.split(b"\0") if entry]


def check_forbidden_names(paths: list[str]) -> list[str]:
    bad = []
    for path in paths:
        parts = Path(path).parts
        if any(part.lower() in {"temp", "misc", "old"} for part in parts):
            bad.append(f"{path}: forbidden generic directory name")
        if Path(path).name.lower().endswith((".orig", ".bak")):
            bad.append(f"{path}: forbidden backup file suffix")
    return bad


def check_content(path: Path) -> list[str]:
    try:
        text = path.read_text(encoding="utf-8")
    except (UnicodeDecodeError, OSError):
        return []  # Binary/generated content is handled by the existing size guard.
    problems = []
    in_markdown_fence = False
    is_markdown = path.suffix.lower() == ".md"
    for number, line in enumerate(text.splitlines(), 1):
        if is_markdown and line.lstrip().startswith("```"):
            in_markdown_fence = not in_markdown_fence
            continue
        marker = MARKER.search(line)
        inline_code = line[: marker.start()].count("`") % 2 == 1 if marker else False
        if marker and not in_markdown_fence and not inline_code and not ISSUE.search(line):
            problems.append(f"{path}:{number}: TODO/FIXME marker must reference an issue, e.g. TODO(#123)")
        if is_emoji(line):
            problems.append(f"{path}:{number}: emoji are not allowed in tracked source or documentation")
    return problems


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True)
    parser.add_argument("--title", default="")
    parser.add_argument("--commit-message", default="")
    parser.add_argument("--list-changed", action="store_true")
    parser.add_argument("--list-markdown", action="store_true")
    parser.add_argument("--nul", action="store_true")
    args = parser.parse_args()
    root = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
    paths = changed_paths(args.base, args.head, root)
    unsafe = [path for path in paths if not re.fullmatch(r"[A-Za-z0-9_./@+-]+", path)]
    tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=root).split(b"\0")
    tracked_paths = [entry.decode("utf-8", errors="surrogateescape") for entry in tracked if entry]
    if (args.list_changed or args.list_markdown) and unsafe:
        print("\n".join(f"{path!r}: changed path contains unsupported characters" for path in unsafe), file=sys.stderr)
        return 1
    if args.list_changed or args.list_markdown:
        selected = [path for path in paths if not args.list_markdown or path.lower().endswith(".md")]
        sys.stdout.buffer.write(("\0" if args.nul else "\n").join(selected).encode("utf-8", "surrogateescape"))
        if selected and not args.nul:
            sys.stdout.write("\n")
        return 0

    problems = check_forbidden_names(tracked_paths)
    problems.extend(f"{path!r}: changed path contains unsupported characters" for path in unsafe)
    if args.title and not conventional_title(args.title):
        problems.append(f"PR title is not Conventional Commits: {args.title!r}")
    if is_emoji(args.title) or is_emoji(args.commit_message):
        problems.append("PR title and HEAD commit message must not contain emoji")
    if args.commit_message and not valid_agent_trailer(args.commit_message):
        problems.append("HEAD commit must end with trailer `Agent: CORE`, `Agent: APP`, or `Agent: PLATFORM`")
    for relative in paths:
        file_path = root / relative
        if file_path.is_file() and not file_path.is_symlink():
            problems.extend(check_content(file_path))
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(f"Repository quality policy passed for {len(paths)} changed paths; commit metadata is valid.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
