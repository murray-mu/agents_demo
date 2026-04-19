# AGENTS.md

This repository is a small demo for agentic coding in a market-connectivity setting.

## Goal

Show that agents can distinguish between:

- hot paths that should be optimized carefully, and
- cold paths that should stay readable and maintainable.

## Performance Policy

### Hot paths

In this repo, treat these as hot paths:

- `src/parser.rs`
- code called in tight loops from `src/bin/bench_parse.rs`

Rules:

- Prefer predictable control flow and minimal allocations.
- Avoid unnecessary abstraction if it adds overhead in the parsing loop.
- Keep optimizations local and explain non-obvious choices with brief comments.
- Preserve behavior first. Measure before claiming a performance win.
- Do not allocate, clone, uppercase, or build temporary collections in the parser unless behavior requires it.

### Cold paths

In this repo, treat these as cold paths:

- `src/report.rs`
- `src/main.rs`
- tests and human-readable error/report formatting

Rules:

- Prefer readability, explicit naming, and maintainability.
- Small helpers are useful when they simplify understanding.
- Favor diagnostics and debuggability over micro-optimizations.
- Do not import hot-path coding style into these files.

## Refactoring Rule

If you change both hot and cold code in one task:

1. Identify which code is hot and which is cold.
2. Keep performance-focused changes narrowly scoped to the hot code.
3. Make surrounding cold-path code easier to read, not cleverer.
4. If you optimize the parser, mention the avoided allocations and the benchmark result.

## Verification

When changing hot-path logic, run:

- `cargo test`
- `cargo run --bin bench_parse`
