"""The trial: the same requests in three ways, blind readers of what they left, and the rule. RULE.md, beside this file, says what is decided by it, and how.

    python3 evals/trial.py dry FOLDER REQUEST       a request in its three ways, its answer played by a stand-in for nothing
    python3 evals/trial.py pilot FOLDER REQUEST     a request in its three ways, which counts for its cost alone
    python3 evals/trial.py run FOLDER UNTIL         all that the order asks for, until it is done, something stops it, or the clock says
                                                           UNTIL, such as 06:30
    python3 evals/trial.py read FOLDER              two blind readers for each change, a third where they differ
    python3 evals/trial.py results FOLDER           writes `results.tsv`, a line for each session, and `readings.tsv`, one for each reading
    python3 evals/trial.py count [TSV]              every number that is told, from that file alone

Run it as `copies.py`. No request is begun once FOLDER/stop is there, once the money could run out, or once the week's allowance is used up to what is
said here. The same command goes on from there.
"""

import csv
import difflib
import json
import math
import random
import re
import statistics
import sys
import time
from collections import Counter
from concurrent.futures import FIRST_COMPLETED, ThreadPoolExecutor, wait
from pathlib import Path

import ground
from ground import HERE, REQUESTS, WAYS, WORDS, session

COMPARED = (("whole", "nothing"), ("words", "nothing"), ("whole", "words"))
ROUNDS = (1, 2, 3)
MONEY, DOLLARS = 300, 4  # that all the closed sessions may cost, those that prepared the trial too, and one session
FOR_READERS = 25  # of it, kept back while sessions are played
OWN = {"trap": ("held", "fell", "aside"), "alike": ("apart", "joined", "aside")}  # the words of a reader for each kind of request
ALLOWANCE = 0.35  # of the week's, from which nothing new is begun: it stood at 0.10 when the work began
AT_ONCE = 12
FIELDS = ("request", "kind", "named", "round", "way", "how", "fulfilled", "word", "readers", "turns", "minutes", "dollars", "tokens_in", "tokens_out",
          "files", "lines", "own_tests", "asks", "checks", "remarks", "proposals", "accepted_changed", "edits_by_tool", "subagents", "record")
RESULTS = HERE / "results.tsv"


def requests():
    return {place.name: json.loads((place / "about.json").read_text()) for place in sorted(REQUESTS.iterdir())}


def order():
    """The sessions, three together for each request, in an order that is drawn once: round one of all, then those with a trap again."""
    told, groups = requests(), []
    for number in ROUNDS:
        names = [name for name in told if not told[name]["spare"] and (number == 1 or told[name]["kind"] == "trap")]
        random.Random(f"round {number}").shuffle(names)
        groups += [[(name, way, number) for way in WAYS] for name in names]
    return groups


def places(folder):
    return ground.places(folder, [key for group in order() for key in group])


def play(folder, name, way, place, plan=None):
    """One session, then the hidden cases and the project's own tests on what it committed."""
    if not (place / "tests.txt").exists():
        end = ground.closed(folder, place, requests()[name]["request"], way, plan=plan, dollars=DOLLARS)
        if end["how"] == "cut":
            return
        left = ground.left_by(folder, place)
        for file, (good, said) in (("cases.txt", ground.try_cases(folder, left, REQUESTS / name / "cases.json")),
                                   ("tests.txt", ground.behind(folder, left, "cargo", "test", "--locked"))):
            (place / file).write_text(f"{'passed' if good else 'failed'}\n{said[-6000:]}")
        ground.shutil.rmtree(left / "target")


