# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust, written without AI.

Puzzle inputs go in `data/`, which git ignores: the Advent of Code FAQ asks that inputs not be
shared.

## Build

Use a mise-activated shell and install the tools declared in `mise.toml`:

```bash
mise trust && mise install && mise reshim
cargo make b   # build
cargo make t   # test
cargo make r   # run
```

The first build installs the nightly toolchain selected in `rust-toolchain.toml`. Without mbx, use
`CARGO_CMD=cargo cargo make <task>`.
