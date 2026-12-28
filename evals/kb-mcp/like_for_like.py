# SPDX-License-Identifier: EUPL-1.2
"""Take out of the old kb-mcp the lines of the features that the new one let go.

    python3 -B like_for_like.py <0.1.27> <0.2.1> gone.tsv > like-for-like.tsv

`gone.tsv` was written by hand but for its lines, which this program measures again and refuses
where they differ, as it refuses a line named twice. A row names a module below `src/kb_mcp/`, or a
part of one after `::`: a function, a class, a method as Class.method, or lines as 10-20. A part
takes the blank lines and comments above it, so that the parts of a module make up the whole.
Lines are physical lines, docstrings and comments included. A row is "gone" where nobody can do
with 0.2.1 what these lines did, and "in doubt" where 0.2.1 serves the same need in another way.
"""

import ast
import sys
from collections import Counter
from pathlib import Path

TELLING = "every statement elsewhere that logs, traces, measures or shows progress"
SHARED = "imports and constants of the modules above, in proportion to what went of each"
LIBRARIES = {"structlog", "opentelemetry", "observability"}
TELLERS = {"structlog", "log", "span", "trace", "metrics", "TRACER", "METER", "task"}

type Lines = set[tuple[str, int]]  # a module's name and the number of a line in it


def parts(body: list[ast.stmt], first: int, before: str = "") -> dict[str, range]:
    """Give the lines of each function, class and method, by its name, from line `first` on."""
    found = {}
    for node in body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            found[before + node.name] = range(first, node.end_lineno + 1)
        if isinstance(node, ast.ClassDef):
            found |= parts(node.body, node.lineno + 1, f"{node.name}.")
        first = node.end_lineno + 1
    return found


def root(node: ast.AST | None) -> str:
    """Give the name that an expression begins with, as `log` of `log.info(...)`."""
    while isinstance(node, (ast.Call, ast.Attribute)):
        node = node.func if isinstance(node, ast.Call) else node.value
    return node.id if isinstance(node, ast.Name) else ""


def told(node: ast.AST, tellers: set[str]) -> range:
    """Give the lines of a statement that only logs, traces, measures or shows progress."""
    match node:
        case ast.Import(names=names) if {each.name.split(".")[0] for each in names} & LIBRARIES:
            return range(node.lineno, node.end_lineno + 1)
        case ast.ImportFrom(module=str(module)) if set(module.split(".")) & LIBRARIES:
            return range(node.lineno, node.end_lineno + 1)
        case ast.Expr(value=value) | ast.Assign(value=value) if root(value) in tellers:
            return range(node.lineno, node.end_lineno + 1)
        case ast.With(items=items, body=[first, *_]) if all(
            root(each.context_expr) in tellers for each in items
        ):
            return range(node.lineno, first.lineno)
    return range(0)


def telling(trees: dict[str, ast.Module]) -> Lines:
    """Give the lines of every such statement, with the instruments that a module makes for it."""
    found = set()
    for name, tree in trees.items():
        made = {
            node.targets[0].id
            for node in tree.body
            if isinstance(node, ast.Assign) and root(node.value) in {"METER", "metrics"}
        }
        for node in ast.walk(tree):
            found |= {(name, line) for line in told(node, TELLERS | made)}
    return found


def shared(trees: dict[str, ast.Module], gone: Lines) -> int:
    """Count the lines outside functions and classes, each module's by the share that went of it."""
    count = 0.0
    for name, tree in trees.items():
        within = {(name, line) for lines in parts(tree.body, 1).values() for line in lines}
        outside = {(name, line) for line in range(1, tree.end + 1)} - within - gone
        count += len(outside) * len(within & gone) / max(1, len(within))
    return round(count)


def read(package: Path) -> dict[str, ast.Module]:
    """Read each module of a package, by its path in it; `end` is the number of its last line."""
    trees = {}
    for path in sorted(package.rglob("*.py")):
        text = path.read_text("utf-8")
        trees[str(path.relative_to(package))] = tree = ast.parse(text)
        tree.end = text.count("\n")
    return trees


def named(trees: dict[str, ast.Module], what: str) -> Lines:
    """Give the lines that a row of `gone.tsv` names."""
    module, _, part = what.partition("::")
    tree = trees[module]
    if not part:
        return {(module, line) for line in range(1, tree.end + 1)}
    if part[0].isdigit():
        first, last = map(int, part.split("-"))
        return {(module, line) for line in range(first, last + 1)}
    return {(module, line) for line in parts(tree.body, 1)[part]}


def taken(trees: dict[str, ast.Module], rows: list[list[str]]) -> list[int]:
    """Measure each row, in its order; refuse a line that two of them name.

    The two rows of what is shared come last, that of what is gone before that of what is in doubt.
    """
    gone: dict[str, Lines] = {"gone": set(), "in doubt": set()}
    counts, apportioned = [], 0
    for what, _, _, sure in rows:
        every = gone["gone"] | gone["in doubt"]
        if what == SHARED:
            upto = shared(trees, gone["gone"] if sure == "gone" else every)
            counts.append(upto - apportioned)
            apportioned = upto
            continue
        lines = telling(trees) - every if what == TELLING else named(trees, what)
        if lines & every:
            sys.exit(f"{what}: named twice, at {sorted(lines & every)[0]}")
        gone[sure] |= lines
        counts.append(len(lines))
    return counts


def main() -> None:
    """Print what went by feature, and the old size without it beside the new one."""
    old, new = (read(Path(each) / "src/kb_mcp") for each in sys.argv[1:3])
    rows = [row.split("\t") for row in Path(sys.argv[3]).read_text("utf-8").splitlines()[1:]]
    counts = taken(old, rows)
    wrong = [
        f"{what}: {count} lines, and not {said}"
        for (what, said, *_), count in zip(rows, counts, strict=True)
        if str(count) != said
    ]
    if wrong:
        sys.exit("\n".join(wrong))
    before, after = (sum(tree.end for tree in trees.values()) for trees in (old, new))
    by_feature = Counter()
    for (_, _, feature, sure), count in zip(rows, counts, strict=True):
        by_feature[sure, feature] += count
    print("what", "lines", "new size over it", sep="\t")
    print("0.2.1", after, "", sep="\t")
    left = before
    print("0.1.27", left, f"{after / left:.0%}", sep="\t")
    for sure, heading in (("gone", "less what is gone"), ("in doubt", "less what is in doubt too")):
        for (_, feature), count in sorted(
            (each for each in by_feature.items() if each[0][0] == sure), key=lambda each: -each[1]
        ):
            print(f"- {feature}", -count, "", sep="\t")
            left -= count
        print(f"0.1.27 {heading}", left, f"{after / left:.0%}", sep="\t")


if __name__ == "__main__":
    main()
