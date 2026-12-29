.PHONY: both test check benchmark

both:
	cargo build --release --locked --features unsafe
	cp target/release/bgrep target/release/bgrep-unsafe
	cargo build --release --locked --no-default-features
	cp target/release/bgrep target/release/bgrep-safe

test:
	cargo test --workspace --locked --no-default-features
	cargo test --workspace --locked --features unsafe

check:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked --no-default-features -- -D warnings
	cargo clippy --workspace --all-targets --locked --features unsafe -- -D warnings

benchmark: both
	bash tools/verify-benchmark
