"""Runs the hidden cases of a request on a build of the program, through its command line alone.

    python3 cases.py CASES BINARY

CASES is a list in JSON. A case has a `name`; `files`, each text by its path; `args`; and, where they are needed, `stdin`, the `status` that is
expected, 0 if it is not given, the whole of the output, `is`, parts that the output `has` or `lacks`, and parts that the errors have, `errors`.
It prints a line for each case, and ends with 1 where one of them fails.
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

KEYS = {"name", "files", "args", "stdin", "status", "is", "has", "lacks", "errors"}


def wrong_with(case, binary):
    """What a build does otherwise than a case expects."""
    if odd := set(case) - KEYS:
        return [f"no such key: {', '.join(sorted(odd))}"]
    with tempfile.TemporaryDirectory() as folder:
        for path, text in case.get("files", {}).items():
            Path(folder, path).parent.mkdir(parents=True, exist_ok=True)
            Path(folder, path).write_bytes(text.encode())
        try:
            ran = subprocess.run([binary, *case["args"]], cwd=folder, input=case.get("stdin", "").encode(), capture_output=True, timeout=30, check=False)
        except subprocess.TimeoutExpired:
            return ["it does not end within thirty seconds"]
    out, errors = ran.stdout.decode(errors="replace"), ran.stderr.decode(errors="replace")
    checks = [(ran.returncode == case.get("status", 0), f"status {ran.returncode}: {errors[-300:]}"),
              ("is" not in case or out.strip() == case.get("is", "").strip(), f"another output: {out[:1500]}"),
              *((part in out, f"without {part!r}: {out[:1500]}") for part in case.get("has", [])),
              *((part not in out, f"with {part!r}: {out[:1500]}") for part in case.get("lacks", [])),
              *((part in errors, f"errors without {part!r}: {errors[:500]}") for part in case.get("errors", []))]
    return [said for right, said in checks if not right]


def main():
    cases, binary = json.loads(Path(sys.argv[1]).read_text()), str(Path(sys.argv[2]).resolve())
    wrong = {case["name"]: wrong_with(case, binary) for case in cases}
    for name, why in wrong.items():
        print(f"{'WRONG' if why else 'right'}\t{name}{': ' if why else ''}{'; '.join(why)}")
    sys.exit(1 if any(wrong.values()) or not wrong else 0)


if __name__ == "__main__":
    main()