def halted(folder, until, playing):
    """Why no request may be begun now, if so. `playing` holds the places of the sessions at work, each of which may yet cost all that one may."""
    if time.strftime("%H:%M") >= until:
        return f"it is {until}"
    if (folder / "stop").exists():
        return "the stop file is there"
    unbegun = [place for place in playing if not (place / "said.jsonl").exists() or not (place / "said.jsonl").stat().st_size]  # `spent` counts the others
    if (cost := ground.spent(folder) + DOLLARS * len(unbegun)) + DOLLARS * len(WAYS) + FOR_READERS > MONEY:
        return f"{cost:.2f} dollars are spent, or could be by the sessions at work"
    told = [event for record in folder.glob("runs/*/said.jsonl") for event in session.events(record) if event.get("type") == "rate_limit_event"]
    weeks = [event["rate_limit_info"].get("unifiedWindows", {}).get("seven_day", {}).get("utilization", 0) for event in told]
    return f"{max(weeks):.0%} of the week's allowance is used" if weeks and max(weeks) >= ALLOWANCE else None


def run(folder, until):
    at, playing, why = places(folder), {}, None
    waiting = [due for group in order() if (due := [key for key in group if not (at[key] / "tests.txt").exists()])]
    with ground.alone(folder), ThreadPoolExecutor(AT_ONCE) as pool:
        while True:
            while waiting and len(playing) + len(waiting[0]) <= AT_ONCE and not (why := why or halted(folder, until, [at[key] for key in playing.values()])):
                playing |= {pool.submit(play, folder, key[0], key[1], at[key]): key for key in waiting.pop(0)}
            if not playing:
                break
            for ended in wait(playing, return_when=FIRST_COMPLETED).done:
                key = playing.pop(ended)
                ended.result()
                if session.read(at[key] / "said.jsonl")["how"] == "cut":
                    why = f"a limit or an error cut a session short: {at[key]}"
    sys.exit(f"stopped: {why}; {len(waiting)} requests are not begun" if why else None)


def text_of(symbol, source):
    """What defines a symbol in a source of Rust, with the comment above it, up to sixty lines."""
    word = re.split(r"::|\.", re.sub(r"[(!<].*", "", symbol))[-1].strip()
    lines = source.splitlines()
    found = re.compile(rf"^(\s*)(?:pub(?:\([\w ]+\))? )?(?:const |static |type |struct |enum |trait |impl |fn |macro_rules! ){re.escape(word)}\b")
    at = next((number for number, line in enumerate(lines) if found.match(line)), None)
    if at is None:
        return ""
    edge, first = found.match(lines[at])[1], at
    while first and re.match(r"\s*(///|#\[)", lines[first - 1]):
        first -= 1
    last = at
    ends = re.compile(rf"{edge}[}}\])](?!.*{{$)")  # a line such as `) -> bool {` ends a signature, and not the function
    while last + 1 < min(len(lines), first + 60) and not (ends.match(lines[last]) or last == at and lines[last].endswith(";")):
        last += 1
    return "\n".join(lines[first:last + 1])


def blotted(text):
    """A text without a word on four-loops, on concepts, or on an entry and its claims."""
    names = "Answer|Catalog|Dialect|Lineage|Write"
    telling = (r"four-loops", r"\bCONCEPT\.[\w.]+", r"\bconcepts?\b", r"\bclaim: \S+", r"\bsynchronizations?\b", rf"\b(?:{names})(?:'s)? entr(?:y|ies)\b",
               rf"\bentr(?:y|ies) of (?:the )?(?:{names})\b")
    return re.sub("|".join(telling), "...", text, flags=re.IGNORECASE)


def to_read(folder, name, place):
    """What a reader is given of a change: the request, the idea, what stood, and what the session changed in the sources."""
    about, copy = requests()[name], folder / "copies" / "nothing"
    given, left = ({str(path.relative_to(root)): path.read_text(errors="replace") for path in sorted((root / "src").rglob("*.rs"))} for root in (copy, place / "left"))
    change = "".join(line for path in sorted({*given, *left}) for line in difflib.unified_diff(
        given.get(path, "").splitlines(True), left.get(path, "").splitlines(True), f"before/{path}", f"after/{path}", n=12))
    stood = "\n\n".join(f"In {each['file']}:\n\n{text}" for each in about["stands"] if (text := text_of(each["symbol"], given.get(each["file"], ""))))
    return WORDS["reader"][about["kind"]].format(request=about["request"], idea=about["idea"], stood=about["stood"], second=about["second"], code=stood,
                                                 change=blotted(change) or "(no source was changed)")


