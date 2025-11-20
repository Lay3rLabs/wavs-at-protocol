# WAVS AT Protocol

This repository contains WAVS components and tooling that interact with the AT Protocol.

## Prerequisites

- Rust 1.86+ with `cargo`, plus the `wasm32-wasip2` target (`rustup target add wasm32-wasip2`)
- [`go-task`](https://taskfile.dev/) for the `Taskfile.yml` commands
- Docker (used by the backend tasks for WAVS, chains, and IPFS)
- [`wkg`](https://github.com/Lay3rLabs/wavs-wasi) if you need to refresh the WAVS WIT worlds

## Getting started

1. Fetch the WIT worlds that match the WAVS runtime version:
   ```sh
   task components:fetch-wit
   ```
2. Build both WAVS components (outputs land in `builds/components/`):
   ```sh
   task components:build-all
   ```
   You can also build an individual crate with `cargo build --release --target wasm32-wasip2 --package wavs-at-protocol-operator` (or `aggregator`).
3. Bring up a full local stack (IPFS, Anvil, WAVS operator(s), RAW aggregator) with:
   ```sh
   task backend:start-all
   ```
   Use `task backend:stop-all` to tear everything down, or call the more granular tasks shown by `task --list`.