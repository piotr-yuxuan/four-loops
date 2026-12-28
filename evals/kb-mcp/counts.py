# SPDX-License-Identifier: EUPL-1.2
"""Count what a checkout of kb-mcp is made of, the same way for each checkout.

    python3 -B counts.py 0.1.27=<checkout> 0.2.1=<checkout> > counts.tsv

It needs a Python that reads what it counts, so 3.14. Each checkout has a `.venv` with the program,
pytest and ruff; the ruff of the first measures all. Only files that git tracks are counted.
Nothing is written in a checkout, and the program and its tests are loaded with an empty home.
"""

import ast
import json
import math
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

import python_source

# Runs the entry point that pyproject.toml names, and prints its parser in place of parsing: for
# each command that can be run, the options and arguments that its help shows, --help aside.
PARSER = """
import argparse, importlib, json, sys
def shown(parser, name=""):
    below = [a for a in parser._actions if isinstance(a, argparse._SubParsersAction)]
    for command, inner in (below[0].choices if below else {}).items():
        yield from shown(inner, f"{name} {command}".strip())
    if not below:
        kept = (a for a in parser._actions if a.help != argparse.SUPPRESS and a.dest != "help")
        yield name, [max(a.option_strings, key=len, default=f"<{a.dest}>") for a in kept]
def told(parser, *_):
    print(json.dumps(dict(shown(parser))))
    sys.exit()
argparse.ArgumentParser.parse_args = told
module, _, function = sys.argv.pop().partition(":")
sys.argv = ["kb-mcp", "--help"]
getattr(importlib.import_module(module), function)()
"""
COLLECT = "-m pytest tests --collect-only -q -p no:cacheprovider".split()

type Counted = dict[str, tuple[int, str]]  # what: the figure, and how it was counted


def run(checkout: Path, *command: str) -> str:
    """Give what a command prints, run in a checkout with an empty home, writing no cache there."""
    with tempfile.TemporaryDirectory() as home:
        environment = {"HOME": home, "PATH": os.environ["PATH"], "PYTHONDONTWRITEBYTECODE": "1"}
        return subprocess.run(
            command, cwd=checkout, env=environment, stdout=subprocess.PIPE, text=True, check=True
        ).stdout


def tracked(checkout: Path, *patterns: str) -> dict[Path, str]:
    """Read the files that git tracks and that one of these patterns names."""
    names = run(checkout, "git", "ls-files", "-z", "--", *patterns).split("\0")
    return {checkout / name: (checkout / name).read_text("utf-8") for name in names if name}


def words(texts: dict[Path, str]) -> int:
    """Count the words of some files: what white space separates."""
    return sum(len(text.split()) for text in texts.values())


def lines(texts: dict[Path, str]) -> int:
    """Count the physical lines of some files."""
    return sum(text.count("\n") for text in texts.values())


def source(checkout: Path, ruff: Path) -> Counted:
    """Count the Python of `src/`."""
    texts = tracked(checkout, "src/*.py")
    trees = {path: ast.parse(text) for path, text in texts.items()}
    code = [python_source.code(text) for text in texts.values()]
    kinds = [type(node) for tree in trees.values() for node in ast.walk(tree)]
    long = {
        (str(path), row): length
        for path, tree in trees.items()
        for row, length in python_source.lengths(tree).items()
    }
    found = python_source.complexity(run(checkout, str(ruff), *python_source.RUFF))
    hard = sorted(found[place] for place in long)
    below = {path.relative_to(checkout / "src"): tree for path, tree in trees.items()}
    running = {path: python_source.at_run_time(tree) for path, tree in below.items()}
    circles = python_source.circles(below)
    return {
        "src: Python files": (len(texts), "files that git tracks"),
        "src: physical lines": (lines(texts), "every line of these files"),
        "src: lines of code": (
            sum(each[0] for each in code),
            "not blank, and more than a comment; docstrings count, as in the project's own rule",
        ),
        "src: lines of code outside docstrings": (sum(each[1] for each in code), "the same rule"),
        "src: tokens of code": (
            sum(each[2] for each in code),
            "Python's tokenizer; no comment, docstring or layout, so that no line break counts",
        ),
        "src: types": (
            kinds.count(ast.ClassDef) + kinds.count(ast.TypeAlias),
            "class definitions and type statements, inner ones included",
        ),
        "src: functions with a body": (
            len(long),
            "def and async def, methods and inner ones too; a docstring, ... or pass is no body",
        ),
        "src: longest function": (max(long.values()), "lines from its def to its end"),
        "src: functions over 60 lines": (sum(each > 60 for each in long.values()), "the same"),
        "src: functions of complexity above 10": (
            sum(each > 10 for each in hard),
            "McCabe, by ruff C901, with no exemption",
        ),
        "src: highest complexity": (hard[-1], "ruff C901"),
        "src: complexity, 90th percentile": (
            hard[math.ceil(0.9 * len(hard)) - 1],
            "ruff C901, nearest rank, over the functions with a body",
        ),
        "src: groups of modules that import each other in circles": (
            len(python_source.circles(running)),
            "import statements that run; a module loaded by its name in a text is not seen",
        ),
        "src: such groups, with the imports for type checkers": (
            len(circles),
            "every import statement",
        ),
        "src: modules in the largest of these": (max(circles, default=0), "the same"),
    }


