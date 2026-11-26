#!/usr/bin/env python3
"""Measure four-loops on static-sql-lineage; with --check, fail above the limits.

The project is a scratch copy of static-sql-lineage at a pinned commit, made with
`git archive` from a local clone (FOUR_LOOPS_SSL, by default the owner's), with the
example store of examples/static-sql-lineage/ copied in. On the release build, it
measures:

- the edit hook, fed one edit per rule, each answer checked before it is timed; the
  example store retires no name, so no edit can trip the rule of retired names;
- five runs of a cached `four-loops check`, each of which must pass from the cache,
  starting no JVM;
- an uncached `four-loops check --fresh` as configured (symbolic bounds off, and the
  optimised natives of FOUR_LOOPS_ALLOY_NATIVE when set), against the stock behaviour
  (symbolic bounds on, the jar's natives).

Usage: python3 scripts/bench.py [--check] [--runs N] [--json FILE]
"""

from __future__ import annotations

import argparse
import json
import os
import resource
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BINARY = ROOT / "target" / "release" / "four-loops"
EXAMPLE = ROOT / "examples" / "static-sql-lineage" / ".concepts"
COMMIT = "69e1637"
DEFAULT_SSL = Path.home() / "src" / "github.com" / "piotr-yuxuan" / "static-sql-lineage"
GIT = shutil.which("git") or "/usr/bin/git"
TAR = shutil.which("tar") or "/usr/bin/tar"

HOOK_MEDIAN_MS = 10.0
HOOK_MAX_MS = 50.0
CACHED_CHECK_MS = 100.0


def run(
    args: list[str], cwd: Path, stdin: str = "", env: dict[str, str] | None = None
) -> tuple[int, str, float]:
    """Run a command; give back its status, its output and its wall time in ms."""
    start = time.perf_counter()
    done = subprocess.run(  # noqa: S603 - fixed argument lists, no shell
        args, cwd=cwd, input=stdin, capture_output=True, text=True, env=env, check=False
    )
    return done.returncode, done.stdout, (time.perf_counter() - start) * 1000


def make_project(scratch: Path) -> Path:
    """Copy static-sql-lineage at the pinned commit, with the example store."""
    clone = Path(os.environ.get("FOUR_LOOPS_SSL", DEFAULT_SSL))
    target = scratch / "static-sql-lineage"
    target.mkdir()
    archive = subprocess.run(  # noqa: S603 - fixed argument list, no shell
        [GIT, "-C", str(clone), "archive", COMMIT], capture_output=True, check=True
    ).stdout
    unpack = [TAR, "-x", "-C", str(target)]
    subprocess.run(unpack, input=archive, check=True)  # noqa: S603 - no shell
    skip = shutil.ignore_patterns(".cache")
    shutil.copytree(EXAMPLE, target / ".concepts", ignore=skip)
    return target


def edit_input(file: Path, old: str, new: str) -> str:
    """Write the hook's input for an edit, as Claude Code does."""
    tool_input = {"file_path": str(file), "old_string": old, "new_string": new}
    return json.dumps({
        "session_id": "bench",
        "cwd": str(file.parent),
        "hook_event_name": "PreToolUse",
        "tool_name": "Edit",
        "tool_input": tool_input | {"replace_all": False},
    })


def shell_input(cwd: Path, command: str) -> str:
    """Write the hook's input for a shell command."""
    return json.dumps({
        "session_id": "bench",
        "cwd": str(cwd),
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "tool_input": {"command": command},
    })


def anchor(path: Path) -> str:
    """Find a line to edit before: the first line of the file that opens an item."""
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith(("pub fn ", "fn ", "pub struct ", "pub enum ", "impl ")):
            return line
    sys.exit(f"no item to anchor an edit in {path}")


