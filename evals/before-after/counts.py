"""Count the Rust of checkouts of static-sql-lineage, side by side, as a TSV.

    nix develop -c python3 counts.py BEFORE AFTER A_DAY_LATER > counts.tsv    # from a checkout, for its tools

tokei, clippy and cargo count what they can.  The rest is read here from the tokens of the sources,
comments and strings set apart: no macro is expanded, and `#[cfg(test)]` items are left out of src/.
"""

import json
import os
import re
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

# A comment, a string, a character, a lifetime, a word, a path's `::`, or any other sign.
TOKEN = re.compile(
    r"""(?P<line>//[^\n]*)|(?P<block>/\*)|(?P<string>[bc]?r(?P<hash>\#*)".*?"(?P=hash)|[bc]?"(?:\\.|[^"\\])*")"""
    r"""|(?P<char>b?'(?:\\(?:u\{[^}]*\}|x..|.)|[^\\'])')|(?P<life>'\w+)|(?P<word>(?:r\#)?\w+)|(?P<path>::)|(?P<sign>\S)""",
    re.S,
)
OPEN, CLOSE = "([{", ")]}"
# What stands before the `impl` or the `trait` of an item, and not before the `impl` of a type.
STARTS = ("}", "]", ";", ")", "pub", "unsafe")


def read(source: str) -> tuple[list[tuple[str, int]], str]:
    """The tokens of `source`, each with its line, a string or a character as `""`; and the text of
    its comments."""
    tokens, comments, at = [], [], 0
    while match := TOKEN.search(source, at):
        at, line = match.end(), source.count("\n", 0, match.start()) + 1
        if match["block"]:
            depth = 1
            while depth:
                mark = re.compile(r"/\*|\*/").search(source, at)
                depth, at = depth + (1 if mark[0] == "/*" else -1), mark.end()
            comments.append(source[match.start() + 2:at - 2])
        elif match["line"]:
            comments.append(match["line"].lstrip("/!"))
        elif not match["life"]:
            tokens.append(('""' if match["string"] or match["char"] else match[0], line))
    return tokens, "\n".join(comments)


def past(tokens: list, at: int) -> int:
    """The token after the group that opens at `at`."""
    depth = 0
    while True:
        depth += (tokens[at][0] in OPEN) - (tokens[at][0] in CLOSE)
        at += 1
        if not depth:
            return at


def body(tokens: list, at: int) -> int:
    """The token that opens the body of the item whose head goes on at `at`, or that ends it: `;`."""
    while tokens[at][0] not in "{;":
        at = past(tokens, at) if tokens[at][0] in "([" else at + 1
    return at


def without_tests(tokens: list) -> list:
    """`tokens` without the items under `#[cfg(test)]`."""
    words, kept, at = [word for word, _ in tokens], [], 0
    while at < len(tokens):
        if words[at:at + 7] == ["#", "[", "cfg", "(", "test", ")", "]"]:
            end = body(tokens, at + 7)
            at = past(tokens, end) if words[end] == "{" else end + 1
        else:
            kept.append(tokens[at])
            at += 1
    return kept


def items(tokens: list) -> tuple[list[tuple[str, int, int]], int, int]:
    """The functions with a body, each its name, its first line and its number of lines; the number of
    functions that a trait only declares; and that of types, no associated type among them."""
    functions, declared, types, within = [], 0, 0, 0
    for at, (word, line) in enumerate(tokens[:-1]):
        named = re.match(r"[A-Za-z_]", tokens[at + 1][0])
        if word in ("impl", "trait") and at >= within and (not at or tokens[at - 1][0] in STARTS):
            within = past(tokens, body(tokens, at))
        if word == "fn" and named:
            end = body(tokens, at)
            if tokens[end][0] == "{":
                functions.append((tokens[at + 1][0], line, tokens[past(tokens, end) - 1][1] - line + 1))
            declared += tokens[end][0] == ";"
        types += bool(named) and (word in ("struct", "enum", "trait") or word == "type" and at >= within)
    return functions, declared, types


def paths(tokens: list, at: int, prefix: tuple = ()) -> tuple[list[tuple], int]:
    """The paths of the `use` tree that starts at `at`, braces expanded, and the token after it."""
    found = []
    while True:
        word = tokens[at][0]
        if word == "{":
            at += 1
            while tokens[at][0] != "}":
                more, at = paths(tokens, at, prefix)
                found += more
                at += tokens[at][0] == ","
            return found, at + 1
        prefix, at = (*prefix, word), at + 1
        if tokens[at][0] != "::":
            return [prefix], at + 2 * (tokens[at][0] == "as")
        at += 1


