#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# How long the hook and the check take, and how much memory they need, on the release build, each beside its
# budget: on a scratch copy of this repository's last commit, and on a made project of 40 concepts and 400
# sources. Run it in `nix develop`, on Linux, as `make measure` does; `--quick` measures each a few times only.
# Its folder stays, with the raw figures: `heaptrack_print` reads those of the memory.
set -Eeuo pipefail
trap 'echo "measure.sh stopped at line $LINENO; what it had written is in ${folder:-no folder yet}" >&2' ERR
cd "$(dirname "$0")/.."
hook=300 cached=50 fresh=10
if [[ ${1:-} == --quick ]]; then hook=10 cached=5 fresh=2; fi

load() { cut -d' ' -f1-3 /proc/loadavg; }
before="$(load)" commit="$(git describe --always --dirty --exclude '*')"
cargo build --release --locked --quiet
# hyperfine and heaptrack split a path at its spaces, which this checkout's may hold: the binary goes elsewhere. Not
# to TMPDIR, which `nix develop` sets below /tmp: that is often memory, faster than a disk and lost at the next start.
folder="$(mktemp -d -p /var/tmp four-loops-measure.XXXXXX)"
cp target/release/four-loops "$folder/"
export FOUR_LOOPS_CACHE="$folder/cache"

git clone -q --shared . "$folder/ours"

# The example of `four-loops init`, forty times under other names, each with ten sources.
git init -q "$folder/made" && cd "$folder/made"
"$folder/four-loops" init rust >"$folder/init.txt"
mv src/order "$folder/example"
for n in {01..40}; do
  mkdir "src/order$n"
  sed "s/^# Order$/# Order $n/" "$folder/example/CONCEPT.md" >"src/order$n/CONCEPT.md"
  # The cache knows claims by their text: the same text would be checked once for all.
  { cat "$folder/example/CONCEPT.als"; echo "-- Of concept $n."; } >"src/order$n/CONCEPT.als"
  cp "$folder/example/mod.rs" "src/order$n/mod.rs"
  for part in {1..9}; do
    { echo "use crate::order$n::Order as Whole;"; cat "$folder/example/mod.rs"; } >"src/order$n/part$part.rs"
  done
done
"$folder/four-loops" page >"$folder/page.txt"

# measure <project> <what> <times> <budget in ms> <budget in MB> <input> <arguments of four-loops>...; `-` for no
# budget. A command that fails ends the script: a check here has no error to find.
measures=0
measure() {
  local project="$1" what="$2" times="$3" input="$6" name="$folder/$1-$((++measures))"
  cd "$folder/$project"
  hyperfine -N --style none --warmup 2 --runs "$times" --input "$input" --export-json "$name.json" \
    "$folder/four-loops ${*:7}" >/dev/null
  heaptrack --record-only -o "$name" "$folder/four-loops" "${@:7}" <"$input" >"$name.txt" 2>&1
  heaptrack_print "$name.zst" 2>/dev/null >"$name.heap"
  printf '%s\t%s\t%s\t%s\t%s\n' "$name" "$project" "$what" "$4" "$5" >>"$folder/measures.tsv"
}

# call <tool> <its input, in JSON>: the event that Claude Code gives the hook before an agent uses a tool.
call() {
  printf '{"hook_event_name": "PreToolUse", "session_id": "measure", "cwd": "%s", "tool_name": "%s", "tool_input": %s}' \
    "$PWD" "$1" "$2"
}

# written <file> <line>: the event that Claude Code gives the hook once an agent has written this file as it is now,
# where this line was not in it.
written() {
  python3 -I -c 'import json, os, sys; path, line = sys.argv[1:]
after = open(path, encoding="utf-8").read()
print(json.dumps({"hook_event_name": "PostToolUse", "session_id": "measure", "cwd": os.getcwd(), "tool_name": "Write",
                  "tool_input": {"file_path": path, "content": after},
                  "tool_response": {"filePath": path, "originalFile": after.replace(line + "\n", "")}}))' "$1" "$2"
}

# fill <journal>: adds 5,000 events of the shape of its first, the remark that an edit was given: 2,500 remarks on other
# names, each given and then mended.
fill() {
  python3 -I -c 'import json, sys
with open(sys.argv[1], "r+", encoding="utf-8") as journal:
    first = json.loads(journal.read().split("\n")[1])
    for name in (f"TicketStatus{n}" for n in range(2500)):
        given = first | {"name": name}
        mended = {key: value for key, value in given.items() if key != "said"} | {"what": "remark mended"}
        for event in (given, mended):
            journal.write("\n" + json.dumps(event, ensure_ascii=False, separators=(",", ":")))' "$1"
}

