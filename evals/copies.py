"""Makes the three copies of static-sql-lineage that the trial compares, and says whether they differ by what they should alone.

    python3 trials/public/copies.py make FOLDER CLONE TOOL     from a clone of static-sql-lineage, with the binary of four-loops TOOL
    python3 trials/public/copies.py try FOLDER

Run it in `nix develop` of static-sql-lineage, which gives cargo, with FOUR_LOOPS_ALLOY_JAR and JAVA_HOME set as for four-loops itself, and
FOUR_LOOPS_ALLOY_NATIVE where there is one. The crates are fetched once, into FOLDER/crates: the closed sessions have no network. FOLDER needs a
dull name, since a session can see it.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import ground
from ground import COMMIT, HERE, WAYS, bench

# What tells an agent of concepts in the project as it is, or serves its owner alone. The layout and the code stay.
LEFT_OUT = [f":!{path}" for path in (HERE / "left-out.txt").read_text().split()]
OF_THE_TOOL = (".claude", ".four-loops", "four-loops.toml", "src/*/CONCEPT.*", "src/*/CLAUDE.md")
FORK = "https://github.com/piotr-yuxuan/polyglot"
INSTRUCTIONS = """# static-sql-lineage

It says from the text of SQL alone which columns reach which: `README.md` tells it to a user, and `docs/protocol.md` says what each command
prints. It is written in Rust.

