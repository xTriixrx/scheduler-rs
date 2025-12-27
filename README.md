# Scheduler-rs Workspace

> WARNING: This module is in early development.

The `scheduler-rs` workspace hosts the experimental scheduler encoder/decoder/server stack built
in Rust. These crates speak the same DLXB (cover) and DLXS (solution) packets used by the C++
solver, so they can submit problems over the TCP server and consume solutions from any streaming
interface.

## Build Requirements

- Rust toolchain 1.75+ (install via `rustup`) with `cargo` for the scheduler workspace.
- Optional: add targets like `wasm32-unknown-unknown` as needed.
- Optional coverage: `rustup component add llvm-tools-preview` and
  `cargo install cargo-llvm-cov`.

## Workspace Layout

The workspace groups every crate under a single manifest so shared dependencies and linting rules
are centralized:

    scheduler-rs/
    ├── Cargo.toml          # workspace definition
    ├── scheduler-core/     # DLXB/DLXS packet models + shared domain objects
    ├── scheduler-encoder/  # CLI + library that emit scheduler problems as DLXB
    ├── scheduler-decoder/  # CLI + library that reads DLXS solution streams
    ├── scheduler-rest/     # Axum REST service fronting the encoder/decoder
    └── sched-satellite-ext/ # ABI-stable satellite extension (dylib)

All crates depend on `scheduler-core` for protocol types, scheduler models, and shared helpers.
The encoder and decoder expose both library APIs and CLI entry points.

## Crate Responsibilities

- `scheduler-core`: owns the canonical DLXB/DLXS packet definitions plus scheduler domain objects.
- `scheduler-encoder`: translates scheduler inputs into DLXB packets and streams them.
- `scheduler-decoder`: reads DLXS solution frames and reconstructs schedules.
- `scheduler-rest`: Axum REST facade that will accept scheduling jobs and proxy to the shared
  encoder/decoder libraries.
- `sched-satellite-ext`: ABI-stable satellite extension dylib that validates and decodes satellite
  resources (for example, `antenna` and `fep`).

## Build and Run

Build (all workspace crates, including `sched-satellite-ext`) from the workspace root:

    cargo build --workspace

Run `scheduler-rest` with the default config path:

    cargo run

Run `scheduler-rest` with an explicit config path:

    cargo run -- --config scheduler-rest/config/config.yaml
    cargo run -- --config=scheduler-rest/config/config.yaml
    cargo run -- -c scheduler-rest/config/config.yaml

To build the satellite extension dylib directly:

    cargo build -p sched-satellite-ext

The REST service can load extensions from `scheduler-rs/scheduler-rest/config/config.yaml` under
the optional `extensions` key. Config-relative paths are resolved against the config file directory.

## Code Coverage

Generate Rust coverage locally with `cargo-llvm-cov`:

    cargo llvm-cov --workspace --all-targets

To emit an LCOV report:

    cargo llvm-cov --workspace --all-targets --lcov --output-path target/coverage.lcov

Generate an HTML report from the LCOV file (requires `genhtml` from `lcov`):

    genhtml target/coverage.lcov --output-directory target/coverage-html

Open the HTML report:

    open target/coverage-html/index.html

## Documentation

Generate Rust docs for the workspace (without dependencies):

    cargo doc --workspace --no-deps

Open the docs in a browser:

    cargo doc --workspace --no-deps --open
