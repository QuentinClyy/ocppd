# Contributing

## Layout

| Directory | What it holds |
|---|---|
| `ocppd-core` | the station state machine, with no I/O |
| `ocppd` | the binary: the daemon, its clients and the CSMS WebSocket |
| `ocppd-tui` | the terminal UI, a Go module on [Bubble Tea](https://github.com/charmbracelet/bubbletea) |

## Checks

Run these before opening a pull request. CI runs all but clippy.

```
cargo fmt --check
cargo clippy --all-targets
cargo test
cd ocppd-tui && gofmt -l . && go vet ./... && go test ./...
```

Rust unit tests sit next to the code they test, as `<file>.test.rs`, and Go
tests as `<file>_test.go`. Test fixtures (a fake CSMS, a test certificate
authority) live in `ocppd-core/src/fixtures`. The only integration tests, in
`ocppd/tests`, run the binary.

## Commits

Commit subjects follow [Conventional Commits](https://www.conventionalcommits.org),
always with a scope: `feat(core): boot heartbeat for 1.6`. Protocol work names
its version after the scope: `feat(protocol): [v2.0.1] display messages`.
