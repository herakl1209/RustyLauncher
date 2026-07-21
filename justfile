set windows-shell := ["powershell", "-NoProfile", "-Command"]

fmt:
    cargo fmt

check:
    cargo check

update:
    cargo update

run:
    cargo run

run-release:
    cargo run --release

build:
    cargo build --release
