"""What the programs of this folder share: the copies of static-sql-lineage, the closed sessions, and the hidden cases run on what one left."""

import contextlib
import fcntl
import json
import os
import re
import secrets
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

import session

HERE = Path(__file__).resolve().parent

# As `session.settings` does for a session that is kept: the inner wall holds each command, and one in ten would be refused for want of a permission.
session.SETTINGS["permissions"]["allow"] = ["Bash"]

COMMIT = "f4e5abb"  # of static-sql-lineage, public: the merge that laid it out by five concepts
WAYS = ("nothing", "words", "whole")
CARGO, TOOL = Path("/var/tmp/cargo"), Path("/var/tmp/bin")  # where a session sees the crates, and four-loops where it has it
TOOLS = Path("/var/tmp/tools")  # and where a check of the cases sees its files
CACHE = session.WORK / "target" / "four-loops"  # of the tool's verdicts on claims, in a folder that git ignores
WORDS = tomllib.loads((HERE / "words.toml").read_text())
REQUESTS = HERE / "requests"
BINARY = "target/debug/static-sql-lineage"


def git(folder, *command):
    """Runs git without the user's configuration, nor any program that the configuration of a copy could name."""
    alone = os.environ | {"GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
    whole = ["git", "-c", "core.fsmonitor=false", "-c", f"core.hooksPath={os.devnull}", "-C", folder, *command]
    return subprocess.run(whole, env=alone, check=True, capture_output=True).stdout


def unpack(repository, commit, work, left_out=()):
    """Puts the files of a commit in a folder, but for the paths `left_out`."""
    subprocess.run(["tar", "-x", "-C", work], input=git(repository, "archive", commit, "--", ".", *left_out), check=True)


def new_copy(folder):
    """An empty repository, under a name of its own until it is whole."""
    half = folder / "half-made"
    shutil.rmtree(half, ignore_errors=True)
    half.mkdir(parents=True)
    git(half, "init", "-q", "-b", "main")
    with (half / ".git" / "info" / "exclude").open("a") as excluded:
        excluded.write("__pycache__/\n")
    git(half, "config", "user.name", "maintainer")
    git(half, "config", "user.email", "maintainer@example.invalid")
    return half


def commit(half, message="The project as it stands"):
    """Makes all that a copy holds its one commit, or its next, though nothing had changed in it."""
    git(half, "add", "-A")
    git(half, "-c", "commit.gpgsign=false", "commit", "-q", "--allow-empty", "-m", message)


def files_of(copy):
    """What a copy has committed: the digest of each file, by its path."""
    lines = git(copy, "ls-tree", "-r", "-z", "HEAD").decode().split("\0")
    return {path: said for said, path in (line.split("\t") for line in lines if line)}


def places(folder, sessions, runs="runs"):
    """Where each session lies, under a name that tells nothing, since a session can see it. A session is a tuple of words, such as a
    moment and a way."""
    kept = folder / runs / "which.json"
    if not kept.exists():
        kept.parent.mkdir(exist_ok=True)
        kept.write_text(json.dumps([[*each, secrets.token_hex(4)] for each in sessions]))
    return {tuple(each): kept.parent / dull for *each, dull in json.loads(kept.read_text())}


@contextlib.contextmanager
def alone(folder):
    """Ends the program if another one runs sessions in this folder, and keeps others out meanwhile."""
    with (folder / "lock").open("w") as lock:  # which the system lets go when this program ends, however it does
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            sys.exit("another `run` is at work in this folder")
        yield


def measured(place, made, dollars):
    """What a session took, and how much it changed."""
    end, base = session.read(place / "said.jsonl", dollars), git(made, "rev-parse", "HEAD").decode().strip()
    changed = git(place / "work", "diff", "--numstat", "--no-ext-diff", "--no-textconv", base, "HEAD").decode().splitlines()
    return {"turns": end["turns"], "dollars": round(end["dollars"], 2), "minutes": round(end["minutes"], 1), "files": len(changed),
            "lines": sum(int(count) for line in changed for count in line.split("\t")[:2] if count != "-")}


def copied(source, target):
    """A copy that keeps the times of the files, by which cargo knows what it has built, and that shares their blocks where the disk can."""
    target.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cp", "-a", "--reflink=auto", source, target], check=True)


def variables(folder, way="nothing"):
    """What the commands of a session find in their environment besides: cargo without a network, and for the tool where Alloy lies."""
    cargo = {"CARGO_HOME": str(CARGO), "CARGO_NET_OFFLINE": "true", "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_BUILD_JOBS": "4"}
    alloy = json.loads((folder / "tool" / "alloy.json").read_text()) if way == "whole" else {}
    return cargo | alloy


def behind(folder, work, *command, way="nothing", shown=(), seconds=1200):
    """Runs a command in a copy, behind the outer wall: whether it ended well, and what it said."""
    tools = [(folder / "tool", TOOL)] if way == "whole" else []
    whole = [*session.walls(work, [(folder / "crates", CARGO), *tools, *shown]), *command]
    for _ in range(3):
        ran = subprocess.run(whole, env=session.environment([TOOL] if tools else []) | variables(folder, way), stdin=subprocess.DEVNULL,
                             capture_output=True, text=True, timeout=seconds, check=False)
        if not ran.stderr.startswith("bwrap: Can't create"):  # Nix took a folder of its store away meanwhile
            break
    return ran.returncode == 0, ran.stdout + ran.stderr


def closed(folder, place, prompt, way="nothing", tools=None, turns=80, dollars=4, plan=None, more=()):
    """Plays one closed session in `place`, in a copy of its way or, without tools, in an empty folder, unless it is there already. It
    gives how the session ended. `more` is shown to it besides."""
    record = place / "said.jsonl"
    if not record.exists() or session.read(record, dollars)["how"] == "cut":
        if place.exists():
            place.rename(place.with_name(f"{place.name}.cut-{len(list(place.parent.glob(f'{place.name}.cut-*')))}"))
        shown = [(folder / "crates", CARGO), *([(folder / "tool", TOOL)] if way == "whole" else []), *more]
        for _ in range(3):  # a wall may fail before the session begins, where Nix takes a folder of its store away meanwhile
            shutil.rmtree(place, ignore_errors=True)
            place.mkdir(parents=True)
            if tools == "":
                (place / "work").mkdir()
            else:
                copied(folder / "copies" / way, place / "work")
            session.session(prompt, place / "work", record, shown=shown, first=[TOOL] if way == "whole" else [], plan=plan, turns=turns,
                            dollars=dollars, variables=variables(folder, way), tools=tools)
            if record.stat().st_size:
                break
    end = session.read(record, dollars)
    print(f"{place.parent.name}/{place.name}: {end['how']} after {end['turns']} turns, {end['dollars']:.2f} dollars", flush=True)
    return end


def last_words(place):
    """What a session said at its end."""
    ends = [event for event in session.events(place / "said.jsonl") if event.get("type") == "result"]
    return ends[-1].get("result", "") if ends else ""


def told_in_json(text):
    """The last object in JSON of a text, or nothing where there is none."""
    decoder = json.JSONDecoder()
    for at in reversed([match.start() for match in re.finditer(r"\{", text)]):
        try:
            found, end = decoder.raw_decode(text[at:])
        except json.JSONDecodeError:
            continue
        if not text[at + end:].strip(" \n`"):
            return found
    return None


def try_cases(folder, work, cases):
    """Builds what lies in `work` and runs hidden cases on it: whether all pass, and what they said."""
    built, said = behind(folder, work, "cargo", "build", "--locked", "-q")
    if not built:
        return False, f"it does not build\n{said[-3000:]}"
    shown = [(HERE / "cases.py", TOOLS / "cases.py"), (cases, TOOLS / "cases.json")]
    return behind(folder, work, "python3", TOOLS / "cases.py", TOOLS / "cases.json", BINARY, shown=shown)


def left_by(folder, place):
    """What a session committed, unpacked beside its record with what cargo had built of the bare copy."""
    left = place / "left"
    shutil.rmtree(left, ignore_errors=True)
    left.mkdir()
    unpack(place / "work", "HEAD", left)
    copied(folder / "copies" / "nothing" / "target", left / "target")
    return left


def spent(folder):
    """What every closed session of a folder cost, those that were cut short too, but for those that never began."""
    records = (record for shape in ("runs/*", "pilots/*", "desks/*/*") for record in folder.glob(f"{shape}/said.jsonl"))
    return sum(session.read(record, 4)["dollars"] for record in records if record.stat().st_size)
