# The checks of four-loops.  Run them from the repository's root in `nix develop`,
# which provides every tool but a C compiler, and the Alloy jar.  Four workers by
# default, to keep a laptop cool: `make test CARGO_JOBS=8 TEST_THREADS=8` widens them.

CARGO_JOBS ?= 4
TEST_THREADS ?= 4

.PHONY: check fmt clippy dashes doctest test concepts install bench natives book

check: fmt clippy dashes doctest test concepts

fmt:
	@cargo fmt --check

clippy:
	@cargo clippy --locked -j $(CARGO_JOBS) --all-targets -- -D warnings

# No en dash or em dash in tracked text, as the owner writes; the research record's copies
# and quotes keep others' text verbatim.
dashes:
	@! git grep -n -I -P '\x{2013}|\x{2014}' -- . ':!Cargo.lock' \
		':!docs/research/sources' ':!docs/research/words'

# The benchmark's own judgement of its measurements, which needs no measurement.
doctest:
	@python3 -m doctest scripts/bench.py

test:
	@cargo test --locked -j $(CARGO_JOBS) -- --test-threads=$(TEST_THREADS)

# four-loops' own store, checked and swept by the binary under development.
concepts:
	@cargo run --locked -q -- check
	@cargo run --locked -q -- sweep

# The binary where the `four-loops` first on PATH stands, which the edit hook runs, taken
# to be `<root>/bin/four-loops` as cargo installs it; else in cargo's own root.
install:
	@bin=$$(command -v four-loops); \
	cargo install --locked --force --path . $${bin:+--root "$$(dirname "$$(dirname "$$bin")")"}

# Optimised builds of Alloy's native solvers, into the folder of their sources in the
# user's cache that every checkout of the same sources shares, which `nix develop` then
# exports as FOUR_LOOPS_ALLOY_NATIVE; MiniSat's is checked before it is installed. They
# need nix and the network.
natives:
	@scripts/build-native-solvers.sh "$$(scripts/build-native-solvers.sh --where)"

# The measurements of docs/explanation/alloy-measurements.md, on the release build; they
# need a clone of static-sql-lineage (FOUR_LOOPS_SSL, by default the owner's).
bench:
	@cargo build --release --locked -j $(CARGO_JOBS)
	@python3 scripts/bench.py --check

# The two books, the documentation and the monograph, which lead to each other: each into its
# own _book/, whose index.html opens without a server. Their shell brings Quarto and the fonts.
# It needs nix.
book:
	@nix develop .#book -c sh -c 'quarto render docs/research/monograph && quarto render docs'
