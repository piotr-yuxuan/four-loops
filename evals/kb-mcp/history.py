# SPDX-License-Identifier: EUPL-1.2
"""Write how large `src/` was at each version of kb-mcp, and after each plan of the budget chain.

    python3 -B history.py <checkout> > history.tsv

The checkout holds the whole history with its tags. A version is a tag, from 0.1.5 on; a plan is
a merge on the main line after 0.1.10, before the program was written again.
"""

import functools
import re
import subprocess
import sys
from datetime import UTC, datetime

import python_source

FIRST = (0, 1, 5)
CHAIN = ("--first-parent", "--grep=^Merge plan", "0.1.10..0.1.27")


def git(checkout: str, *command: str) -> str:
    """Give what git prints in a checkout."""
    return subprocess.run(
        ("git", "-C", checkout, *command), stdout=subprocess.PIPE, text=True, check=True
    ).stdout


@functools.cache
def sizes(checkout: str, blob: str) -> tuple[int, int]:
    """Give the physical lines and the lines of code of a file, as git keeps it."""
    text = git(checkout, "cat-file", "blob", blob)
    return text.count("\n"), python_source.code(text)[0]


def main() -> None:
    """Print a row for each version and each plan, in the order of their dates."""
    checkout = sys.argv[1]
    tags = [tag for tag in git(checkout, "tag").split() if re.fullmatch(r"\d+\.\d+\.\d+", tag)]
    versions = [tag for tag in tags if tuple(map(int, tag.split("."))) >= FIRST]
    named = [(version, f"version {version}") for version in versions]
    for row in git(checkout, "log", "--format=%H %s", *CHAIN).splitlines():
        commit, _, title = row.partition(" ")
        named.append((commit, title.removeprefix("Merge ")))
    dated = sorted(
        (int(git(checkout, "log", "-1", "--format=%ct", commit)), commit, what)
        for commit, what in named
    )
    print("when, UTC", "what", "Python files", "physical lines", "lines of code", sep="\t")
    for second, commit, what in dated:
        listed = git(checkout, "ls-tree", "-r", commit, "--", "src").splitlines()
        files = [sizes(checkout, row.split()[2]) for row in listed if row.endswith(".py")]
        when = datetime.fromtimestamp(second, UTC).strftime("%Y-%m-%d %H:%M")
        print(when, what, len(files), *map(sum, zip(*files, strict=True)), sep="\t")


if __name__ == "__main__":
    main()
