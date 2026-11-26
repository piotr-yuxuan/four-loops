#!/usr/bin/env bash
# Builds optimised copies of the three JNI solvers that Alloy 6.2.0's jar bundles:
# MiniSat, Glucose and the MiniSat prover. The jar's copies are compiled by CMake with
# no build type, so at -O0 with assertions (upstream issue 352 of
# AlloyTools/org.alloytools.alloy), which makes them several times slower; these are
# compiled from the same sources at -O3 -DNDEBUG. Alloy loads one from the file that
# -Dalloy.native.lib.<name>=<file> names, <name> being minisat, glucose or
# minisatprover, but only if that file exists: otherwise it takes the jar's copy, with
# no more than a warning among its log lines.
#
# Usage: scripts/build-native-solvers.sh <output folder>
#
# Writes libminisat.so, libglucose.so, libminisatprover.so and SOURCES, which names the
# commits and the flags built, into the output folder; does nothing when the three
# libraries exist and SOURCES is what it would write. Needs nix and network access.
# The tools come from the nixpkgs that flake.nix pins, so that the libraries link the
# glibc and libstdc++ of the development shell's JDK.
#
# Adapted from the native part of build-alloy6-fast.sh, written for the study of
# Alloy 6.2's performance (research notes, alloy-6-performance). That script also
# patches a class of the jar, whose flag four-loops switches at run time instead.
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: $0 <output folder>" >&2
  exit 2
fi
if [[ "$(uname -s)" != Linux ]]; then
  echo "$0: builds Linux libraries only, not for $(uname -s)" >&2
  exit 1
fi

out="$(realpath -m "$1")"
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
flags=(-DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_FLAGS=-std=gnu++14)
nixpkgs="$(nix eval --raw --file "$root/flake.nix" inputs.nixpkgs.url)"

sources="alloy $github/org.alloytools.alloy $alloy"
for solver in "${solvers[@]}"; do
  sources+=$'\n'"$solver $github/$solver ${commit[$solver]}"
done
sources+=$'\n'"nixpkgs $nixpkgs"$'\n'"flags ${flags[*]}"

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

for solver in "${solvers[@]}"; do
  echo "building $solver"
  # MiniSat's CMakeLists.txt asks for CMake 3.0, which CMake 4 refuses without the
  # policy minimum.
  quietly cmake -S "$native/native-code/$solver" -B "$work/build/$solver" "${flags[@]}" \
    -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -DJNI_INCLUDE="$native/native-code/jni/linux/amd64" \
    -DZLIB_LIBRARY="$zlib/lib/libz.so" -DZLIB_INCLUDE_DIR="$zlib_dev/include"
  # MiniSat's headers include zlib.h, whose folder its CMakeLists.txt never adds.
  quietly env CPATH="$zlib_dev/include" cmake --build "$work/build/$solver" --parallel 4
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
