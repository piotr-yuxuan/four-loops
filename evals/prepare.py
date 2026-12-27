"""Gets the requests of the trial, before anything is counted: from closed authors, who have the bare copy and nothing on concepts.

    python3 trials/public/prepare.py propose FOLDER      five authors write eight requests each
    python3 trials/public/prepare.py sort FOLDER         two readers say which ideas the page or an entry names, and which are the same
    python3 trials/public/prepare.py choose FOLDER       which proposals are taken, in an order drawn once, printed
    python3 trials/public/prepare.py build FOLDER        for each of them, the hidden cases and a reference answer
    python3 trials/public/prepare.py check FOLDER        an agent holds each case against the words of its request
    python3 trials/public/prepare.py keep FOLDER         writes what is whole to `requests/`

Run it as `copies.py`. Each session is played once: the same command goes on after a stop.
"""

import json
import random
import re
import sys
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import ground
from ground import REQUESTS, WORDS, bench

AT_ONCE = 8
SEED = "097"
WANTED = {("trap", True): 8, ("trap", False): 8, ("alike", None): 3, ("plain", None): 2}
SPARE = 2  # with a trap, of each half, built beside those that are wanted, since a request may prove unfit


def every(jobs, do):
    with ThreadPoolExecutor(AT_ONCE) as pool:
        return list(pool.map(do, jobs))


def propose(folder):
    every(range(len(WORDS["areas"])), lambda at: ground.closed(
        folder, folder / "desks" / "propose" / str(at), WORDS["author"].format(area=WORDS["areas"][at]), turns=120, dollars=8))


def proposals(folder):
    """All that the authors wrote, in an order that is drawn once, each under a name of its own."""
    found = []
    for place in sorted((folder / "desks" / "propose").glob("[0-9]")):
        found += json.loads((place / "work" / "proposals.json").read_text())
    random.Random(SEED).shuffle(found)
    for at, each in enumerate(found):
        each["name"] = f"{at:02d}-{re.sub(r'[^a-z0-9-]', '', each['name'].lower())}"
    return found


def sort(folder):
    whole = folder / "copies" / "whole"
    entries = [(whole / "src" / name / "CONCEPT.md").read_text() for name in ("answer", "catalog", "dialect", "lineage", "write")]
    page = (folder / "copies" / "words" / "AGENTS.md").read_text().split("## The words of this project", 1)[1]
    ideas = "\n".join(f"{at}. {each['idea']}" for at, each in enumerate(proposals(folder)) if each["kind"] != "plain")
    prompt = WORDS["sorter"].format(texts="\n\n".join(["# The page", page, *(f"# A longer text\n\n{entry}" for entry in entries)]), ideas=ideas)
    every(range(2), lambda at: ground.closed(folder, folder / "desks" / "sort" / str(at), prompt, tools="", turns=5))


def sorted_by(folder):
    """What the two readers say of each idea, by its number: `named` where both name it, and by what; the numbers that either says are the same."""
    said = [{each["number"]: each for each in ground.told_in_json(ground.last_words(folder / "desks" / "sort" / str(at)))["ideas"]} for at in range(2)]
    return {number: {"by": sorted({each[number]["named"] for each in said}),
                     "same": {each[number]["same_as"] for each in said} - {None}} for number in said[0]}


def choose(folder, spare=0):
    """The proposals that are taken: the first ones in the drawn order that fill each group, without one whose idea was taken before."""
    told, taken, left = sorted_by(folder), [], Counter({group: count + spare * (group[0] == "trap") for group, count in WANTED.items()})
    for number, each in enumerate(proposals(folder)):
        by = told.get(number, {"by": [], "same": set()})
        # An idea on which the two readers part is in neither half.
        parted = each["kind"] == "trap" and "neither" in by["by"] and len(by["by"]) > 1
        named = "neither" not in by["by"] if each["kind"] == "trap" else None
        if parted or left[each["kind"], named] == 0 or by["same"] & {one["number"] for one in taken}:
            continue
        left[each["kind"], named] -= 1
        taken.append(each | {"number": number, "named": by["by"][-1] if named else "neither" if named is False else ""})
    return taken


