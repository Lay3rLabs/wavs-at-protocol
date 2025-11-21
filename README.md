# WAVS AT Protocol

This repository contains WAVS components and tooling that interact with the AT Protocol.

## Prerequisites

- Rust 1.86+ with `cargo`, plus the `wasm32-wasip2` target (`rustup target add wasm32-wasip2`)
- [`bun`](https://bun.sh/) for package management and script execution
- [`go-task`](https://taskfile.dev/) for the `Taskfile.yml` commands
- Docker (used by the backend tasks for WAVS, chains, and IPFS)
- [`wkg`](https://github.com/Lay3rLabs/wavs-wasi) if you need to refresh the WAVS WIT worlds

## Getting started

1. Set up the development environment (install dependencies, fetch WIT worlds):
   ```sh
   task setup
   ```
2. Start the backend services (IPFS, Anvil, WAVS operator(s), aggregator):
   ```sh
   task backend:start-all
   ```
   Use `task backend:stop-all` to tear everything down, or call the more granular tasks shown by `task --list`.
3. Bootstrap the entire system:
   ```sh
   task bootstrap:all
   ```