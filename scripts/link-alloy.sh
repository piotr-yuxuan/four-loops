#!/usr/bin/env bash
# SPDX-License-Identifier: EUPL-1.2
# Links what an installed four-loops needs to start, and what Alloy needs beside it, so that
# `four-loops check` runs in any folder of the machine without a development shell.
# docs/reference/environment.md says how four-loops finds the links to Alloy.
#
# Usage: scripts/link-alloy.sh <the installed four-loops>
#
# In four-loops/, in the user's data folder, ${XDG_DATA_HOME:-~/.local/share}, it makes:
#   alloy    Alloy 6.2, whose jar is alloy/share/alloy/alloy6.jar
#   jdk      a JDK 21
#   natives  the optimised solver of these sources, once `make natives` has built it
#   needed   the C library that the binary was linked to, with needed-1 and so on for the others
# The first two come from the nixpkgs that flake.nix pins. All but natives are links that hold them
# against Nix's collection of garbage: without its C library the binary does not start. It ends by
# checking the claims of a new project, as `four-loops init` gives it, with the installed binary, in
# an environment that names no Alloy, and fails when that does not pass. Without nix it links
# nothing, says so, and succeeds: the binary works, and the variables can still name an Alloy.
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
if needed="$(ldd "$binary" 2>/dev/null | grep -o '/nix/store/[^/]*' | sort -u)"; then
  xargs nix build --out-link "$data/needed" <<<"$needed"
fi

# SOURCES is there only once the library is complete. A link to the solver of other
# sources goes, since it may need other libraries than those of this JDK.
solvers=""
if natives="$("$root/scripts/build-native-solvers.sh" --where)" && [[ -f $natives/SOURCES ]]; then
  ln -sfn "$natives" "$data/natives"
  solvers=" with optimised natives"
else
  rm -f "$data/natives"
  echo "the optimised solver is not built, so Alloy runs with the jar's own, several times" \
    "slower on large claims: on Linux, make natives builds it, then make install links it"
fi
echo "linked: $data"

check="$(mktemp -d)"
trap 'rm -r "$check"' EXIT
(cd "$check" && "$binary" init rust >/dev/null)
if ! output="$(cd "$check" && env -i HOME="$HOME" XDG_DATA_HOME="$base" "$binary" check --fresh 2>&1)" \
  || ! grep -q "^claims: .* checks passed .*$solvers" <<<"$output"; then
  echo "$0: $binary does not check the claims of a new project$solvers:" >&2
  echo "$output" >&2
  exit 1
fi
echo "checked without a development shell: $(grep '^claims: ' <<<"$output")"