def build(folder):
    def one(each):
        prompt = WORDS["builder"].format(cases=ground.TOOLS / "cases.py", **{key: each[key] for key in ("request", "idea", "right")})
        ground.closed(folder, folder / "desks" / "build" / each["name"], prompt, turns=120, dollars=6,
                      more=[(ground.HERE / "cases.py", ground.TOOLS / "cases.py")])
    every(choose(folder, SPARE), one)


def built(folder, each):
    """What a builder left: the request, the cases and the change as a patch, or nothing where a part is missing."""
    place = folder / "desks" / "build" / each["name"]
    said, work = ground.told_in_json(ground.last_words(place)), place / "work"
    if not said or not said.get("done") or not all((work / name).exists() for name in ("cases.json", "request.txt")):
        return None
    base = bench.git(folder / "copies" / "nothing", "rev-parse", "HEAD").decode().strip()
    return {"request": (work / "request.txt").read_text().strip(), "cases": json.loads((work / "cases.json").read_text()), "stood": said.get("stood", ""),
            "answer": bench.git(work, "diff", "--binary", "--no-ext-diff", "--no-textconv", base, "HEAD").decode()}


def check(folder):
    def one(each):
        if what := built(folder, each):
            prompt = WORDS["checker"].format(request=what["request"], cases=json.dumps(what["cases"], indent=1, ensure_ascii=False))
            ground.closed(folder, folder / "desks" / "check" / each["name"], prompt, turns=60, dollars=4)
    every(choose(folder, SPARE), one)


def keep(folder):
    """Writes each request whose cases pass on its answer and tell it from the bare copy, once those that do not follow from its words are out."""
    left = Counter(WANTED)

    def tried(each):
        what, said = built(folder, each), ground.told_in_json(ground.last_words(folder / "desks" / "check" / each["name"]))
        if not what or not said:
            return each, what, "a part is missing"
        follows = {case["name"] for case in said["cases"] if case["follows"]}
        what["cases"] = [case for case in what["cases"] if case["name"] in follows]
        place = folder / "desks" / "build" / each["name"]
        (place / "cases.json").write_text(json.dumps(what["cases"], indent=1, ensure_ascii=False) + "\n")
        right, why = ground.try_cases(folder, ground.left_by(folder, place), place / "cases.json")
        _, bare = ground.try_cases(folder, folder / "copies" / "nothing", place / "cases.json")
        fails = bare.count("WRONG\t")
        return each, what, "" if right and fails and len(what["cases"]) > 2 else f"{fails} cases fail on the bare copy, and on the answer: {why[-600:]}"

    for each, what, wrong in every(choose(folder, SPARE), tried):
        group = each["kind"], each["named"] != "neither" if each["kind"] == "trap" else None
        if wrong:
            print(f"left out: {each['name']} {group}: {wrong}")
            continue
        spare = not left[group]  # its group is full: it may serve as a pilot, and counts for nothing
        left[group] -= not spare
        place = REQUESTS / each["name"]
        place.mkdir(parents=True, exist_ok=True)
        about = {key: each[key] for key in ("kind", "named", "idea", "stands", "second", "right")} | {"request": what["request"], "stood": what["stood"], "spare": spare}
        (place / "about.json").write_text(json.dumps(about, indent=1, ensure_ascii=False) + "\n")
        (place / "cases.json").write_text(json.dumps(what["cases"], indent=1, ensure_ascii=False) + "\n")
        (place / "answer.patch").write_text(what["answer"])
        print(f"kept{' to spare' if spare else ''}: {each['name']} {group}, {len(what['cases'])} cases")
    print(f"still wanted: {dict(+left) or 'nothing'}; spent: {ground.spent(folder):.2f} dollars")


def main():
    does = {"propose": propose, "sort": sort, "build": build, "check": check, "keep": keep}
    if len(sys.argv) != 3 or sys.argv[1] not in {*does, "choose"}:
        sys.exit(__doc__)
    folder = Path(sys.argv[2]).resolve()
    if sys.argv[1] == "choose":
        for each in choose(folder, SPARE):
            print(each["name"], each["kind"], each["named"], each["idea"], sep="\t")
        return
    does[sys.argv[1]](folder)
    print(f"spent: {ground.spent(folder):.2f} dollars")


if __name__ == "__main__":
    main()
