.PHONY: dev test test-db lint fmt check deny

dev:
	cargo run -p mimo-studio-native

test:
	cargo nextest run --workspace || cargo test --workspace

# Requires pg-embed binary download/extract (network)
test-db:
	MIMO_STUDIO_RUN_DB_INTEGRATION=1 cargo nextest run -p mimo-studio --test integration \
		|| MIMO_STUDIO_RUN_DB_INTEGRATION=1 cargo test -p mimo-studio --test integration -- --nocapture

lint:
	cargo clippy --workspace --all-targets -- -D warnings

fmt:
	cargo fmt --all -- --check

deny:
	cargo deny check

check: fmt lint test