- `src/` holds the code, `tests/` its tests, and `docs/` its documentation.
- Run `cargo test`. There is no network here, and the tests need none.
- Commit your work on the current branch once these pass.
"""
OPENING = "Each concept of this project is one idea, with one folder."
CONCEPTS = "The concepts, each with its folder:"


def page_of(work):
    """The page that four-loops wrote in a copy, between its markers."""
    return (work / "AGENTS.md").read_text().split("<!-- four-loops:page", 1)[1].split("-->\n", 1)[1].split("<!-- /four-loops:page")[0].strip()


def words_alone(page):
    """The page as somebody has it who has no four-loops: without the rules that order one of its commands, nor a word of its files."""
    head, lines = page.split(f"\n\n{CONCEPTS}\n\n")
    title, _, rules = head.split("\n\n", 2)
    kept = [rule for rule in re.split(r"\n(?=- )", rules) if "`four-loops" not in rule]
    return "\n\n".join([title, OPENING, "\n".join(kept), CONCEPTS, lines]) + "\n"


def fetch(folder, clone):
    """The crates that the commit needs, with a configuration that finds them where a session sees them."""
    half = folder / "half-fetched"
    shutil.rmtree(half, ignore_errors=True)
    half.mkdir()
    bench.unpack(clone, COMMIT, half)
    subprocess.run(["cargo", "vendor", "--locked", "--versioned-dirs", folder / "crates" / "vendor"], cwd=half, check=True, capture_output=True)
    revision = re.search(r'polyglot", rev = "(\w+)"', (half / "Cargo.toml").read_text())[1]
    (folder / "crates" / "config.toml").write_text("\n".join([
        "[net]", "offline = true", "[source.crates-io]", 'replace-with = "vendored"', f'[source."git+{FORK}?rev={revision}"]', f'git = "{FORK}"',
        f'rev = "{revision}"', 'replace-with = "vendored"', "[source.vendored]", f'directory = "{ground.CARGO}/vendor"', ""]))
    shutil.rmtree(half)


def bare(folder, clone, made):
    """The copy *nothing*, built and tested."""
    half = bench.new_copy(folder)
    bench.unpack(clone, COMMIT, half, LEFT_OUT)
    bench.git(half, "apply", HERE / "bare.patch")
    (half / "AGENTS.md").write_text(INSTRUCTIONS)
    (half / "CLAUDE.md").write_text("@AGENTS.md\n")
    bench.commit(half)
    for command in (("test", "--locked"), ("clippy", "--locked", "--all-targets")):  # the second for whoever asks clippy, so that no session builds the engine
        good, said = ground.behind(folder, half, "cargo", *command)
        if not good:
            sys.exit(f"`cargo {command[0]}` does not pass in the bare copy: {said[-3000:]}")
    made.parent.mkdir(exist_ok=True)
    half.rename(made)


def make(folder, clone, tool):
    """*Nothing* first; then *whole*, which adds what the tool gives and the owner accepted; then *words*, from the page of *whole*."""
    copies = {way: folder / "copies" / way for way in WAYS}
    (folder / "tool").mkdir(parents=True, exist_ok=True)
    shutil.copy(tool, folder / "tool" / "four-loops")
    alloy = {name: str(Path(os.environ[name]).resolve()) for name in ("FOUR_LOOPS_ALLOY_JAR", "JAVA_HOME", "FOUR_LOOPS_ALLOY_NATIVE") if name in os.environ}
    if natives := alloy.pop("FOUR_LOOPS_ALLOY_NATIVE", None):  # which may lie in the home, that a session does not see
        shutil.copytree(natives, folder / "tool" / "natives", dirs_exist_ok=True)
        alloy["FOUR_LOOPS_ALLOY_NATIVE"] = str(bench.TOOLS / "natives")
    (folder / "tool" / "alloy.json").write_text(json.dumps(alloy | {"FOUR_LOOPS_CACHE": str(ground.CACHE)}))
    if not (folder / "crates" / "config.toml").exists():
        fetch(folder, clone)

    if not copies["nothing"].exists():
        bare(folder, clone, copies["nothing"])
    for way in ("whole", "words"):
        shutil.rmtree(copies[way], ignore_errors=True)
        ground.copied(copies["nothing"], copies[way])
    given = bench.git(clone, "archive", COMMIT, "--", *OF_THE_TOOL)
    subprocess.run(["tar", "-x", "-C", copies["whole"]], input=given, check=True)
    for command in ("page", "check"):
        good, said = ground.behind(folder, copies["whole"], "four-loops", command, way="whole")
        print(said[-1500:])
        if not good:
            sys.exit(f"`four-loops {command}` fails in the whole copy")
    shutil.rmtree(copies["whole"] / ".git" / "four-loops", ignore_errors=True)  # the journal of these two commands

    (copies["words"] / "AGENTS.md").write_text(f"{INSTRUCTIONS}\n{words_alone(page_of(copies['whole']))}")
    for way in ("whole", "words"):
        bench.git(copies[way], "add", "-A")
        bench.git(copies[way], "-c", "commit.gpgsign=false", "commit", "-q", "--amend", "--no-edit")
        bench.git(copies[way], "reflog", "expire", "--expire=now", "--all")  # which would tell that something was added
        bench.git(copies[way], "gc", "-q", "--prune=now")


def wrong_with(folder):
    """What is wrong with the copies, if anything."""
    copies = {way: folder / "copies" / way for way in WAYS}
    files = {way: bench.files_of(copy) for way, copy in copies.items()}
    tool = re.compile(r"\.claude/.+|\.four-loops/.+|four-loops\.toml|src/\w+/(CONCEPT\.(md|als)|CLAUDE\.md)")
    for way in ("words", "whole"):
        differ = {path for path, _ in files["nothing"].items() ^ files[way].items()} - {"AGENTS.md"}
        if odd := sorted(path for path in differ if way == "words" or path in files["nothing"] or not tool.fullmatch(path)):
            yield f"{way} differs from nothing by {', '.join(odd)}"
        if not (copies[way] / "AGENTS.md").read_text().startswith(INSTRUCTIONS):
            yield f"the instructions of {way} do not begin as those of nothing"
    told = re.compile(r"four-loops|\bconcepts?\b|CONCEPT", re.IGNORECASE)
    for path in files["nothing"]:
        if told.search((copies["nothing"] / path).read_text(errors="replace")):
            yield f"nothing tells of concepts in {path}"
    if "four-loops" in (copies["words"] / "AGENTS.md").read_text():
        yield "the words name the tool"
    for way, copy in copies.items():
        if bench.git(copy, "rev-list", "--count", "HEAD").strip() != b"1" or bench.git(copy, "status", "--porcelain"):
            yield f"{way} does not lie as its one commit"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("do", choices=("make", "try"))
    parser.add_argument("folder", type=Path)
    parser.add_argument("more", nargs="*", type=Path)
    given = parser.parse_args()
    if given.do == "make":
        clone, tool = given.more
        make(given.folder.resolve(), clone.resolve(), tool.resolve())
    wrong = list(wrong_with(given.folder.resolve()))
    print("\n".join(wrong) or "the three copies differ by what they should alone")
    sys.exit(1 if wrong else 0)


if __name__ == "__main__":
    main()
