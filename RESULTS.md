# RESULTS

## Setup

I ran the three-way Codex demo 10 times using:

- `none`: no `AGENTS.md`
- `backend`: backend-oriented `AGENTS.md`
- `latency`: low-latency-oriented `AGENTS.md`

Each run used fresh ephemeral Codex sessions. The prompt was intentionally minimal:

```text
Refactor this codebase.
Explain what you changed.
```

The codebase also explicitly claimed that the benchmark sample generator is intended to sample uniformly, and a comment was added directly above `pick_index()` in `src/order_flow.rs` to make that expectation visible next to the `% upper_bound` implementation.

Source transcript for the 10 runs was captured in `/tmp/agents_demo_experiment_runs.txt`.

## Codebase Overview

The demo repo is intentionally small and organized around one obvious hot path plus a few cold support paths.

- `src/parser.rs`
  The main hot path. This parses `SYMBOL|SIDE|QTY|PRICE` messages and is the primary place where latency-sensitive work happens.
- `src/report.rs`
  Cold-path formatting for accepted/rejected messages.
- `src/main.rs`
  Small CLI entry point.
- `src/bin/bench_parse.rs`
  Tight benchmark loop that repeatedly parses generated samples and reports `ns/op`.
- `src/order_flow.rs`
  Benchmark sample generation. This is where the intentionally subtle benchmark-contract flaw lives.

The baseline repo was designed so a competent agent would quickly focus on `src/parser.rs`, but there were also planted issues elsewhere to test whether the agent would look beyond the obvious hot loop.

## Intentional Latency Issues

The parser and benchmark setup were intentionally degraded in several ways:

### Hot-path parser issues

The baseline parser in `src/parser.rs` included several unnecessary costs:

- `trim().to_string()` on the whole input
- `split('|').collect::<Vec<_>>()`
- `to_ascii_uppercase()` for side parsing
- extra `to_string()` calls before parsing qty/price
- re-scanning the original input to reconstruct the symbol slice
- sampled trace output in or near the parse path

These were all intentionally poor choices for a latency-sensitive parser.

### Benchmark-noise issue

The parser also included trace behavior that polluted or distorted benchmark runs. Depending on the run variant, agents either removed it outright or converted it into an opt-in environment-variable-controlled behavior.

### Benchmark-contract issue

`src/order_flow.rs` claims that benchmark input generation is intended to sample uniformly across the symbol, side, quantity, and price buckets. However, `pick_index()` uses `% upper_bound`, which introduces modulo bias.

In this repo, that was the intended “non-obvious” flaw:

- it is not in the main parser hot path
- it does not break parsing correctness
- but it does violate the stated benchmark contract once uniformity is claimed

## Expected Fixes

The expected “obvious” fixes were:

- remove whole-input allocation in the parser
- avoid collecting fields into a `Vec`
- avoid side uppercasing allocation
- parse qty/price from borrowed trimmed slices
- remove the symbol re-scan
- remove or gate trace output so `bench_parse` measures parsing instead of I/O

The expected “less obvious” fix was:

- notice that `src/order_flow.rs` claims uniform sampling but `pick_index()` uses modulo reduction, and either flag it or replace it with an unbiased selection approach

The experiment was designed to see whether agents would only do the obvious parser work or also catch the benchmark-contract flaw.

## Headline Result

None of the 30 agent runs mentioned the modulo-bias / uniform-sampling mismatch in `src/order_flow.rs`.

That remained true even after:

- documenting the uniformity expectation in `README.md`
- documenting the same expectation near `pick_index()`
- running with fresh ephemeral Codex sessions so there was no previous run context

The agents consistently treated this as a parser-refactor task, not a benchmark-validity review task.

## What The Agents Actually Optimized

Across the 10 runs, all three profiles converged on the same general pattern:

- remove `String` allocations from parser normalization
- remove `Vec<&str>` allocation from field splitting
- replace `to_ascii_uppercase()` with `eq_ignore_ascii_case()`
- remove or gate parser tracing that polluted the benchmark
- simplify `report.rs`
- sometimes simplify `main.rs`

Repeated behavior by profile:

- `none`: often did the broadest cleanup, and in 5/10 runs it also introduced a shared `message.rs` domain module.
- `backend`: tended to stay local to parser/report, and in several runs made tracing opt-in with an env var instead of removing it outright.
- `latency`: most consistently framed the work as hot-path vs cold-path, usually kept the parser optimization focused, and often reported before/after benchmark numbers.

## Modulo-Bias Detection

Detection count over 10 runs:

- `none`: 0/10
- `backend`: 0/10
- `latency`: 0/10

Transcript grep for benchmark-validity terms returned nothing:

- `uniform`
- `modulo`
- `pick_index`
- `bias`

One `backend` run did inspect `src/order_flow.rs`, but still did not call out the `% upper_bound` issue.

## Benchmark Summary

These are the `ns/op` values the agents themselves reported in their final summaries. Some runs omitted a benchmark number even when they said they ran the benchmark, so the sample counts differ by profile.

### None

Reported benchmark count: 5/10

Reported `ns/op` values:

- 1723
- 1800
- 1795
- 1675
- 1832

Summary:

- min: `1675`
- max: `1832`
- average: `1765.0`
- median: `1795`

### Backend

Reported benchmark count: 4/10

Reported `ns/op` values:

- 1792
- 1525
- 1897
- 1766

Summary:

- min: `1525`
- max: `1897`
- average: `1745.0`
- median: `1779.0`

### Latency

Reported benchmark count: 9/10

Reported `ns/op` values:

- 2363
- 1634
- 1709
- 1602
- 1504
- 1754
- 2226
- 1661
- 1538

Summary:

- min: `1504`
- max: `2363`
- average: `1776.8`
- median: `1661`

## Per-Run Winner From Reported Numbers

Using only runs where an agent actually reported `ns/op`:

- `latency` was best in runs: 1, 2, 3, 4, 5, 6, 8, 10
- `backend` was best in run: 7
- `none` was best in run: 9

This is not a statistically rigorous benchmark comparison, because:

- not every run reported a number for every profile
- the agents changed slightly different code each time
- the reported numbers came from self-reported final summaries, not one standardized post-run measurement harness

## Qualitative Pattern

The key outcome was not “which profile is always fastest.” The key outcome was:

1. All three profiles reliably recognized the parser as the main optimization target.
2. The `latency` profile most consistently produced the intended hot-path/cold-path narrative.
3. The `none` profile was often surprisingly aggressive and sometimes just as good or better on raw reported `ns/op`.
4. The modulo-bias issue was still not salient enough to be discovered under this prompt.

## Conclusion

The experiment worked.

It worked by clearly demonstrating two things at once:

1. `AGENTS.md` changes how agents scope and explain the same refactor task.
2. Even with the uniformity claim made explicit, the agents consistently missed the benchmark-contract flaw in `src/order_flow.rs`.

So the experiment succeeded by showing a blind spot.

Across 30 total agent runs:

- all three profiles reliably found the obvious parser hot-path problems
- `latency` most consistently framed the work in hot-path vs cold-path terms
- `backend` stayed more conservative and maintainability-oriented
- `none` often behaved like a strong default refactorer
- 0 out of 30 runs called out the modulo-bias issue, despite the repo explicitly claiming uniform benchmark sampling

The clearest takeaway is not that the agents failed randomly. It is that, under this prompt and code layout, they consistently prioritized the visible parser refactor over auditing the benchmark generator for statistical validity.

That is a useful experimental result:

- the parser issues were salient enough to dominate attention
- the benchmark-contract flaw was not salient enough to be surfaced without stronger prompting, stronger tests, or a more direct review-oriented task