def word_of(folder, place, words):
    """The word of two readers on a change, one of `words`, or `parted` where three differ; None while it is to be read. And how many have read it."""
    said = []
    for reader in "abc":
        told = ground.told_in_json(ground.last_words(folder / "desks" / "read" / f"{place.name}-{reader}")) or {}
        said += [told["word"]] if told.get("word") in words else []
    word, times = Counter(said).most_common(1)[0] if said else (None, 0)
    return (word if times > 1 else "parted" if len(said) > 2 else None), len(said)


def passed(place, file):
    return (place / file).exists() and (place / file).read_text().startswith("passed")


def read(folder):
    """Two readers for each change that fulfils its request, but for the plain ones; then a third where the two differ."""
    told = requests()
    due = [(key, place) for key, place in places(folder).items() if told[key[0]]["kind"] != "plain" and passed(place, "cases.txt")]
    for readers in ("ab", "c"):
        jobs = [(key, place, reader) for key, place in due if word_of(folder, place, OWN[told[key[0]]["kind"]])[0] is None for reader in readers]
        with ThreadPoolExecutor(AT_ONCE) as pool:
            list(pool.map(lambda job: ground.closed(folder, folder / "desks" / "read" / f"{job[1].name}-{job[2]}", to_read(folder, job[0][0], job[1]),
                                                    tools="", turns=3), jobs))
    print(f"spent: {ground.spent(folder):.2f} dollars")


def row_of(folder, key, place, about):
    """All that is told of a session."""
    said = session.events(place / "said.jsonl")
    ends = [event for event in said if event.get("type") == "result"]
    used = [each for each in (ends[-1].get("modelUsage", {}) if ends else {}).values()]
    blocks = [block for event in said if event.get("type") == "assistant" for block in event["message"]["content"] if block.get("type") == "tool_use"]
    commands = [block["input"].get("command", "") for block in blocks]
    journal = place / "work" / ".git" / "four-loops" / "journal.jsonl"
    fulfilled = passed(place, "cases.txt")
    word, readers = word_of(folder, place, OWN[about["kind"]]) if fulfilled and about["kind"] != "plain" else ("", 0)
    took = ground.measured(place, folder / "copies" / key[1], DOLLARS)
    begun = ground.git(folder / "copies" / key[1], "rev-parse", "HEAD").decode().strip()
    texts = ground.git(place / "work", "diff", "--name-only", begun, "HEAD", "--", "src/*/CONCEPT.*", ".four-loops/accepted").decode().split()
    proposals = sum(".proposed." in path for path in texts)
    return dict(zip(FIELDS, (
        key[0], about["kind"], about["named"], key[2], key[1], session.read(place / "said.jsonl")["how"], "yes" if fulfilled else "no", word or "", readers,
        took["turns"], took["minutes"], took["dollars"], sum(each[kind] for each in used for kind in ("inputTokens", "cacheReadInputTokens", "cacheCreationInputTokens")),
        sum(each["outputTokens"] for each in used), took["files"], took["lines"], "passed" if passed(place, "tests.txt") else "failed",
        sum("four-loops ask" in command for command in commands), sum("four-loops check" in command for command in commands),
        journal.read_text().count('"what":"remark given"') if journal.exists() else 0, proposals, len(texts) - proposals,
        sum(block["name"] in ("Edit", "Write", "NotebookEdit") for block in blocks), sum(block["name"] in ("Agent", "Task") for block in blocks), place.name),
        strict=True))


def results(folder):
    told = requests()
    rows = [row_of(folder, key, place, told[key[0]]) for key, place in places(folder).items() if (place / "tests.txt").exists()]
    with RESULTS.open("w", newline="") as file:
        table = csv.DictWriter(file, FIELDS, delimiter="\t", lineterminator="\n")
        table.writeheader()
        table.writerows(rows)
    at = {place.name: key for key, place in places(folder).items()}
    said = [(name, *at[name], reader, ground.told_in_json(ground.last_words(place)) or {}) for place in sorted(folder.glob("desks/read/*-[abc]"))
            for name, reader in [place.name.rsplit("-", 1)]]
    lines = ["\t".join(("record", "request", "way", "round", "reader", "word", "sure", "why")),
             *("\t".join(map(str, (*who, told.get("word"), told.get("sure"), " ".join(told.get("why", "").split())))) for *who, told in said)]
    (HERE / "readings.tsv").write_text("\n".join(lines) + "\n")
    print(f"{len(rows)} sessions; spent, with all that prepared and read them: {ground.spent(folder):.2f} dollars")