def named(tokens: list, children: set[str]) -> list[tuple[tuple, bool]]:
    """The paths by which the code of a module names another, `use` trees expanded, each with whether a
    `pub use` exports it again; `children` are the names of the modules within it."""
    found, at, starts = [], 0, children | {"crate", "self", "super"}
    while at < len(tokens):
        if tokens[at][0] == "use":
            again = at > 0 and tokens[at - 1][0] in ("pub", ")")
            more, at = paths(tokens, at + 1)
            found += [(path, again) for path in more if path[0] in starts]
        elif tokens[at][0] in starts and tokens[at + 1][0] == "::" and tokens[at - 1][0] != "::":
            end = at
            while tokens[end + 1][0] == "::" and re.match(r"\w", tokens[end + 2][0]):
                end += 2
            found.append((tuple(word for word, _ in tokens[at:end + 1:2]), False))
            at = end + 1
        else:
            at += 1
    return found


def imports(sources: dict[tuple, list], resolved: bool) -> set[tuple]:
    """The edges between modules, those of `sources` by their paths: from each to the one that a path
    of its code names, in a `use` or not.  Where `resolved`, a name that a module exports again leads
    to the module that has it, and the `pub use` itself is no edge."""
    written, exported = [], {}
    for module, tokens in sources.items():
        children = {other[-1] for other in sources if other and other[:-1] == module}
        for path, again in named(tokens, children):
            start = {"crate": (), "super": module[:-1]}.get(path[0], module)
            whole = start + (path if path[0] in children else path[1:])
            if again:
                exported[(*module, whole[-1])] = whole
            if not (again and resolved):
                written.append((module, whole))

    def module_of(whole: tuple) -> tuple:
        """The module that has what `whole` names."""
        head = next((whole[:n] for n in range(len(whole), 0, -1) if whole[:n] in exported), None)
        if resolved and head and head not in sources:
            return module_of(exported[head] + whole[len(head):])
        return next(whole[:n] for n in range(len(whole), -1, -1) if whole[:n] in sources)

    return {(module, module_of(whole)) for module, whole in written if module_of(whole) != module}


def cycles(edges: set[tuple]) -> str:
    """The number of strongly connected components larger than one, and what each holds."""
    reach = {node: {node} for edge in edges for node in edge}
    while any(not reach[other] <= reach[one] for one, other in edges):
        for one, other in edges:
            reach[one] = reach[one] | reach[other]
    found = {frozenset(other for other in reach[node] if node in reach[other]) for node in reach}
    found = sorted((sorted("::".join(node) or "main" for node in one) for one in found if len(one) > 1), key=len)
    return f"{len(found)}" + "".join(f"; {len(one)}: {', '.join(one)}" for one in reversed(found))


def run(checkout: Path, *command: str, **environment: str) -> str:
    """What `command` prints on standard output in `checkout`, whose own `target/` cargo builds in: by its
    whole path, since the tests run the program from other folders."""
    target = str(checkout / "target")
    environment = {**os.environ, "CARGO_TARGET_DIR": target, "CARGO_BUILD_BUILD_DIR": target, **environment}
    done = subprocess.run(command, cwd=checkout, env=environment, capture_output=True, text=True)
    if done.returncode and "test result: FAILED" not in done.stdout:
        sys.exit(f"{command} in {checkout}: status {done.returncode}: {done.stderr[-2000:]}")
    return done.stdout


def scores(checkout: Path) -> list[tuple[int, str]]:
    """clippy's cognitive complexity of each function and closure of the program, forced on."""
    with tempfile.TemporaryDirectory() as folder:
        (Path(folder) / "clippy.toml").write_text("cognitive-complexity-threshold = 0\n")
        (checkout / "src" / "main.rs").touch()
        lines = run(checkout, "cargo", "clippy", "--locked", "-j", "4", "--message-format=json", "--",
                    "--force-warn", "clippy::cognitive_complexity", CLIPPY_CONF_DIR=folder).splitlines()
    found = []
    for message in (json.loads(line).get("message") for line in lines):
        score = re.search(r"cognitive complexity of \((\d+)/", message["message"]) if isinstance(message, dict) else None
        if score:
            [span] = [span for span in message["spans"] if span["is_primary"]]
            text = span["text"][0]["text"][span["text"][0]["highlight_start"] - 1:span["text"][0]["highlight_end"] - 1]
            found.append((int(score[1]), f"{span['file_name']}:{span['line_start']} {text}"))
    return sorted(found, reverse=True)


