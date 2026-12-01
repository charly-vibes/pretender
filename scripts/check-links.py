#!/usr/bin/env python3
"""Check every relative link in the built book.

Purpose: catch a deployed page that points outside the Pages artifact before
it ships (the publication link used to escape `book/`).
Responsibilities: walk `book/**/*.html`, resolve every relative href/src
against its page, and fail naming each unresolved target.
Rationale: the check is internal-only — no network access, no HTML parser
dependency — and it judges exactly the bytes the Docs workflow uploads.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

LINK = re.compile(r'(?:href|src)="([^"]*)"')


def is_external(target: str) -> bool:
    return not target or target.startswith(("#", "//")) or bool(urlsplit(target).scheme)


def classify(target: str) -> str:
    """Bucket a link target: 'anchor', 'external', or 'internal'."""
    if target.startswith("#"):
        return "anchor"
    if target.startswith("//") or urlsplit(target).scheme:
        return "external"
    return "internal"


def root_path(page: Path, root: Path, relative: str) -> Path:
    """Absolute candidate for a link relative to the book root or its page."""
    if relative.startswith("/"):
        return (root / relative.lstrip("/")).resolve()
    return (page.parent / relative).resolve()


def resolve(page: Path, target: str, root: Path) -> Path | None:
    """The filesystem target a relative link must reach, or None if absent."""
    relative = unquote(urlsplit(target).path)
    if not relative:
        return None
    candidate = root_path(page, root, relative)
    if not candidate.is_relative_to(root):
        return None
    return index_or_file(candidate)


def index_or_file(candidate: Path) -> Path | None:
    """The candidate itself if a file, else its index.html if a directory."""
    if candidate.is_file():
        return candidate
    index = candidate / "index.html"
    return index if candidate.is_dir() and index.is_file() else None


def collect_links(page: Path) -> list[str]:
    """Internal link targets found in one page's href/src attributes."""
    text = page.read_text(encoding="utf-8", errors="replace")
    return [t for t in LINK.findall(text) if classify(t) == "internal"]


def resolve_page(page: Path, root: Path) -> list[str]:
    """Unresolved `page -> target` messages for one page."""
    shown = str(page.relative_to(root))
    return [f"unresolved link: {shown} -> {target}"
            for target in collect_links(page)
            if resolve(page, target, root) is None]


def report(failures: list[str], pages: int) -> int:
    """Print the failure report and return the process exit code."""
    for line in failures:
        print(line, file=sys.stderr)
    if failures:
        print(f"check-links: {len(failures)} unresolved link(s) in {pages} page(s)",
              file=sys.stderr)
        return 1
    print(f"check-links: {pages} page(s), 0 unresolved links")
    return 0


def book_root(args: argparse.Namespace) -> Path | None:
    """The resolved book directory, or None if it has not been built."""
    root = Path(args.book).resolve()
    if not root.is_dir():
        print(f"check-links: {args.book} is missing; build the book first",
              file=sys.stderr)
    return root if root.is_dir() else None


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--book", default="book", help="built book directory")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    root = book_root(parse_args(argv))
    if root is None:
        return 2
    pages = sorted(root.rglob("*.html"))
    failures = [line for page in pages for line in resolve_page(page, root)]
    return report(failures, len(pages))


if __name__ == "__main__":
    raise SystemExit(main())