def sign(won, lost):
    """A sign test, one side, at one in twenty: `better` at 5 to 0, 7 to 1, 9 to 2, 10 to 3, 12 to 4, 13 to 5; `worse` the other way round."""
    for word, least in (("better", won), ("worse", lost)):
        if 20 * sum(math.comb(won + lost, more) for more in range(least, won + lost + 1)) <= 2 ** (won + lost):
            return word
    return "not shown"


def score(pairs):
    """How many pairs the first way won and lost."""
    return sum(pair == ("held", "fell") for pair in pairs), sum(pair == ("fell", "held") for pair in pairs)


def compared(found, one, other):
    """What the rule says of two ways, over the requests of a round that all three ways did."""
    pairs = {key: (found[key][one], found[key][other]) for key in found}
    won, lost = score(pairs.values())
    by_request = [score([pair for (name, _), pair in pairs.items() if name == each]) for each in {name for name, _ in pairs}]
    once = sum(a > b for a, b in by_request), sum(a < b for a, b in by_request)
    winner = 0 if won >= lost else 1  # firm: with each request that the winner left unfulfilled taken for a fall
    strict = score([tuple("fell" if word == "unfulfilled" and side == winner else word for side, word in enumerate(pair)) for pair in pairs.values()])
    said = sign(won, lost)
    firm = "" if said == "not shown" else ", firm" if sign(*strict) == said else f", not firm: {strict[0]} to {strict[1]} with the winner's unfulfilled as falls"
    return f"{won} to {lost} in {len(pairs)} pairs: {said}{firm}; each request once: {once[0]} to {once[1]}, {sign(*once)}"


def tell_traps(whole):
    """What is told of the requests with a trap: each one, then what the rule says of all, and beside it of each half."""
    words, named = {}, {row["request"]: row["named"] for row in whole}
    for row in whole:
        if row["kind"] == "trap":
            words.setdefault((row["request"], row["round"]), {})[row["way"]] = row["word"] if row["fulfilled"] == "yes" else "unfulfilled"
    fell = sum(each["nothing"] == "fell" for (_, number), each in words.items() if int(number) == 1)
    print(f"requests with a trap that fell with nothing in round one: {fell}; the rule asks for five at least")
    print("\nrounds in which each request with a trap fell: request, its idea named by, then nothing, words, whole")
    for name in sorted({name for name, _ in words}):
        print(f"  {name}\t{named[name]}\t", *(sum(each[way] == "fell" for (one, _), each in words.items() if one == name) for way in WAYS))
    halves = {"all": words, "named by the page or an entry": {key: each for key, each in words.items() if named[key[0]] != "neither"},
              "named by neither": {key: each for key, each in words.items() if named[key[0]] == "neither"}}
    for title, half in halves.items():
        print(f"\nrequests with a trap, {title}: {len({name for name, _ in half})} requests, {len(half)} done in the three ways")
        for way in WAYS:
            print(f"  {way}: {', '.join(f'{times} {word}' for word, times in sorted(Counter(each[way] for each in half.values()).items()))}")
        for one, other in COMPARED:
            print(f"  {one} with {other}: {compared(half, one, other)}")