def cases(target: Path) -> list[tuple[str, str, str]]:
    """List each case: its name, the hook's input, the decision expected."""
    write, relation = target / "src" / "write.rs", target / "src" / "relation.rs"
    at_write, at_relation = anchor(write), anchor(relation)
    store = target / ".concepts" / "four-loops.toml"
    return [
        ("homeless type",
         edit_input(write, at_write, f"pub struct Tally;\n{at_write}"), "deny"),
        ("rejected word in its concept's file",
         edit_input(relation, at_relation, f"fn source_name() {{}}\n{at_relation}"),
         "deny"),
        ("rejected word elsewhere",
         edit_input(write, at_write, f"fn node_count() {{}}\n{at_write}"), "inform"),
        ("clean function in a concept's file",
         edit_input(write, at_write, f"fn reads_twice() {{}}\n{at_write}"), "inform"),
        ("edit of the store", edit_input(store, "scope", "scope"), "deny"),
        ("shell write into the store",
         shell_input(target, "echo x > .concepts/spec/kernel.als"), "deny"),
        ("shell read of the store",
         shell_input(target, "cat .concepts/spec/kernel.als"), "silent"),
        ("edit of a document",
         edit_input(target / "README.md", "static-sql-lineage", "static-sql-lineage"),
         "silent"),
    ]


def decision(output: str) -> str:
    """Read what the hook decided from its output."""
    if not output.strip():
        return "silent"
    answer = json.loads(output)["hookSpecificOutput"]
    return "deny" if answer.get("permissionDecision") == "deny" else "inform"


def bench_hook(target: Path, runs: int) -> dict[str, dict[str, float | str]]:
    """Time each case of the hook after checking its answer."""
    hook = [str(BINARY), "hook", "claude"]
    results = {}
    for name, hook_input, expected in cases(target):
        status, output, _ = run(hook, target, hook_input)
        got = decision(output)
        if status != 0 or got != expected:
            failure = f"hook, {name}: expected {expected}, got {got} ({status})"
            sys.exit(f"{failure}:\n{output}")
        # CPU time beside wall time: on a loaded machine, wall time counts the wait too.
        walls, cpus = [], []
        for _ in range(runs):
            before = resource.getrusage(resource.RUSAGE_CHILDREN)
            walls.append(run(hook, target, hook_input)[2])
            after = resource.getrusage(resource.RUSAGE_CHILDREN)
            used = after.ru_utime - before.ru_utime + after.ru_stime - before.ru_stime
            cpus.append(used * 1000)
        results[name] = {
            "decision": got,
            "median_ms": statistics.median(walls),
            "max_ms": max(walls),
            "cpu_median_ms": statistics.median(cpus),
        }
    return results


def newest_report(env: dict[str, str], output: str) -> dict:
    """Read the newest report of Alloy's checks in the cache, or stop with output."""
    reports = list(Path(env["FOUR_LOOPS_CACHE"]).glob("report-*.json"))
    if not reports:
        sys.exit(f"the check left no report:\n{output}")
    newest = max(reports, key=lambda path: path.stat().st_mtime)
    return json.loads(newest.read_text(encoding="utf-8"))


def bench_check(target: Path, scratch: Path) -> dict[str, dict]:
    """Time uncached checks as configured and stock, then five cached ones."""
    settings = target / ".concepts" / "four-loops.toml"
    configured = dict(os.environ, FOUR_LOOPS_CACHE=str(scratch / "cache-configured"))
    stock = {k: v for k, v in configured.items() if k != "FOUR_LOOPS_ALLOY_NATIVE"}
    stock["FOUR_LOOPS_CACHE"] = str(scratch / "cache-stock")
    check, fresh = [str(BINARY), "check"], [str(BINARY), "check", "--fresh"]
    results = {}
    status, output, ms = run(fresh, target, env=configured)
    report = newest_report(configured, output)
    results["uncached, configured"] = {"status": status, "ms": ms, "report": report}
    original = settings.read_text(encoding="utf-8")
    off, on = "symbolic_bounds = false", "symbolic_bounds = true"
    if off in original:
        changed = original.replace(off, on, 1)
    elif "[alloy]" in original:
        changed = original.replace("[alloy]", f"[alloy]\n{on}", 1)
    else:
        changed = f"{original}\n[alloy]\n{on}\n"
    settings.write_text(changed, encoding="utf-8")
    # Edited by hand, the settings fail the store's integrity: the status is 1, the
    # report's verdicts are Alloy's.
    status_stock, output_stock, ms_stock = run(fresh, target, env=stock)
    report_stock = newest_report(stock, output_stock)
    results["uncached, stock"] = {
        "status": status_stock, "ms": ms_stock, "report": report_stock
    }
    settings.write_text(original, encoding="utf-8")
    cached = [run(check, target, env=configured) for _ in range(5)]
    results["cached"] = {
        "status": next((code for code, _, _ in cached if code != 0), 0),
        "ms": statistics.median(ms for _, _, ms in cached),
        # A check that read the cache ends its line `alloy:` with `cached`.
        "from_cache": [
            any(
                line.startswith("alloy:") and line.endswith(", cached")
                for line in text.splitlines()
            )
            for _, text, _ in cached
        ],
        "output": cached[-1][1],
    }
    return results


