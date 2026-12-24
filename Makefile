# The checks of four-loops.  Run them from the repository's root in `nix develop`,
# which provides every tool but a C compiler, and the Alloy jar.  Four workers by
# default, to keep a laptop cool: `make test CARGO_JOBS=8 TEST_THREADS=8` widens them.

CARGO_JOBS ?= 4
TEST_THREADS ?= 4

.PHONY: check fmt clippy dashes test concepts measure install natives book

check: fmt clippy dashes test concepts

fmt:
	@cargo fmt --check

clippy:
	@cargo clippy --locked -j $(CARGO_JOBS) --all-targets -- -D warnings

# No en dash or em dash in tracked text, as the owner writes; the research record's copies
# and quotes keep others' text verbatim.
dashes:
	@! git grep -n -I -P '\x{2013}|\x{2014}' -- . ':!Cargo.lock' \
		':!docs/research/sources' ':!docs/research/words'

test:
	@cargo test --locked -j $(CARGO_JOBS) -- --test-threads=$(TEST_THREADS)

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

# The four books, the documentation and the three of the research record, which lead to each other: each into
# its own _book/, whose index.html opens without a server. Their shell brings Quarto and the fonts.
# It needs nix.
book:
	@nix develop .#book -c sh -c 'quarto render docs/research/monograph && \
		quarto render docs/research/making-it-yours && \
		quarto render docs/research/where-it-stands && quarto render docs'
