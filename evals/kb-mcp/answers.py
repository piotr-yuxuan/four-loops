# SPDX-License-Identifier: EUPL-1.2
"""Ask both versions of kb-mcp the same questions, and see which answer holds the words expected.

    NEW/.venv/bin/python answers.py OLD NEW SCRATCH

OLD and NEW are clones of the two versions, each with its `.venv`; SCRATCH is a folder to make.
Both read the invented company of NEW/sandbox: `chat` and `worklog` as folders, in one copy, and
`corpus` and `jira` as a site, in another. It writes `answers.tsv` beside this file, and every
answer as it was printed in SCRATCH/answers.json.

An answer holds a piece of evidence when it has the same words in the same order, whatever marks,
signs, capitals or line ends stand among them. The columns, for each question:

    pieces     how many pieces of evidence answer it, each from another document
    old, new   the share of them that the first answer holds
    new_cut    the same of the new answer, cut to the length of the old one
    old_more   the same of the old answers, asked on until as long as the new one, and cut to it
    old_chars, new_chars   the length of each first answer
"""

from __future__ import annotations

import csv
import json
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path

import yaml
from programs import MORE, NEW, OLD, Program, run

AT_ONCE = 4
# The longest that the old version is asked on, however long the new answer is.
MOST_PAGES = 12
BANKS = {"chat": "chat/golden.yaml", "worklog": "worklog/golden.yaml", "site": "golden.yaml"}
LINK = re.compile(r"!?\[([^\]]*)\]\([^)]*\)")
WORD = re.compile(r"[^\W_]+")


@dataclass(frozen=True)
class Asked:
    """A question of a bank, and all that was answered to it."""

    bank: str
    id: str
    evidence: list[str]
    old: str
    old_more: str
    new: str

    def row(self) -> dict[str, object]:
        """Give the line of the table."""

        def share(answer: str) -> str:
            held = sum(holds(answer, one) for one in self.evidence)
            return f"{held / len(self.evidence):g}"

        return {
            "id": self.id,
            "bank": self.bank,
            "pieces": len(self.evidence),
            "old": share(self.old),
            "new": share(self.new),
            "new_cut": share(self.new[: len(self.old)]),
            "old_more": share(self.old_more[: max(len(self.new), len(self.old))]),
            "old_chars": len(self.old),
            "new_chars": len(self.new),
        }


def words(text: str) -> str:
    """Give the words of a text alone, with a space on either side of each."""
    bare = LINK.sub(r"\1", text.replace("\\", ""))
    return f" {' '.join(WORD.findall(bare.casefold()))} "


def holds(answer: str, evidence: str) -> bool:
    """Say whether an answer has these words, in this order and with no other among them."""
    return words(evidence) in words(answer)


def make(program: Program, sandbox: Path, *, site: bool) -> None:
    """Make the copy of a version; its texts of the site come from the invented one."""
    environ = program.environ(sandbox, site=site)
    Path(environ["HOME"]).mkdir(parents=True)
    begins = [program.command]
    if site:
        here = Path(__file__).with_name("invented_site.py")
        begins = [str(program.checkout / ".venv" / "bin" / "python"), str(here), str(sandbox)]
    for command in program.setup(sandbox, site=site):
        run([*begins, *command], environ)


def ask(old: Program, new: Program, sandbox: Path, bank: str, question: dict) -> Asked:
    """Ask both versions one question, and the old one on until it has said as much."""
    site = bank == "site"
    from_old, from_new = (one.environ(sandbox, site=site) for one in (old, new))
    said = run([new.command, "ask", question["question"]], from_new).rstrip()
    pages = [run([old.command, "ask", question["question"]], from_old).rstrip()]
    while sum(map(len, pages)) < len(said) and len(pages) < MOST_PAGES:
        if not (more := MORE.search(pages[-1])):
            break
        command = [old.command, "ask", question["question"], "--cursor", more[1]]
        pages.append(run(command, from_old).rstrip())
    evidence = list(question["evidence"].values())
    return Asked(bank, question["id"], evidence, pages[0], "\n".join(pages), said)


def main() -> None:
    """Make both copies of each version, ask everything, and write it down."""
    checkouts, scratch = dict(zip((OLD, NEW), map(Path, sys.argv[1:3]), strict=True)), sys.argv[3]
    sandbox = checkouts[NEW] / "sandbox"
    asked = []
    for site, banks in ((False, ("chat", "worklog")), (True, ("site",))):
        folder = Path(scratch) / ("site" if site else "folders")
        old, new = (Program(one, checkouts[one], folder / one) for one in (OLD, NEW))
        for program in (old, new):
            make(program, sandbox, site=site)
        for bank in banks:
            questions = yaml.safe_load((sandbox / BANKS[bank]).read_text(encoding="utf-8"))
            with ThreadPoolExecutor(AT_ONCE) as several:
                coming = [several.submit(ask, old, new, sandbox, bank, one) for one in questions]
                asked += [one.result() for one in coming]
    kept = json.dumps([vars(one) for one in asked], ensure_ascii=False, indent=1)
    (Path(scratch) / "answers.json").write_text(kept, encoding="utf-8")
    rows = [one.row() for one in asked]
    with Path(__file__).with_name("answers.tsv").open("w", encoding="utf-8", newline="") as table:
        writer = csv.DictWriter(table, rows[0], delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


if __name__ == "__main__":
    main()
