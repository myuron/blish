default:
  just --list

fmt:
  cargo fmt

lint:
  cargo clippy -- -D warnings

check:
  cargo check

test:
  cargo test

run:
  cargo run
