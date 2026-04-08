alias b := build
alias cross := cross-build

prettier:
    cargo fmt
    cargo clippy

check:
    cargo check

update:
    cargo update

run:
    cargo run

cross-build:
    cargo build --release
    cargo-xwin build --release --target x86_64-pc-windows-msvc

build:
    cargo build --release
