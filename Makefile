.PHONY: all build test clean check fmt help

all: build test

help:
	@echo "Vymed-contracts build commands:"
	@echo "  make build  - Build all smart contracts to target/wasm32-unknown-unknown"
	@echo "  make test   - Run all Soroban unit and integration tests"
	@echo "  make check  - Run cargo check on the contract workspace"
	@echo "  make clean  - Clean cargo build artifacts"
	@echo "  make fmt    - Format Rust source files"

build:
	cargo build --manifest-path batch_registry/Cargo.toml --target wasm32-unknown-unknown --release

test:
	cargo test --manifest-path batch_registry/Cargo.toml

check:
	cargo check --manifest-path batch_registry/Cargo.toml

clean:
	cargo clean --manifest-path batch_registry/Cargo.toml

fmt:
	cargo fmt --manifest-path batch_registry/Cargo.toml
