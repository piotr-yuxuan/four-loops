# SPDX-License-Identifier: EUPL-1.2
# The checks of four-loops.  Run them from the repository's root in `nix develop`,
# which provides every tool but a C compiler, and the Alloy jar.  Four workers by
# default, to keep a laptop cool: `make test CARGO_JOBS=8 TEST_THREADS=8` widens them.

CARGO_JOBS ?= 4
TEST_THREADS ?= 4

.PHONY: check fmt clippy dashes license workflows test concepts measure install natives book

check: fmt clippy dashes license workflows test concepts

fmt:
	@cargo fmt --check

clippy:
	@cargo clippy --locked -j $(CARGO_JOBS) --all-targets -- -D warnings

# No en dash or em dash in tracked text, as the owner writes, but in files that .gitattributes calls `verbatim`, which
# keep others' text, such as the license. Git gives 1 where it finds none, and more where it fails.
dashes:
	@git grep -n -I -P '\x{2013}|\x{2014}' -- . ':!Cargo.lock' ':(exclude,attr:verbatim)'; test $$? -eq 1

# Each source opens with its license, below the `#!` of a script.  What `four-loops init` gives to other projects bears
# none, and lies in template/ and .claude/.  build-native-solvers.sh bears none either: its digest names the solver that
# each machine has built.
license:
	@sources=$$(git ls-files Makefile ':(glob)*.nix' ':(glob)*.rs' ':(glob)*.toml' '.config/*.toml' '.github/*.yml' \
		'scripts/*.sh' 'src/*.rs' 'src/*.java' 'tests/*.rs' ':!scripts/build-native-solvers.sh'); \
	[ -n "$$sources" ] || { echo "no source to read"; exit 1; }; \
	bare=0; for source in $$sources; do \
		head -n 2 "$$source" | grep -q 'SPDX-License-Identifier: EUPL-1.2$$' || { echo "$$source: no SPDX line"; bare=1; }; \
	done; exit $$bare

# What runs on GitHub, which alone can run it: here it is only read.
workflows:
	@actionlint

test:
	@cargo test --locked --no-fail-fast -j $(CARGO_JOBS) -- --test-threads=$(TEST_THREADS)

# four-loops' own concepts, in src/, checked by the binary under development.
concepts:
	@cargo run --locked -q -j $(CARGO_JOBS) -- check

# The time and the memory of the hook and of the check, on the release build, beside their budgets. It takes
# minutes, on Linux, and says little of a machine that is busy.
measure:
	@scripts/measure.sh

# The binary where the `four-loops` first on PATH stands, which the edit hook runs, taken
# to be `<root>/bin/four-loops` as cargo installs it; else in cargo's own root.  Then Alloy,
# a JDK and the optimised solver, linked in the user's data folder, so that the binary
# checks claims in any folder of the machine, outside `nix develop`; nix alone links them.
install:
	@bin=$$(command -v four-loops); \
	cargo install --locked --force --path . $${bin:+--root "$$(dirname "$$(dirname "$$bin")")"} && \
	bash scripts/link-alloy.sh "$${bin:-$${CARGO_INSTALL_ROOT:-$${CARGO_HOME:-$$HOME/.cargo}}/bin/four-loops}"

# An optimised build of MiniSat, Alloy's native solver, into the folder of its sources in the
# user's cache that every checkout of the same sources shares, which `nix develop` then
# exports as FOUR_LOOPS_ALLOY_NATIVE. It needs nix and the network.
natives:
	@scripts/build-native-solvers.sh "$$(scripts/build-native-solvers.sh --where)"

# The documentation as a book, target/book/_book/index.html, which opens without a server. Its shell brings Quarto,
# lychee and the fonts. It needs nix.
book:
	@nix develop .#book -c docs/book/build.sh