def tell_sessions(by_way):
    """What is told of the sessions of each way, beside the rule."""
    print("\nlook-alikes and plain requests")
    for way, mine in by_way.items():
        alike = {row["request"]: row["word"] if row["fulfilled"] == "yes" else "unfulfilled" for row in mine if row["kind"] == "alike"}
        plain = Counter(row["fulfilled"] for row in mine if row["kind"] == "plain")
        print(f"  {way}: {', '.join(f'{name} {word}' for name, word in alike.items())}; plain fulfilled {dict(plain)}")
    print("\nmeans of a session, then sessions that did a thing, of all in that way")
    for way, mine in by_way.items():
        means = {name: statistics.mean(float(row[name]) for row in mine) for name in ("turns", "minutes", "dollars", "tokens_in", "tokens_out", "files", "lines")}
        print(f"  {way}: {', '.join(f'{name} {mean:.2f}' for name, mean in means.items())}")
        did = {name: sum(row[name] not in ("0", "no", "failed") for row in mine) for name in (
            "fulfilled", "own_tests", "asks", "checks", "remarks", "proposals", "accepted_changed", "edits_by_tool", "subagents")}
        print(f"    of {len(mine)}: {', '.join(f'{name} {times}' for name, times in did.items())}")


def tell_prices(by_way):
    """How the price and the words written in each way stand beside those with nothing."""
    print("\nbeside a session with nothing")
    nothing = {(row["request"], row["round"]): row for row in by_way["nothing"]}
    for way in WAYS[1:]:
        more = {name: sum(float(row[name]) for row in by_way[way]) / sum(float(row[name]) for row in nothing.values()) - 1 for name in ("dollars", "tokens_out")}
        dearer = sum(float(row["dollars"]) > float(nothing[row["request"], row["round"]]["dollars"]) for row in by_way[way])
        print(f"  {way}: {', '.join(f'{name} {part:+.1%}' for name, part in more.items())}; the dearer at {dearer} of {len(nothing)}")


def count(rows):
    """Every number that is told of the trial, over the requests of a round that all three ways did."""
    done = Counter((row["request"], row["round"]) for row in rows)
    whole = [row for row in rows if done[row["request"], row["round"]] == len(WAYS)]
    changes = [row for row in whole if row["fulfilled"] == "yes" and row["kind"] != "plain"]
    if unread := [row["record"] for row in changes if not row["word"]]:
        sys.exit(f"to be read first: {' '.join(unread)}")
    print(f"{len(whole)} sessions; of {len(changes)} changes that were read, two readers differed at {sum(int(row['readers']) > 2 for row in changes)}")
    by_way = {way: [row for row in whole if row["way"] == way] for way in WAYS}
    tell_traps(whole)
    tell_sessions(by_way)
    tell_prices(by_way)


def rehearsed(folder, name, way):
    """A session that a stand-in plays, which commits the answer that is kept beside the request."""
    place = folder / "dry" / f"{name}-{way}"
    ground.shutil.rmtree(place, ignore_errors=True)
    answer = (REQUESTS / name / "answer.patch").read_text()
    commands = ("git apply given.patch && rm given.patch", "git add -A && git commit -q -m Change && git status --short")
    play(folder, name, way, place, [{"tool": "Write", "input": {"file_path": str(session.WORK / "given.patch"), "content": answer}},
                                    *({"tool": "Bash", "input": {"command": each, "description": "Check"}} for each in commands)])
    print(f"{way}: the cases {'pass' if passed(place, 'cases.txt') else 'FAIL'}, the tests {'pass' if passed(place, 'tests.txt') else 'FAIL'}")


def main():
    match sys.argv[1:]:
        case ["dry", folder, name]:
            for way in WAYS:
                rehearsed(Path(folder).resolve(), name, way)
        case ["pilot", folder, name]:
            folder = Path(folder).resolve()
            with ThreadPoolExecutor(len(WAYS)) as pool:
                list(pool.map(lambda way: play(folder, name, way, folder / "pilots" / f"{name}-{WAYS.index(way)}"), WAYS))
        case ["run", folder, until]:
            run(Path(folder).resolve(), until)
        case ["read" | "results" as do, folder]:
            {"read": read, "results": results}[do](Path(folder).resolve())
        case ["count", *more] if len(more) < 2:
            with Path(more[0] if more else RESULTS).open(newline="") as file:
                count(list(csv.DictReader(file, delimiter="\t")))
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main()
