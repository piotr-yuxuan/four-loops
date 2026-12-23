#!/usr/bin/env bash
# Builds an optimised copy of MiniSat, the JNI solver by which four-loops asks Alloy 6.2.0. The jar's
# copy is compiled by CMake with no build type, so at -O0 with assertions (upstream issue 352 of
# AlloyTools/org.alloytools.alloy), which makes it several times slower on large claims; this one is
# compiled at -O3 -DNDEBUG, from upstream's sources. Alloy loads it from the file that
# -Dalloy.native.lib.minisat=<file> names, but only if that file exists: otherwise it takes the jar's
# copy, with no more than a warning among its log lines.
#
# Usage: scripts/build-native-solvers.sh <output folder>
#        scripts/build-native-solvers.sh --where
#
# Writes libminisat.so and SOURCES, which names every input of the build (the commits; the SHA-256 of
# this script; the pinned nixpkgs; the flags), into the output folder; does nothing when the library
# exists and SOURCES is what it would write. One build at a time holds <output folder>.lock, a file that
# stays: a second build says it waits, then finds the folder up to date. Needs nix and network access.
#
# --where prints, without building, the folder of these sources in the user's cache:
# four-loops/natives/ under ${XDG_CACHE_HOME:-~/.cache}, then the first 16 hexadecimal
# digits of the SHA-256 of SOURCES. `make natives` builds into it, and `nix develop`
# exports it as FOUR_LOOPS_ALLOY_NATIVE: every checkout of the same sources shares one
# build, and a checkout of other sources never runs it.
# The tools come from the nixpkgs that flake.nix pins, so that the library links the
# glibc and libstdc++ of the development shell's JDK.
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: $0 <output folder> | --where" >&2
  exit 2
fi
if [[ "$(uname -s)" != Linux ]]; then
  echo "$0: builds Linux libraries only, not for $(uname -s)" >&2
  exit 1
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# The released jar was built from this commit, not from the tag v6.2.0. Its MiniSat comes from the
# head of the solver's branch `alloy`, which the native-code Makefile clones, and which has not moved
# since June 2023.
github=https://github.com/AlloyTools
alloy=794226dd07b536fe35c5ca44b529417183cd629b
minisat=f19b846757ba5d7a13e72899952d5655c63006e6
flags=(-DCMAKE_BUILD_TYPE=Release)
nixpkgs="$(nix eval --raw --file "$root/flake.nix" inputs.nixpkgs.url)"

sources="alloy $github/org.alloytools.alloy $alloy
minisat $github/minisat $minisat
script scripts/build-native-solvers.sh $(sha256sum "$root/scripts/build-native-solvers.sh" | cut -c1-64)
nixpkgs $nixpkgs
flags ${flags[*]}"

if [[ $1 == --where ]]; then
  key="$(printf '%s\n' "$sources" | sha256sum | cut -c1-16)"
  echo "${XDG_CACHE_HOME:-$HOME/.cache}/four-loops/natives/$key"
  exit 0
fi
out="$(realpath -m "$1")"
mkdir -p "$(dirname "$out")"
exec 9>"$out.lock"
if ! flock -n 9; then
  echo "waiting for another build of these sources"
  flock 9
fi

if [[ -f $out/libminisat.so && -f $out/SOURCES && "$(<"$out/SOURCES")" == "$sources" ]]; then
  echo "up to date: $out"
  exit 0
fi

# The store path of a package of the pinned nixpkgs.
package() { nix build --no-link --print-out-paths "$nixpkgs#$1"; }
for tool in cmake gcc gnumake git jdk21_headless; do
  PATH="$(package "$tool^out")/bin:$PATH"
done
zlib="$(package zlib^out)"
zlib_dev="$(package zlib^dev)"
jar="$(package alloy6^out)/share/alloy/alloy6.jar"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Runs a command with its output kept in a log, which is shown only if it fails.
quietly() {
  if ! "$@" >"$work/log" 2>&1; then
    cat "$work/log" >&2
    echo "$0: failed: $*" >&2
    exit 1
  fi
}

echo "fetching the sources"
native=org.alloytools.pardinus.native
quietly git clone --depth 1 --revision "$alloy" --filter=blob:none --no-checkout \
  "$github/org.alloytools.alloy" "$work/alloy"
quietly git -C "$work/alloy" checkout "$alloy" -- \
  $native/native-code/{minisat,jni/linux/amd64} $native/src/main/java/org/alloytools/solvers/natv/minisat
native="$work/alloy/$native"
quietly git clone --depth 1 --revision "$minisat" "$github/minisat" "$native/native-code/minisat/repo"

# The JNI header, generated from the Java wrapper against the released classes, under the name that the
# wrapper in C++ includes.
quietly javac -classpath "$jar" -h "$work/headers" -d "$work/classes" \
  "$native/src/main/java/org/alloytools/solvers/natv/minisat/MiniSat.java"
mkdir "$native/native-code/headers"
cp "$work/headers/org_alloytools_solvers_natv_minisat_MiniSat.h" "$native/native-code/headers/AlloyMiniSat.h"

echo "building minisat"
# MiniSat's CMakeLists.txt asks for CMake 3.0, which CMake 4 refuses without the policy minimum.
quietly cmake -S "$native/native-code/minisat" -B "$work/build" "${flags[@]}" \
  -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -DJNI_INCLUDE="$native/native-code/jni/linux/amd64" \
  -DZLIB_LIBRARY="$zlib/lib/libz.so" -DZLIB_INCLUDE_DIR="$zlib_dev/include"
# MiniSat's headers include zlib.h, whose folder its CMakeLists.txt never adds.
quietly env CPATH="$zlib_dev/include" cmake --build "$work/build" --parallel 4

mkdir -p "$out"
# SOURCES goes last, so that it only ever names a complete library, itself a new file: an overwrite
# would corrupt a JVM that has loaded the old one.
rm -f "$out/SOURCES" "$out/libminisat.so"
cp "$work/build/libminisat.so" "$out/"
printf '%s\n' "$sources" >"$out/SOURCES"
echo "built: $out"
