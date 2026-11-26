# The checks of four-loops.  Run them from the repository's root in `nix develop`,
# which provides every tool but a C compiler, and the Alloy jar.  Four workers by
# default, to keep a laptop cool: `make test CARGO_JOBS=8 TEST_THREADS=8` widens them.

CARGO_JOBS ?= 4
TEST_THREADS ?= 4

.PHONY: check fmt clippy dashes test

check: fmt clippy dashes test

fmt:
	@cargo fmt --check

clippy:
	@cargo clippy --locked -j $(CARGO_JOBS) --all-targets -- -D warnings

# No en dash or em dash in tracked text, as the owner writes.
dashes:
	@! git grep -n -I -P '\x{2013}|\x{2014}' -- . ':!Cargo.lock'

test:
	@cargo test --locked -j $(CARGO_JOBS) -- --test-threads=$(TEST_THREADS)
