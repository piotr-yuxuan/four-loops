#!/usr/bin/env bash
# Builds optimised copies of the three JNI solvers that Alloy 6.2.0's jar bundles:
# MiniSat, Glucose and the MiniSat prover. The jar's copies are compiled by CMake with
# no build type, so at -O0 with assertions (upstream issue 352 of
# AlloyTools/org.alloytools.alloy), which makes them several times slower; these are
# compiled at -O3 -DNDEBUG. Alloy loads one from the file that
# -Dalloy.native.lib.<name>=<file> names, <name> being minisat, glucose or
# minisatprover, but only if that file exists: otherwise it takes the jar's copy, with
# no more than a warning among its log lines.
#
# Glucose and the prover are built from upstream's sources. MiniSat's library is built
# from four-loops' own wrapper, scripts/minisat/MiniSat.cc, in place of upstream's: it
# runs MiniSat 2.2's preprocessing, variable elimination, on a first solve that a plain
# search does not decide within a budget. scripts/minisat/check.java checks that library,
# and a variant whose budget of 0 makes it always preprocess, before anything is installed.
#
# Usage: scripts/build-native-solvers.sh <output folder>
#        scripts/build-native-solvers.sh --where
#
# Writes libminisat.so, libglucose.so, libminisatprover.so and SOURCES, which names every
# input of the build (the commits; the SHA-256 of the wrapper, of its check and of this
# script; the pinned nixpkgs; the flags), into the output folder; does nothing when the
# three libraries exist and SOURCES is what it would write. One build at a time holds
# <output folder>.lock, a file that stays: a second build says it waits, then finds the
# folder up to date. Needs nix and network access.
#
# --where prints, without building, the folder of these sources in the user's cache:
# four-loops/natives/ under ${XDG_CACHE_HOME:-~/.cache}, then the first 16 hexadecimal
# digits of the SHA-256 of SOURCES. `make natives` builds into it, and `nix develop`
# exports it as FOUR_LOOPS_ALLOY_NATIVE: every checkout of the same sources shares one
# build, and a checkout of other sources never runs it.
# The tools come from the nixpkgs that flake.nix pins, so that the libraries link the
# glibc and libstdc++ of the development shell's JDK.
#
# Adapted from the native part of build-alloy6-fast.sh, written for the study of
# Alloy 6.2's performance (research notes, alloy-6-performance). That script also
# patches a class of the jar, whose flag four-loops switches at run time instead.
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

# The released jar was built from this commit, not from the tag v6.2.0. Its native
# libraries come from the heads of the solvers' branches `alloy`, which the
# native-code Makefile clones, and which have not moved since June 2023.
github=https://github.com/AlloyTools
alloy=794226dd07b536fe35c5ca44b529417183cd629b
solvers=(minisat glucose minisatprover)
declare -A commit=(
  [minisat]=f19b846757ba5d7a13e72899952d5655c63006e6
  [glucose]=85b73c456c53f1daf3cb2571ed4cd18cda7f5756
  [minisatprover]=54bf0f5d07024a7b91052c8371de75accc70c4a9
)
# The MiniSat prover's sources use dynamic exception specifications, which C++17
# removed. Glucose's CMakeLists.txt replaces CMAKE_CXX_FLAGS with -std=c++11, as
# upstream builds it; the build type's -O3 -DNDEBUG applies to all three.
cxx=-std=gnu++14
flags=(-DCMAKE_BUILD_TYPE=Release "-DCMAKE_CXX_FLAGS=$cxx")
nixpkgs="$(nix eval --raw --file "$root/flake.nix" inputs.nixpkgs.url)"
wrapper="$root/scripts/minisat/MiniSat.cc"

sources="alloy $github/org.alloytools.alloy $alloy"
for solver in "${solvers[@]}"; do
  sources+=$'\n'"$solver $github/$solver ${commit[$solver]}"
done
sources+=$'\n'"wrapper scripts/minisat/MiniSat.cc $(sha256sum "$wrapper" | cut -c1-64)"
sources+=$'\n'"check scripts/minisat/check.java $(sha256sum "$root/scripts/minisat/check.java" | cut -c1-64)"
sources+=$'\n'"script scripts/build-native-solvers.sh $(sha256sum "$root/scripts/build-native-solvers.sh" | cut -c1-64)"
sources+=$'\n'"nixpkgs $nixpkgs"$'\n'"flags ${flags[*]}"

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

