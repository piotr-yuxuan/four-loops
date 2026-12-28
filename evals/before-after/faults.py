"""Run each case of faults.toml on a build of static-sql-lineage, and print how often it answers right.

    python3 faults.py BINARY > faults-<commit>.tsv

Each run is a new process in a folder that holds the case's files alone.  A right answer ends with
the case's status, and has in what it prints each text of `holds` and none of `lacks`.
"""

import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

# The version from which on a case takes its `later` form, that of the newer command line.
LATER = (0, 1, 27)


def runs_of(case: dict, binary: str) -> list[tuple[int, str]]:
    """The status and the text of each run of `case`."""
    with tempfile.TemporaryDirectory() as folder:
        for name, text in case.get("files", {}).items():
            (Path(folder) / name).write_text(text, encoding="utf-8")
        found = []
        for _ in range(case.get("runs", 20)):
            done = subprocess.run([binary, *case["args"]], input=case.get("stdin", ""), cwd=folder,
                                  capture_output=True, text=True, timeout=60, check=False)
            found.append((done.returncode, done.stdout + done.stderr))
        return found


def right(case: dict, status: int, text: str) -> bool:
    """Whether one run answers as SQL's meaning, or the project's own documents, say."""
    return (status == case.get("status", 0)
            and all(held in text for held in case.get("holds", []))
            and not any(lacked in text for lacked in case.get("lacks", [])))


def main() -> None:
    binary = str(Path(sys.argv[1]).resolve())
    version = subprocess.run([binary, "--version"], capture_output=True, text=True, check=True).stdout.split()[1]
    later = tuple(int(part) for part in version.split(".")) >= LATER
    cases = tomllib.loads(Path(__file__).with_name("faults.toml").read_text(encoding="utf-8"))["case"]
    print("fault", "case", "runs", "right answers", "verdict", "distinct outputs", sep="\t")
    for case in cases:
        case |= case.get("later", {}) if later else {}
        found = runs_of(case, binary)
        count = sum(right(case, *run) for run in found)
        verdict = {0: "wrong", len(found): "right"}.get(count, "varies")
        print(case["fault"], case["case"], len(found), count, verdict, len(set(found)), sep="\t", flush=True)


if __name__ == "__main__":
    main()
