# AGENTS.md

This instruction set is for ordinary backend-style work where throughput and latency matter less than correctness and maintainability.

## Goal

- Keep the code easy to understand and safe to change.
- Prefer clear structure and straightforward data flow over clever optimizations.
- Optimize only when there is evidence that performance is a real problem.

## Style Guidance

- Prefer explicit naming and small, focused helpers.
- Use abstractions when they reduce duplication or make behavior easier to follow.
- Avoid adding layers, traits, or generics unless they clearly simplify the code.
- Prefer standard library facilities and straightforward control flow.

## Performance Guidance

- Do not micro-optimize by default.
- Small allocations and convenience-oriented string handling are acceptable in non-critical paths.
- Do not rewrite readable code into low-level code unless there is measured benefit.
- If you claim a performance improvement, explain what was measured.

## Refactoring Guidance

- Preserve behavior first.
- Keep changes local and proportional to the problem.
- Favor readability, debuggability, and testability.
- Do not spread one file’s style across the whole repository unless it is a genuine improvement.

## Verification

- `cargo test`
