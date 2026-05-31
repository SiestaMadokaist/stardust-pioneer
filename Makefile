# GNU Make required: choco install make  OR  scoop install make
.PHONY: dev run build release clean check

# Fast incremental dev build (dynamic linking)
dev:
	cargo run --features dev

# Release-mode run
run:
	cargo run --release

build:
	cargo build

release:
	cargo build --release

clean:
	cargo clean

check:
	cargo check --features dev
