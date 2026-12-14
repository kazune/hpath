.PHONY: check lint fmt-check test

check: lint fmt-check test

lint:
	cargo clippy

fmt-check:
	cargo fmt --check

test:
	cargo test
