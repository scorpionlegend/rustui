# Performance Benchmarks / Regression Tracking

## Current baseline (automated)

- `crates/etui-widgets/tests/performance.rs`
  - `virtual_list_paints_only_visible_rows_for_large_mailbox` (functional virtualization guard)
  - `virtual_list_scrolls_within_large_range` (large-range guard)
  - `benchmark_virtual_list_large_mailbox` (`#[ignore]`, manual benchmark)

## Run manually

```powershell
cargo test -p etui-widgets --test performance -- --ignored --nocapture
```

## Tracking

- Record layout/paint timings from the ignored benchmark in PR/commit notes when performance-sensitive changes land.
- Keep virtualization tests passing as regression guards.
- Add scene/render benchmarks for OpenWrite large-document cases as M4/M6 follow-up when stabilized.
