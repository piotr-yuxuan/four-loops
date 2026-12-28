"""Time two checkouts of static-sql-lineage, side by side, as a TSV.

    nix develop -c python3 times.py BEFORE AFTER [SIZE...] > times.tsv    # from a checkout, for its tools

Each checkout is built first.  Then the runs alternate between the two, so that what else runs on the
machine falls on both: the crate alone, built and checked again after a touch of src/main.rs, without a
cache of compilations; then the two release builds on the same files, those of examples/ and, at each
SIZE, the synthetic estates of the project's own scripts/bench.py.
"""

import os
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ENVIRONMENT = {**os.environ, "RUSTC_WRAPPER": "", "CARGO_TARGET_DIR": "target", "CARGO_BUILD_BUILD_DIR": "target"}
WHOLE = {**ENVIRONMENT, "CARGO_INCREMENTAL": "0"}
BUILD, CHECK = (["cargo", *words.split(), "--locked", "-j", "4"] for words in ("build --release", "check"))
BINARY = "target/release/static-sql-lineage"
EXAMPLES = (("examples/tpch", "duckdb", "order_revenue.revenue"),
            ("examples/legacy-estate", "tsql", "dbo.vRegionReport.AverageOrder"))


# The shapes of an estate that are left out from 1,000 writes on, for the minutes that each run takes.
HEAVY = ("ctes", "unions", "wide")


def timed(command: list, folder: Path, environment: dict, given: str = os.devnull) -> tuple[float, ...]:
    """The wall time of `command`, its user CPU, and its user and system CPU, in seconds, those of its
    children among them; and its peak memory in MiB, or that of the largest of its children, no less
    than what this program holds."""
    with open(given, "rb") as stdin:
        start = time.perf_counter()
        process = subprocess.Popen(command, cwd=folder, env=environment, stdin=stdin,
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        _, status, usage = os.wait4(process.pid, 0)
        wall = time.perf_counter() - start
    process.returncode = os.waitstatus_to_exitcode(status)
    if process.returncode:
        sys.exit(f"{command} in {folder}: status {process.returncode}")
    peak = usage.ru_maxrss / (1024 * 1024 if sys.platform == "darwin" else 1024)
    return wall, usage.ru_utime, usage.ru_utime + usage.ru_stime, peak


def told(what: str, runs: list[tuple]) -> None:
    """Prints the rows of `what`, whose `runs` are pairs, before and after, of what `timed` gives."""
    for at, measure in enumerate(("wall, s", "user CPU, s", "user and system CPU, s", "peak memory, MiB")):
        sides = [[run[side][at] for run in runs] for side in (0, 1)]
        cells = []
        for values in sides:
            low, middle, high = statistics.quantiles(values, n=4, method="inclusive")
            cells += [f"{middle:.4f}", f"{low:.4f} to {high:.4f}"]
        ratio = statistics.median(sides[1]) / max(statistics.median(sides[0]), 1e-9)
        print(what, measure, len(runs), *cells, f"{ratio:.2f}", sep="\t", flush=True)


def load(when: str) -> None:
    """Prints the load of the machine at the `when` of the program, over 1, 5 and 15 minutes."""
    print(f"machine at the {when}", "load, 1 5 15 min", "-", "{:.1f} {:.1f} {:.1f}".format(*os.getloadavg()),
          *["-"] * 4, sep="\t", flush=True)


def answered(what: str, command: list, folder: Path, checkouts: list[Path], count: int, given: str = os.devnull) -> None:
    """Times `command`, the words after the binary, `count` times on each build after three more."""
    def pair() -> tuple:
        return tuple(timed([str(checkout / BINARY), *command], folder, ENVIRONMENT, given) for checkout in checkouts)
    for _ in range(3 if count > 5 else 0):
        pair()
    told(what, [pair() for _ in range(count)])


def main() -> None:
    checkouts, sizes = [Path(path).resolve() for path in sys.argv[1:3]], [int(size) for size in sys.argv[3:]]
    print("what", "measure", "runs", "before, median", "before, quartiles", "after, median", "after, quartiles",
          "after / before", sep="\t")
    load("start")
    rebuilt = (("release build of the crate alone", BUILD, ENVIRONMENT),
               ("check of the crate alone, not incremental", CHECK, WHOLE),
               ("check after a touch, incremental as by default", CHECK, ENVIRONMENT))
    for what, command, environment in rebuilt:
        for checkout in checkouts:
            subprocess.run(command, cwd=checkout, env=environment, check=True, capture_output=True)
        runs = []
        for _ in range(5):
            for checkout in checkouts:
                (checkout / "src" / "main.rs").touch()
            runs.append(tuple(timed(command, checkout, environment) for checkout in checkouts))
        told(what, runs)
    bytes_ = [(checkout / BINARY).stat().st_size for checkout in checkouts]
    print("release binary", "size, bytes", 1, bytes_[0], "-", bytes_[1], "-", f"{bytes_[1] / bytes_[0]:.2f}", sep="\t")
    for folder, dialect, column in EXAMPLES:
        for command, rest in (("lineage", []), ("trace", [column]), ("graph", [])):
            answered(f"{command}, {folder}", [command, "--dialect", dialect, *rest, folder], checkouts[0], checkouts, 40)
    for size in sizes:
        with tempfile.TemporaryDirectory() as out:
            given = ["--seed", "7", "--size", str(size), "--out", out]
            subprocess.run([sys.executable, "scripts/bench.py", "generate", *given], cwd=checkouts[0], check=True)
            for estate in (path for path in sorted(Path(out).iterdir()) if size < 1000 or path.name not in HEAVY):
                dialect, count = "tsql" if estate.name == "wide" else "duckdb", 10 if size < 1000 else 3
                files = ["tables.sql", "writes.sql"]
                request = str(estate / "request.json")
                answered(f"request, {estate.name} of {size} writes", ["-"], estate, checkouts, count, request)
                for command, rest in (("graph", []), ("lineage", []), ("trace", ["last.a"])):
                    words = [command, "--dialect", dialect, *rest, *files]
                    answered(f"{command}, {estate.name} of {size} writes", words, estate, checkouts, count)
    load("end")


if __name__ == "__main__":
    main()
