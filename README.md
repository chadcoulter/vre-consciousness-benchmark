# VRE Consciousness Benchmark

A Rust CLI that runs the existing `photonic-vre` tokenizer and `photonic-qminsky` Consciousness Register on a JSON case set. It outputs token vectors, graph retrieval rankings, and exact/substring baseline results. It imports the upstream crates via local path dependencies; it does not copy their implementations.

## Run

From this directory (with Rust/Cargo installed and the sibling `Photonic-research/photonic-core` tree present):

```sh
cargo test --offline
cargo run --offline -- run examples/cases.json examples/report.json
```

Input is an array of `{ "concept": "...", "query": "...", "relevant": ["..."] }`. Each unique concept is added to one register before queries run. The output JSON records the input relevance labels but does not infer or score their correctness. `exact` and `substring` are case-insensitive baseline matches; `vre` is the upstream graph query's token-position match ranking (ties sorted by label for stable JSON). All results are software outputs.

The local dependency path in `Cargo.toml` assumes this repository lives at `/mnt/c/Users/ccoulter/Documents/GitHub/vre-consciousness-benchmark` and the upstream workspace at `/mnt/c/Users/ccoulter/Photonic-research/photonic-core`. Adjust those paths on another machine. No network service or credentials are used.

The example run writes `examples/report.json`. Current upstream dependencies emit compiler warnings; the benchmark tests still pass.