if [[ -f $out/libminisat.so && -f $out/libglucose.so && -f $out/libminisatprover.so \
  && -f $out/SOURCES && "$(<"$out/SOURCES")" == "$sources" ]]; then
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
quietly git clone --depth 1 --revision "$alloy" --filter=blob:none --no-checkout \
  "$github/org.alloytools.alloy" "$work/alloy"
quietly git -C "$work/alloy" checkout "$alloy" -- \
  org.alloytools.pardinus.native/native-code/{minisat,glucose,minisatprover,jni/linux/amd64} \
  org.alloytools.pardinus.native/src/main/java/org/alloytools/solvers/natv/{minisat,glucose,minisatprover}
native="$work/alloy/org.alloytools.pardinus.native"
for solver in "${solvers[@]}"; do
  quietly git clone --depth 1 --revision "${commit[$solver]}" "$github/$solver" \
    "$native/native-code/$solver/repo"
done
cp "$wrapper" "$native/native-code/minisat/MiniSat.cc"

# The JNI headers, generated from the Java wrappers against the released classes,
# under the names that the wrappers include, such as AlloyMiniSat.h.
wrappers="$native/src/main/java/org/alloytools/solvers/natv"
quietly javac -classpath "$jar" -h "$work/headers" -d "$work/classes" \
  "$wrappers/minisat/MiniSat.java" "$wrappers/glucose/Glucose.java" \
  "$wrappers/minisatprover/MiniSatProver.java"
mkdir "$native/native-code/headers"
for class in minisat_MiniSat glucose_Glucose minisatprover_MiniSatProver; do
  cp "$work/headers/org_alloytools_solvers_natv_$class.h" \
    "$native/native-code/headers/Alloy${class#*_}.h"
done

# Configures and builds one library: the name of its build folder, the folder of its
# sources under native-code, then any further CMake arguments.
compile() {
  local name="$1" solver="$2"
  shift 2
  echo "building $name"
  # MiniSat's CMakeLists.txt asks for CMake 3.0, which CMake 4 refuses without the
  # policy minimum.
  quietly cmake -S "$native/native-code/$solver" -B "$work/build/$name" "${flags[@]}" "$@" \
    -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -DJNI_INCLUDE="$native/native-code/jni/linux/amd64" \
    -DZLIB_LIBRARY="$zlib/lib/libz.so" -DZLIB_INCLUDE_DIR="$zlib_dev/include"
  # MiniSat's headers include zlib.h, whose folder its CMakeLists.txt never adds.
  quietly env CPATH="$zlib_dev/include" cmake --build "$work/build/$name" --parallel 4
}
for solver in "${solvers[@]}"; do
  compile "$solver" "$solver"
done
# The check's variant, never installed: the same wrapper with a budget of 0, with which
# every satisfiable first solve preprocesses, so that the check goes through elimination
# and the rebuild, which the small formulas of the check never reach otherwise.
compile minisat-budget-0 minisat "-DCMAKE_CXX_FLAGS=$cxx -DFOUR_LOOPS_MINISAT_BUDGET=0"

echo "checking minisat"
mkdir "$work/home"
for build in minisat-budget-0 minisat; do
  quietly java -Duser.home="$work/home" -Djava.io.tmpdir="$work/home" \
    -Dorg.slf4j.simpleLogger.defaultLogLevel=error \
    -Dalloy.native.lib.minisat="$work/build/$build/libminisat.so" \
    -cp "$jar" "$root/scripts/minisat/check.java"
done

mkdir -p "$out"
# SOURCES goes last, so that it only ever names a complete set of libraries.
rm -f "$out/SOURCES"
for solver in "${solvers[@]}"; do
  # A new file, not an overwrite, which would corrupt a JVM that has loaded the old one.
  rm -f "$out/lib$solver.so"
  cp "$work/build/$solver/lib$solver.so" "$out/"
done
printf '%s\n' "$sources" >"$out/SOURCES"
echo "built: $out"