def summary(hook: dict, check: dict) -> str:
    """Write the measurements as Markdown tables."""
    load = ", ".join(f"{value:.1f}" for value in os.getloadavg())
    lines = [f"Load average {load} on {os.cpu_count()} CPUs.", ""]
    lines += ["| Hook case | Decision | Median ms | Max ms | CPU median ms |",
              "|---|---|---|---|---|"]
    lines += [
        f"| {name} | {r['decision']} | {r['median_ms']:.1f} | {r['max_ms']:.1f} "
        f"| {r['cpu_median_ms']:.1f} |"
        for name, r in hook.items()
    ]
    lines += ["", "| Check | Status | Wall ms | Solver runs | Runner ms by kind |",
              "|---|---|---|---|---|"]
    for name, r in check.items():
        alloy = r.get("report", {})
        runs = sum(alloy.get("runs", {}).values()) or ""
        lines.append(f"| {name} | {r['status']} | {r['ms']:.0f} | {runs} | "
                     f"{alloy.get('time', '')} |")
    return "\n".join(lines) + "\n"


def failures(hook: dict, check: dict) -> list[str]:
    """List the limits of the plan that the measurements exceed.

    Each hook case is judged by its own median and maximum, and every cached run must
    pass from the cache:

    >>> fast, slow = {"median_ms": 5, "max_ms": 20}, {"median_ms": 40, "max_ms": 45}
    >>> cached = {"status": 0, "ms": 9, "from_cache": [True] * 5}
    >>> check = {"cached": cached, "uncached, configured": {"ms": 1}}
    >>> check["uncached, stock"] = {"ms": 2}
    >>> failures({"edit": fast, "write": fast, "shell": slow}, check)
    ['hook, shell: median 40.0 ms, limit 10.0 ms']
    >>> check["cached"] = {"status": 1, "ms": 9, "from_cache": [False] * 5}
    >>> failures({"edit": fast}, check)
    ['cached check: status 1, 0 of 5 runs from the cache']
    """
    found = [
        f"hook, {name}: median {r['median_ms']:.1f} ms, limit {HOOK_MEDIAN_MS} ms"
        for name, r in hook.items()
        if r["median_ms"] >= HOOK_MEDIAN_MS
    ]
    found += [
        f"hook, {name}: maximum {r['max_ms']:.1f} ms, limit {HOOK_MAX_MS} ms"
        for name, r in hook.items()
        if r["max_ms"] >= HOOK_MAX_MS
    ]
    cached = check["cached"]
    hits, runs = sum(cached["from_cache"]), len(cached["from_cache"])
    if cached["status"] != 0 or hits < runs:
        found.append(
            f"cached check: status {cached['status']}, "
            f"{hits} of {runs} runs from the cache"
        )
    if cached["ms"] >= CACHED_CHECK_MS:
        found.append(f"cached check {cached['ms']:.0f} ms")
    if check["uncached, configured"]["ms"] >= check["uncached, stock"]["ms"]:
        found.append("the configured check is not faster than the stock one")
    return found


def main() -> int:
    """Measure, print a summary, and with --check fail above the limits."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="fail above the limits")
    parser.add_argument("--runs", type=int, default=30, help="runs of each hook case")
    parser.add_argument("--json", type=Path, help="write the measurements to this file")
    options = parser.parse_args()
    if not BINARY.exists():
        sys.exit("build first: cargo build --release")
    with tempfile.TemporaryDirectory() as folder:
        scratch = Path(folder)
        target = make_project(scratch)
        hook = bench_hook(target, options.runs)
        check = bench_check(target, scratch)
    sys.stdout.write(summary(hook, check))
    if options.json:
        text = json.dumps({"hook": hook, "check": check}, indent=2, default=str)
        options.json.write_text(text, encoding="utf-8")
    found = failures(hook, check) if options.check else []
    for failure in found:
        sys.stdout.write(f"failed: {failure}\n")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
