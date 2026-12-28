# SPDX-License-Identifier: EUPL-1.2
"""What Python source is made of: its lines of code, its functions, and who imports whom."""

import ast
import io
import json
import re
import sys
import tokenize
from pathlib import Path

LAYOUT = {
    tokenize.COMMENT,
    tokenize.NL,
    tokenize.NEWLINE,
    tokenize.INDENT,
    tokenize.DEDENT,
    tokenize.ENCODING,
    tokenize.ENDMARKER,
}
FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef)
DOCUMENTED = (ast.Module, ast.ClassDef, *FUNCTIONS)
RUFF = (
    "check --isolated --no-cache --ignore-noqa --exit-zero --select C901"
    " --config lint.mccabe.max-complexity=0 --output-format json src"
).split()


def docstring_lines(tree: ast.Module) -> set[int]:
    """Give the numbers of the lines on which the docstrings of a module stand."""
    held = set()
    for node in ast.walk(tree):
        if isinstance(node, DOCUMENTED) and ast.get_docstring(node, clean=False) is not None:
            held.update(range(node.body[0].lineno, node.body[0].end_lineno + 1))
    return held


def code(text: str) -> tuple[int, int, int]:
    """Count the lines of code of a module, those outside docstrings, and the tokens there.

    A line of code is not blank and holds more than a comment, so that docstrings count: it is
    the rule that kb-mcp's own test of its size had, from November 2026.
    """
    rows, said = text.split("\n"), docstring_lines(ast.parse(text))
    tokens = [
        token
        for token in tokenize.generate_tokens(io.StringIO(text).readline)
        if token.type not in LAYOUT
    ]
    held = {n for token in tokens for n in range(token.start[0], token.end[0] + 1)}
    held = {n for n in held if rows[n - 1].strip()}
    return len(held), len(held - said), sum(token.start[0] not in said for token in tokens)


def has_body(function: ast.AST) -> bool:
    """Say whether a function does something: a docstring, `...` and `pass` do nothing."""
    return any(
        not isinstance(each, ast.Pass)
        and not (isinstance(each, ast.Expr) and isinstance(each.value, ast.Constant))
        for each in function.body
    )


def lengths(tree: ast.Module) -> dict[int, int]:
    """Give the length of each function with a body, by the line of its `def`."""
    return {
        node.lineno: node.end_lineno - node.lineno + 1
        for node in ast.walk(tree)
        if isinstance(node, FUNCTIONS) and has_body(node)
    }


def complexity(told: str) -> dict[tuple[str, int], int]:
    """Read what ruff said, asked with RUFF: the McCabe complexity of each function."""
    return {
        (each["filename"], each["location"]["row"]): int(
            re.search(r"\((\d+) > 0\)", each["message"])[1]
        )
        for each in json.loads(told)
    }


def at_run_time(tree: ast.Module) -> ast.Module:
    """Give a module without what stands at its top under `if TYPE_CHECKING:`, which never runs."""
    kept = [
        node
        for node in tree.body
        if not (isinstance(node, ast.If) and ast.unparse(node.test) == "TYPE_CHECKING")
    ]
    return ast.Module(kept, tree.type_ignores)


def imported(tree: ast.Module, modules: set[str]) -> set[str]:
    """Give which of these modules a module imports, by any import statement in it."""
    targets = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            targets |= {each.name for each in node.names}
        elif isinstance(node, ast.ImportFrom):
            if node.level:
                sys.exit("A relative import, which this program does not follow.")
            whole = {f"{node.module}.{each.name}" for each in node.names}
            targets |= {each if each in modules else node.module for each in whole}
    return targets & modules


def circles(trees: dict[Path, ast.Module]) -> list[int]:
    """Give the size of each group of modules that all reach each other by their imports.

    The modules are given by their paths below the folder that holds the package.
    """
    named = {
        ".".join(path.with_suffix("").parts).removesuffix(".__init__"): tree
        for path, tree in trees.items()
    }
    reached = {name: imported(tree, set(named)) - {name} for name, tree in named.items()}
    before = None
    while reached != before:
        before = reached
        reached = {
            name: seen.union(*(before[each] for each in seen)) for name, seen in before.items()
        }
    groups = {
        frozenset(each for each in seen if name in reached[each])
        for name, seen in reached.items()
        if name in seen
    }
    return sorted(map(len, groups), reverse=True)