def counted(checkout: Path) -> dict[tuple[str, str], object]:
    """Each count of `checkout`, by what it is and what counts it."""
    rows, here, texts = {}, "counts.py", {}
    size = dict(line.split() for line in run(checkout, "make", "size").splitlines())
    for folder in ("src", "tests"):
        texts[folder] = {path: path.read_text(encoding="utf-8") for path in sorted((checkout / folder).rglob("*.rs"))}
        rows[f"files of Rust, {folder}/", here] = len(texts[folder])
        rows[f"lines of Rust, {folder}/", "wc -l"] = sum(text.count("\n") for text in texts[folder].values())
    rows["lines of code, src/ without workaround.rs", "make size (tokei)"] = size["src"]
    rows["lines of code, workaround.rs", "make size (tokei)"] = size["workaround"]
    rows["lines of code, src/", "make size (tokei), the two added"] = int(size["src"]) + int(size["workaround"])
    rows["lines of code, tests/", "make size (tokei)"] = size["tests"]
    others = [path for path in (checkout / "src").rglob("CONCEPT.*")]
    rows["lines of the entries and their claims, src/**/CONCEPT.*", "wc -l"] = sum(
        path.read_text(encoding="utf-8").count("\n") for path in others)
    for folder in ("src", "tests"):
        rows[f"words of comments, {folder}/", here] = sum(len(read(text)[1].split()) for text in texts[folder].values())
    sources = {}
    for path, text in texts["src"].items():
        parts = path.relative_to(checkout / "src").with_suffix("").parts
        sources[() if parts == ("main",) else parts[:-1] if parts[-1] == "mod" else parts] = without_tests(read(text)[0])
    found = {module: items(tokens) for module, tokens in sources.items()}
    functions = [(lines, f"{'/'.join(module) or 'main'} {name}")
                 for module, (all_, _, _) in found.items() for name, _, lines in all_]
    rows["types, src/", here] = sum(types for _, _, types in found.values())
    rows["functions with a body, src/", here] = len(functions)
    rows["functions that a trait only declares, src/", here] = sum(declared for _, declared, _ in found.values())
    rows["lines of the longest function, src/", here] = "{}: {}".format(*max(functions))
    rows["lines of a function, median and 90th percentile, src/", here] = spread([lines for lines, _ in functions])
    rows["functions over 60 lines, src/", here] = sum(lines > 60 for lines, _ in functions)
    lint = "cargo clippy, cognitive_complexity forced on, threshold 0"
    scored = scores(checkout)
    own = [(score, name) for score, name in scored if not name.split(" ", 1)[1].startswith(("|", "move"))]
    rows["functions scored", lint] = len(own)
    rows["closures scored, each apart from its function", lint] = len(scored) - len(own)
    over = [f"{score} {name}" for score, name in scored if score > 10]
    rows["functions and closures with a complexity over 10", lint] = "; ".join([str(len(over)), *over])
    rows["complexity of a function, median and 90th percentile", lint] = spread([score for score, _ in own])
    rows["highest complexity of a function", lint] = "{} {}".format(*max(own))
    rows["modules, src/ (a file each)", here] = len(sources)
    for resolved, how in ((True, "exported names followed"), (False, "as written")):
        edges = imports(sources, resolved)
        rows[f"imports between modules, {how}", here] = len(edges)
        rows[f"cycles of modules, {how}", here] = cycles(edges)
    tops = {(one[:1], other[:1]) for one, other in edges if one[:1] != other[:1]}
    rows["imports between the folders and files at the top of src/", here] = len(tops)
    rows["cycles of these folders and files", here] = cycles(tops)
    rows["cycles of these folders and files, without main.rs", here] = cycles({edge for edge in tops if () not in edge})
    results = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", run(
        checkout, "cargo", "test", "--locked", "-j", "4", "--no-fail-fast", "--", "--test-threads=4"))
    for at, result in enumerate(("passed", "failed", "ignored")):
        rows[f"tests {result}", "cargo test --locked --no-fail-fast"] = sum(int(result[at]) for result in results)
    return rows


def spread(values: list[int]) -> str:
    """The median and the 90th percentile of `values`."""
    return f"{statistics.median(values):g}, {statistics.quantiles(values, n=10)[8]:g}"


def main() -> None:
    found = [counted(Path(checkout).resolve()) for checkout in sys.argv[1:]]
    print("what", *["before", "after", "a day later"][:len(found)], "command or program", sep="\t")
    for what, how in found[0]:
        print(what, *[rows[what, how] for rows in found], how, sep="\t")


if __name__ == "__main__":
    main()
