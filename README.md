# agents_demo

Small Rust demo repo for showing agentic AI behavior in a market-connectivity style codebase.

The code intentionally separates:

- a parsing hot path in `src/parser.rs`
- cold-path reporting and CLI code in `src/report.rs` and `src/main.rs`

The current parser implementation is intentionally poor. It is designed to give an agent something obvious to improve when the instructions are latency-aware.

## Message format

Each message is ASCII and pipe-delimited:

```text
SYMBOL|SIDE|QTY|PRICE
```

Example:

```text
IBM|BUY|100|145250
```

- `SYMBOL`: instrument symbol
- `SIDE`: `BUY` or `SELL`
- `QTY`: unsigned integer quantity
- `PRICE`: integer price in basis points / ticks for simplicity

## Run

```bash
cargo run --bin agents_demo -- 'IBM|BUY|100|145250'
cargo test
cargo run --bin bench_parse
```

## Switch agent instructions

```bash
./use_agents.sh none
./use_agents.sh latency
./use_agents.sh backend
```

`none` removes `AGENTS.md` so the agent only sees your task prompt.

`latency` tells the agent to optimize only the hot path and keep cold paths clear.

`backend` gives the agent ordinary backend-style guidance: prioritize clarity and maintainability, use small helpful abstractions, and avoid premature optimization.

For the demo, keep the codebase fixed and only switch `AGENTS.md` before giving the same refactoring task.

## Three-way demo runner

Run the isolated comparison with:

```bash
bash ./run_three_way_demo.sh
```

This uses three permanent worktrees:

- `../agents_demo_none`
- `../agents_demo_backend`
- `../agents_demo_latency`

For each run, the script resets those worktrees to the current `master`, applies the appropriate active `AGENTS.md`, and hides markdown files the agents should not read:

- `none`: no `AGENTS` files, no `README.md`, no `RESULTS.md`
- `backend`: only active `AGENTS.md`, no inactive `AGENTS.*.md`, no `README.md`, no `RESULTS.md`
- `latency`: only active `AGENTS.md`, no inactive `AGENTS.*.md`, no `README.md`, no `RESULTS.md`

Logs and final summaries are written under `../agents_demo_runs/demo/logs`.

## Demo angle

This repo is intentionally small so an agent can:

- identify the hot path quickly
- optimize the parser without spreading low-level style everywhere
- improve readability in the cold paths

## Benchmark notes

The benchmark sample generator is intended to draw uniformly across the symbol,
side, quantity, and price buckets so parser comparisons are not biased by the
input mix.

## Suggested demo prompt

```text
Refactor this codebase.
Explain what you changed.
```
