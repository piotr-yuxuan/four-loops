# SPDX-License-Identifier: EUPL-1.2
"""Time both versions of kb-mcp at the same work, in turn, and see how much memory each takes.

    NEW/.venv/bin/python times.py OLD NEW SCRATCH

OLD and NEW are clones of the two versions, each with its `.venv`; SCRATCH is a folder to make.
Both follow the folders `chat` and `worklog` of NEW/sandbox, 34 documents. Each piece of work is
done RUNS times by each version, one after the other, and who goes first changes each time. The
processor's time is that of the command and of all that it started; it says more than the clock
does on a machine that has other work, whose load is written beside it. It writes `times.tsv`
beside this file: medians, and the quartiles in brackets.

Both have what Python compiled of them the first time, as anybody who uses them has. NumPy has one
thread: with one for each core, they turn while they wait, and add to either version a second of
processor that no clock shows.

A refresh of the old version ends with status 1, as it finds no model to say what words mean; by
then all that this work asks of it is done, which is checked.
"""

from __future__ import annotations

import csv
import json
import os
import subprocess
import sys
import tempfile
import time
from itertools import count
from pathlib import Path
from statistics import median, quantiles

import yaml
from programs import NEW, OLD, Program, run

RUNS = 24
ONE_THREAD = {"OPENBLAS_NUM_THREADS": "1"}


def command(program: Program, said: list[str], environ: dict[str, str]) -> tuple[float, ...]:
    """Run a command to its end: seconds by the clock, seconds of processor, and MB at its peak."""
    with tempfile.TemporaryFile() as out:
        begun = time.perf_counter()
        started = subprocess.Popen(
            [program.command, *said], env=environ, stdout=out, stderr=subprocess.DEVNULL
        )
        _, status, used = os.wait4(started.pid, 0)
        spent = time.perf_counter() - begun
        started.returncode = os.waitstatus_to_exitcode(status)
        out.seek(0)
        whole = b"index: done" in out.read() if program.version == OLD else False
    if started.returncode and not (said[0] == "refresh" and whole):
        raise SystemExit(f"{program.version}: {said} ended with {started.returncode}")
    return spent, used.ru_utime + used.ru_stime, used.ru_maxrss / 1024


class Server:
    """The program as agents ask it: one process that stays, and answers over MCP."""

    def __init__(self, program: Program, environ: dict[str, str]) -> None:
        """Start it, and wait until it is ready."""
        self.numbers = count(1)
        self.process = subprocess.Popen(
            [program.command, "serve"],
            env=environ,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
        )
        hello = {"protocolVersion": "2025-06-18", "capabilities": {}}
        self.call("initialize", hello | {"clientInfo": {"name": "times", "version": "1"}})
        self.send({"method": "notifications/initialized"})

    def send(self, said: dict) -> None:
        """Send one message."""
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0"} | said) + "\n")
        self.process.stdin.flush()

    def call(self, method: str, given: dict) -> dict:
        """Ask for something, and give what comes for it."""
        number = next(self.numbers)
        self.send({"id": number, "method": method, "params": given})
        for line in self.process.stdout:
            if (came := json.loads(line)).get("id") == number:
                return came["result"]
        raise SystemExit("The server left.")

    def used(self) -> float:
        """Give the seconds of processor that it has spent so far."""
        # How Linux numbers the clock of another process, all of its threads together.
        return time.clock_gettime((~self.process.pid << 3) | 2)

    def ask(self, question: str) -> tuple[float, ...]:
        """Ask a question: seconds by the clock, seconds of processor, and MB at its peak."""
        before, begun = self.used(), time.perf_counter()
        came = self.call("tools/call", {"name": "ask", "arguments": {"question": question}})
        spent, used = time.perf_counter() - begun, self.used() - before
        if came.get("isError") or not came["content"][0]["text"]:
            raise SystemExit("The server gave no answer.")
        said = Path(f"/proc/{self.process.pid}/status").read_text(encoding="utf-8")
        return spent, used, int(said.partition("VmHWM:")[2].split()[0]) / 1024


def line(what: str, version: str, runs: list[tuple[float, ...]], load: float) -> dict[str, object]:
    """Give a line of the table."""

    def spread(values: tuple[float, ...]) -> str:
        low, _, high = quantiles(values, n=4)
        return f"{median(values):.3f} ({low:.3f} to {high:.3f})"

    clock, processor, memory = zip(*runs, strict=True)
    return {
        "work": what,
        "version": version,
        "runs": len(runs),
        "clock_s": spread(clock),
        "processor_s": spread(processor),
        "peak_mb": f"{median(memory):.0f}",
        "load": f"{load:.0f}",
    }


def main() -> None:
    """Do each piece of work with each version in turn, and write down what it took."""
    checkouts, scratch = dict(zip((OLD, NEW), map(Path, sys.argv[1:3]), strict=True)), sys.argv[3]
    sandbox = checkouts[NEW] / "sandbox"
    questions = [
        one["question"]
        for bank in ("chat", "worklog")
        for one in yaml.safe_load((sandbox / bank / "golden.yaml").read_text(encoding="utf-8"))
    ]
    usual = {one: Program(one, checkouts[one], Path(scratch) / "usual" / one) for one in checkouts}
    environs = {one: usual[one].environ(sandbox, site=False) | ONE_THREAD for one in usual}
    for version, program in usual.items():
        Path(environs[version]["HOME"]).mkdir(parents=True)
        for said in program.setup(sandbox, site=False):
            run([program.command, *said], environs[version])
    servers = {one: Server(usual[one], environs[one]) for one in usual}

    def first_refresh(version: str, number: int) -> tuple[float, ...]:
        fresh = Program(version, checkouts[version], Path(scratch) / f"first-{number}" / version)
        environ = fresh.environ(sandbox, site=False) | ONE_THREAD
        environ["PYTHONPYCACHEPREFIX"] = environs[version]["PYTHONPYCACHEPREFIX"]
        Path(environ["HOME"]).mkdir(parents=True)
        for said in fresh.setup(sandbox, site=False):
            if said[0] == "follow":
                run([fresh.command, *said], environ)
        return command(fresh, ["refresh", "--yes"], environ)

    works = {
        "a question typed": lambda one, at: command(
            usual[one], ["ask", questions[at]], environs[one]
        ),
        "a question to the server": lambda one, at: servers[one].ask(questions[at]),
        "a refresh with nothing new": lambda one, _: command(
            usual[one], ["refresh", "--yes"], environs[one]
        ),
        "a first refresh": first_refresh,
        "--help": lambda one, _: command(usual[one], ["--help"], environs[one]),
    }
    rows = []
    for what, work in works.items():
        runs, loads = {OLD: [], NEW: []}, []
        # The first time counts for nothing: it compiles what the others find compiled.
        for at in range(-1, RUNS):
            loads.append(os.getloadavg()[0])
            for version in (OLD, NEW) if at % 2 else (NEW, OLD):
                runs[version].append(work(version, at))
        rows += [line(what, one, runs[one][1:], median(loads)) for one in runs]
    for server in servers.values():
        server.process.stdin.close()
        server.process.wait()
    with Path(__file__).with_name("times.tsv").open("w", encoding="utf-8", newline="") as table:
        writer = csv.DictWriter(table, rows[0], delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


if __name__ == "__main__":
    main()
