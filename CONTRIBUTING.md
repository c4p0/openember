# Contributing

## Check your change

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release
```

All four must pass. CI runs them on Linux, Windows and macOS.

## Rules

- One crate, one owner. Change a crate's public API only with its owner.
- The public interfaces in `openember-core` are frozen. Only the Core agent
  may change them.
- Keep public APIs small. Add a function only when a caller needs it.
- Do not add network calls, accounts, telemetry or a server process.
- One commit, one change. Write a short commit message that says why.
- Do not add a slider, button or menu item that changes nothing.
- Every change that touches a solver or an exporter needs a test.