def offered(checkout: Path) -> Counted:
    """Count what the program needs and what it offers."""
    project = tomllib.loads((checkout / "pyproject.toml").read_text("utf-8"))
    locked = tomllib.loads((checkout / "uv.lock").read_text("utf-8"))["package"]
    entry = project["project"]["scripts"]["kb-mcp"]
    commands = json.loads(run(checkout, str(checkout / ".venv/bin/python"), "-c", PARSER, entry))
    settings = (checkout / "docs/reference/settings.md").read_text("utf-8")
    return {
        "dependencies to run": (len(project["project"]["dependencies"]), "pyproject.toml"),
        "dependencies to develop": (len(project["dependency-groups"]["dev"]), "pyproject.toml"),
        "packages locked": (len(locked) - 1, "uv.lock, for every platform, kb-mcp aside"),
        "commands": (len(commands), "those that can be run, from the program's own parser"),
        "options and arguments": (
            sum(map(len, commands.values())),
            "each that the help of a command shows, --help aside, summed over the commands",
        ),
        "options and arguments by name": (
            len({each for held in commands.values() for each in held}),
            "the same, each name once",
        ),
        "settings": (
            len(set(re.findall(r"^\|(?:[^|]*\|)? `(KB_MCP_\w+)` \|", settings, re.MULTILINE))),
            "variables in the first or second cell of a row of docs/reference/settings.md",
        ),
    }


def around(checkout: Path) -> Counted:
    """Count the tests, the entries and the pages."""
    collected = run(checkout, str(checkout / ".venv/bin/python"), *COLLECT).splitlines()
    tests, pages = tracked(checkout, "tests/*.py"), tracked(checkout, "docs/*.md", "README.md")
    entries, claims = tracked(checkout, "src/*CONCEPT.md"), tracked(checkout, "src/*CONCEPT.als")
    return {
        "tests: Python files": (len(tests), "files that git tracks"),
        "tests: physical lines": (lines(tests), "every line of these files"),
        "tests: collected": (
            sum("::" in row for row in collected),
            "pytest --collect-only tests; each case of a parametrized test is one",
        ),
        "entries: words of CONCEPT.md": (words(entries), "what white space separates"),
        "entries: lines of CONCEPT.als": (lines(claims), "every line of these files"),
        "docs: words of docs/reference/concepts.md": (
            words(tracked(checkout, "docs/reference/concepts.md")),
            "what white space separates; the concepts were defined there before the entries",
        ),
        "docs: Markdown pages": (len(pages), "docs/ and README.md, as git tracks them"),
        "docs: words": (words(pages), "what white space separates, code and tables included"),
        "AGENTS.md: words": (words(tracked(checkout, "AGENTS.md")), "what white space separates"),
    }


def main() -> None:
    """Write the table of the checkouts that the command line names."""
    checkouts = {
        name: Path(path).resolve() for name, path in (a.split("=", 1) for a in sys.argv[1:])
    }
    ruff = next(iter(checkouts.values())) / ".venv/bin/ruff"
    tables = [source(path, ruff) | offered(path) | around(path) for path in checkouts.values()]
    print("what", *checkouts, "how it was counted", sep="\t")
    for what, (_, how) in tables[0].items():
        print(what, *(table[what][0] for table in tables), how, sep="\t")


if __name__ == "__main__":
    main()