for project in ours made; do
  cd "$folder/$project"
  # The budgets are for this repository.
  if [[ $project == ours ]]; then budgets=(10 20 100 50 5000) concept=page; else budgets=(- - - - -) concept=order07; fi
  call Edit "{\"file_path\": \"$PWD/src/$concept/CONCEPT.md\", \"old_string\": \"a\", \"new_string\": \"b\"}" >"$folder/refused.json"
  # `ticket` is a word to avoid of this repository, and `status` one of the made project.
  printf '%s\n' "// Nothing is named here." "pub struct TicketStatus;" >>"src/$concept/mod.rs"
  written "$PWD/src/$concept/mod.rs" "// Nothing is named here." >"$folder/unnamed.json"
  written "$PWD/src/$concept/mod.rs" "pub struct TicketStatus;" >"$folder/named.json"
  call Bash "{\"command\": \"cargo test --locked 2>&1 | tail -20 && git status --short\"}" >"$folder/shell.json"
  "$folder/four-loops" check >"$folder/$project.check.txt"
  "$folder/four-loops" hook claude <"$folder/refused.json" | grep -q '"deny"'
  [[ -z $("$folder/four-loops" hook claude <"$folder/unnamed.json") ]]
  "$folder/four-loops" hook claude <"$folder/named.json" | grep -q '`TicketStatus` (src/'
  measure $project "hook, an edit refused" $hook "${budgets[@]:0:2}" "$folder/refused.json" hook claude
  measure $project "hook, an edit that names nothing" $hook "${budgets[@]:0:2}" "$folder/unnamed.json" hook claude
  measure $project "hook, an edit that adds a name" $hook "${budgets[@]:0:2}" "$folder/named.json" hook claude
  measure $project "hook, a shell command" $hook "${budgets[@]:0:2}" "$folder/shell.json" hook claude
  measure $project "check, every verdict cached" $cached "${budgets[@]:2:2}" /dev/null check
  measure $project "check --fresh" $fresh "${budgets[4]}" - /dev/null check --fresh
  # The journal only ever grows, and each edit above that added a name left a line in it.
  fill "$folder/$project/.git/four-loops/journal.jsonl"
  "$folder/four-loops" journal >"$folder/$project.journal.txt"
  grep -qE '^since .*: 5[0-9]{3} events$' "$folder/$project.journal.txt"
  measure $project "hook, an edit that adds a name, 5,000 events more in the journal" $hook "${budgets[@]:0:2}" \
    "$folder/named.json" hook claude
  measure $project "check, every verdict cached, 5,000 events more in the journal" $cached "${budgets[@]:2:2}" /dev/null check
done

echo "Machine: $(sed -n 's/^model name.*: //p;T;q' /proc/cpuinfo), $(nproc) threads, $(uname -sr)"
echo "Date: $(LC_ALL=C date '+%-d %B %Y, %H:%M')"
echo "Commit: $commit"
echo "Alloy: $(sed -n 's/^claims: //p' "$folder/ours.check.txt")"
echo "Load over 1, 5 and 15 minutes: $before at the start, $(load) at the end. A median counts only when the load is low."
echo "Raw figures: $folder"
python3 -I - "$folder" <<'EOF'
import json, pathlib, re, sys

folder = pathlib.Path(sys.argv[1])
names = {"ours": "this repository", "made": "40 concepts, 400 sources"}


def beside(value: float, budget: str) -> str:
    """Whether a figure is within its budget."""
    if budget == "-":
        return "none"
    return f"{budget}, {'within' if value <= float(budget) else f'over by {value - float(budget):.1f}'}"


print("\n| Project | What | Median, ms | Its budget, ms | Slowest, ms | Instructions, millions | Runs "
      "| Peak memory, MB | Its budget, MB | Heap alone |\n|" + "---|" * 10)
for line in (folder / "measures.tsv").read_text().splitlines():
    name, project, what, milliseconds, megabytes = line.split("\t")
    summary = json.loads(pathlib.Path(f"{name}.json").read_text())["results"][0]["summary"]
    wall = summary["time_wall_clock"]
    # Some machines let nobody count them.
    counted = f"{summary['instructions']['median'] / 1e6:.1f}" if "instructions" in summary else "not counted"
    median, peak = wall["median"] * 1000, summary["memory_peak_resident"]["max"] / 1e6
    heap = re.search(r"^peak heap memory consumption: (\S+)", pathlib.Path(f"{name}.heap").read_text(), re.M)[1]
    print(f"| {names[project]} | {what} | {median:.1f} | {beside(median, milliseconds)} | {wall['max'] * 1000:.1f} "
          f"| {counted} | {wall['count']} | {peak:.1f} | {beside(peak, megabytes)} | {heap}B |")
print("\nInstructions are the work itself, which a busy machine does more slowly but does not change.")
print("Peak memory is that of the largest process: for `check --fresh`, Java's. The heap is four-loops' own, always.")
EOF
