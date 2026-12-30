# CPU level for release builds, matching BLOOD_CPU in the reference build.
# Use CPU=x86-64 for binaries that run on any 64-bit x86 machine.
CPU ?= x86-64-v3
.PHONY: both test check benchmark
both: export RUSTFLAGS = -C target-cpu=$(CPU)
both:
	cargo build --release --locked --features unsafe
	cp target/release/bgrep target/release/bgrep-unsafe
	cargo build --release --locked --no-default-features
	cp target/release/bgrep target/release/bgrep-safe

test:
	bash tools/test-workspace --no-default-features
	bash tools/test-workspace --features unsafe
	RUSTFLAGS="-C target-cpu=$(CPU)" bash tools/test-workspace --features unsafe

check:
	python3 tools/check-translation.py
	find regex/src walk/src bgrep/src -name '*.rs' -print0 | xargs -0 rustfmt --edition 2024 --check
	cargo check --workspace --all-targets --locked --no-default-features
	cargo check --workspace --all-targets --locked --features unsafe

benchmark: both
	bash tools/verify-benchmark
