# SPDX-License-Identifier: EUPL-1.2
"""Say whether the two versions differ by more than chance, question by question.

    python3 paired.py

It reads `answers.tsv` beside this file. Each comparison sets two columns side by side on the same
questions: how many are better, worse and alike; the exact sign test, two-sided, on those that
differ; and the mean difference, with the middle 95% of 10,000 means over questions drawn anew.
"""

from __future__ import annotations

import csv
import random
from math import comb
from pathlib import Path
from statistics import fmean, quantiles

DRAWN = 10_000
SEED = 20261228
BANKS = {
    "chat": ("chat",),
    "worklog": ("worklog",),
    "chat and worklog": ("chat", "worklog"),
    "site": ("site",),
    "all": ("chat", "worklog", "site"),
}
# Each pair is what may be better, then what it is compared with.
PAIRS = (("new", "old"), ("new_cut", "old"), ("new", "old_more"))


def sign_test(better: int, worse: int) -> float:
    """Give how often chance alone would part the questions at least as unevenly."""
    differ, fewer = better + worse, min(better, worse)
    return min(1.0, 2 * sum(comb(differ, one) for one in range(fewer + 1)) / 2**differ)


def between(differences: list[float]) -> tuple[float, float]:
    """Give the middle 95% of the means of as many questions, drawn again with replacement."""
    drawing = random.Random(SEED)
    means = [fmean(drawing.choices(differences, k=len(differences))) for _ in range(DRAWN)]
    cuts = quantiles(means, n=40)
    return cuts[0], cuts[-1]


def compared(rows: list[dict[str, str]], one: str, other: str) -> str:
    """Compare two columns over some questions, in one line."""
    differences = [float(row[one]) - float(row[other]) for row in rows]
    better, worse = (sum(sign * each > 0 for each in differences) for sign in (1, -1))
    low, high = between(differences)
    return (
        f"  {one:8}{fmean(float(row[one]) for row in rows):.2f}"
        f"  {other:9}{fmean(float(row[other]) for row in rows):.2f}"
        f"  better {better:3}  worse {worse:3}  alike {len(rows) - better - worse:3}"
        f"  sign test p {sign_test(better, worse):.2g}"
        f"  difference {fmean(differences):+.2f}, 95% {low:+.2f} to {high:+.2f}"
    )


def read_for_each(rows: list[dict[str, str]], version: str) -> str:
    """Say how much an agent reads for each piece of evidence that the first answers hold."""
    read = sum(int(row[f"{version}_chars"]) for row in rows)
    found = sum(float(row[version]) * int(row["pieces"]) for row in rows)
    pieces = sum(int(row["pieces"]) for row in rows)
    return (
        f"  {version}: {found:.0f} of {pieces} pieces found in {read:,} characters,"
        f" {read / found:,.0f} for each; {read / len(rows):,.0f} an answer"
    )


def main() -> None:
    """Print every comparison, bank by bank."""
    with Path(__file__).with_name("answers.tsv").open(encoding="utf-8", newline="") as table:
        every = list(csv.DictReader(table, delimiter="\t"))
    for name, banks in BANKS.items():
        rows = [row for row in every if row["bank"] in banks]
        print(f"{name}, {len(rows)} questions")
        for one, other in PAIRS:
            print(compared(rows, one, other))
        for version in ("old", "new"):
            print(read_for_each(rows, version))


if __name__ == "__main__":
    main()
