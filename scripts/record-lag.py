#!/usr/bin/env python3
"""Record lag gate: fail when the record's capture frontier falls behind.

Purpose: detect a record that has stopped tracking the repository, without
re-importing anything and without a second ledger parser.
Responsibilities: read the facts from one `kaya check` envelope, count commits
since `last_capture_commit` that touched record-relevant paths, and compare the
count to a repository-owned bound.
Rationale: `kaya` reports facts and evaluates no thresholds; the bound and the
mode (warn on pull requests, fail on main and releases) belong to the caller.
The PATHS list must stay aligned with the capture adapters.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys

PATHS = ["pretender/src", "languages", "docs", "openspec", ".wai"]


def run_kaya() -> subprocess.CompletedProcess[str]:
    """Run one `kaya check` and return its completed process."""
    return subprocess.run(
        ["kaya", "check"],
        capture_output=True,
        text=True,
        check=False,
    )


def parse_envelope(process: subprocess.CompletedProcess[str]) -> tuple[dict, str | None]:
    """Decode the envelope and return its data plus any kaya error."""
    try:
        envelope = json.loads(process.stdout)
    except json.JSONDecodeError:
        return {}, f"kaya check printed no envelope: {process.stdout.strip()}"
    if not envelope.get("ok"):
        error = envelope.get("error") or {}
        return {}, f"kaya check failed: {error.get('label')}: {error.get('message')}"
    return envelope.get("data") or {}, None


def check_facts() -> tuple[dict, str | None]:
    """Run one check and return its data plus the capture frontier."""
    data, error = parse_envelope(run_kaya())
    if error is not None:
        return {}, error
    frontier = data.get("last_capture_commit")
    if frontier is not None and not isinstance(frontier, str):
        return data, "kaya check reported a non-string last_capture_commit"
    return data, None


def commits_since(frontier: str) -> int | str:
    """Commits touching record paths since `frontier`, or an error message."""
    process = subprocess.run(
        ["git", "rev-list", "--count", f"{frontier}..HEAD", "--", *PATHS],
        capture_output=True,
        text=True,
        check=False,
    )
    if process.returncode != 0:
        return f"git cannot walk from {frontier}: {process.stderr.strip()}"
    try:
        return int(process.stdout.strip())
    except ValueError:
        return f"git reported a non-integer commit count: {process.stdout.strip()}"


def build_parser() -> argparse.ArgumentParser:
    """Build the CLI parser."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bound", type=int, default=60, help="allowed commits of lag")
    parser.add_argument(
        "--mode",
        choices=("warn", "fail"),
        default="fail",
        help="warn exits 0 above the bound; fail exits 1",
    )
    return parser


def stale_exit(args: argparse.Namespace) -> int:
    """Exit code for a stale record under the configured mode."""
    if args.mode == "fail":
        return 1
    return 0


def report(args: argparse.Namespace, frontier: str, count: int) -> int:
    """Print the fact line, then the exit code for an over-bound count."""
    fact = {
        "fact": "record_lag",
        "frontier": frontier,
        "commits": count,
        "bound": args.bound,
        "within_bound": count <= args.bound,
    }
    print(json.dumps(fact))
    if count <= args.bound:
        return 0
    print(
        f"record lag: {count} commits since {frontier[:12]} (bound {args.bound})",
        file=sys.stderr,
    )
    return stale_exit(args)


def run_gate(args: argparse.Namespace) -> int:
    """Run the check and decide the exit code."""
    data, error = check_facts()
    if error is not None:
        print(f"record lag: {error}", file=sys.stderr)
        return 2
    frontier = data.get("last_capture_commit")
    if frontier is None:
        print("record lag: the record has no capture frontier", file=sys.stderr)
        return stale_exit(args)
    count = commits_since(frontier)
    if isinstance(count, str):
        print(f"record lag: {count}", file=sys.stderr)
        return 2
    return report(args, frontier, count)


def main(argv: list[str] | None = None) -> int:
    """Wire the CLI to the gate."""
    args = build_parser().parse_args(argv)
    if args.bound < 0:
        print("record lag: --bound must be non-negative", file=sys.stderr)
        return 2
    return run_gate(args)


if __name__ == "__main__":
    raise SystemExit(main())
