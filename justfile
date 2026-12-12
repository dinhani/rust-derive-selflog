set windows-shell := ["pwsh.exe", "-NoLogo", "-NoProfile", "-Command"]

mingw := env("SCOOP") / "apps" / "msys2" / "current" / "mingw64"
export PATH := mingw / "bin" + ";" + env("PATH")

[doc("List recipes")]
[group("project")]
default:
    @just --list --unsorted

[doc("Check format, lints")]
[group("project")]
lint:
    cargo +nightly fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo clippy --all-targets --features tracing -- -D warnings

[doc("Build library")]
[group("run")]
build:
    cargo +stable-x86_64-pc-windows-gnu build

[doc("Run tests")]
[group("test")]
test:
    cargo +stable-x86_64-pc-windows-gnu test
    cargo +stable-x86_64-pc-windows-gnu test --features tracing
