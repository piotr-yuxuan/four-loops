#!/usr/bin/env bash
# Links what Alloy needs beside an installed four-loops, so that `four-loops check` runs in any
# folder of the machine without a development shell. docs/reference/environment.md says how
# four-loops finds the links.
#
# Usage: scripts/link-alloy.sh <the installed four-loops>
#
# In four-loops/, in the user's data folder, ${XDG_DATA_HOME:-~/.local/share}, it makes:
#   alloy    Alloy 6.2, whose jar is alloy/share/alloy/alloy6.jar
#   jdk      a JDK 21
#   natives  the optimised solvers of these sources, once `make natives` has built them
#   check/   a small project, which stays there
# The first two come from the nixpkgs that flake.nix pins, by links that hold them against Nix's
# collection of garbage. It ends by checking the claim of check/ with the installed binary, in an
# environment that names no Alloy, and fails when that does not pass. Without nix it links nothing,
# says so, and succeeds: the binary works, and the variables can still name an Alloy.
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: $0 <the installed four-loops>" >&2
  exit 2
fi
binary="$(realpath "$1")"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# As four-loops reads it, the variable counts only when it is an absolute path.
base="${XDG_DATA_HOME:-}"
[[ $base == /* ]] || base="$HOME/.local/share"
data="$base/four-loops"

if ! command -v nix >/dev/null; then
  echo "nix is missing, so Alloy is not linked: to check claims, name an Alloy 6.2 jar in" \
    "FOUR_LOOPS_ALLOY_JAR and a JDK in JAVA_HOME (docs/reference/environment.md)"
  exit 0
fi

mkdir -p "$data"
nixpkgs="$(nix eval --raw --file "$root/flake.nix" inputs.nixpkgs.url)"
nix build --out-link "$data/alloy" "$nixpkgs#alloy6^out"
nix build --out-link "$data/jdk" "$nixpkgs#jdk21_headless^out"

# SOURCES is there only when the set of libraries is complete. A link to the solvers of other
# sources goes, since they may need other libraries than those of this JDK.
solvers=""
if natives="$("$root/scripts/build-native-solvers.sh" --where)" && [[ -f $natives/SOURCES ]]; then
  ln -sfn "$natives" "$data/natives"
  solvers=" with optimised natives"
else
  rm -f "$data/natives"
  echo "the optimised solvers are not built, so Alloy runs with the jar's own, several times" \
    "slower: on Linux, make natives builds them, then make install links them"
fi
echo "linked: $data"

mkdir -p "$data/check/src/shelf"
cat >"$data/check/four-loops.toml" <<'EOF'
# The project that `make install` of four-loops checks to see that Alloy runs.
concepts = "src"
syncs = "src/syncs"
shared = "src/shared"
EOF
cat >"$data/check/src/shelf/CONCEPT.md" <<'EOF'
# Shelf

## Purpose

Give each book one place, so that whoever looks for it knows where to go.

## Operational principle

After a book is placed on a shelf, whoever looks for it finds it there, and on no other shelf.

## State

- For each shelf: the books that stand on it.

## Actions

- place (book, shelf): the book stands on this shelf, and on no other.

## What it is not

A record of who borrowed a book.

## Done here and nowhere else

Deciding where a book stands.
EOF
cat >"$data/check/src/shelf/CONCEPT.als" <<'EOF'
sig Shelf { holds: set Book }
sig Book {}
fact OnePlace { all b: Book | lone holds.b }

-- "whoever looks for it finds it there, and on no other shelf"
assert Placed { all disj s, t: Shelf | no s.holds & t.holds }
check Placed for 4
EOF

# The page of the small project, whose lack would fail its check whatever Alloy says.
(cd "$data/check" && "$binary" page >/dev/null)
if ! output="$(cd "$data/check" && env -i HOME="$HOME" XDG_DATA_HOME="$base" "$binary" check --fresh 2>&1)" \
  || ! grep -q "^claims: .* checks passed .*$solvers" <<<"$output"; then
  echo "$0: $binary does not check the claim of $data/check$solvers:" >&2
  echo "$output" >&2
  exit 1
fi
echo "checked without a development shell: $(grep '^claims: ' <<<"$output")"
