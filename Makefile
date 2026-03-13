.PHONY: build install uninstall test clippy check clean

build:
	cargo build --release

install: build
	cargo install --path .

uninstall:
	cargo uninstall ccr

test:
	cargo test

clippy:
	cargo clippy -- -D warnings

check: test clippy

clean:
	cargo clean
