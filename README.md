# VRE tokenizer and consciousness study

An inspectable Rust study harness for the existing VRE gematria tokenizer and Consciousness Register. The ordered JSON operations let you tokenize text, add concepts through the VRE → Consciousness → Q-Minsky interface, relate nodes explicitly, spread activation, query, run dream cycles, and inspect graph snapshots. The implementation lives in the upstream `photonic-vre` and `photonic-qminsky` crates; this package calls those implementations rather than reproducing them.

Run with Rust/Cargo and the sibling `Photonic-research/photonic-core` source tree:

    cargo test --offline
    cargo run --offline -- study examples/study.json examples/study-result.json

`examples/study.json` shows the operation format. `study` takes an input JSON file and output JSON file. `seed` defaults to 42 and `max_concepts` to 5000. Operations run in order:

- `tokenize`: `text` → full proactive VRE tokenization, semantic axis, cache key, Q-Minsky parameters.
- `add`: `text` → process through the original integrated interface, including graph activation and Q-Minsky branches.
- `relate`: `from`, `to`, `relation`, `weight` → directed edge. Relation is a Rust enum name (`Similarity`, `Causes`, `Composes`, `Analogous`, `Contrasts`, `Cooccurs`).
- `activate`: `text`, `initial`, `depth` → spreading activation.
- `query`: `text` → original graph query response.
- `dream`: `cycles` → original register's dream traces.
- `snapshot`: graph nodes, edges, patterns, and metrics at that point.

The output includes each event and a final graph with node token embeddings, amplitude and activation history, and edge metadata. The example invocation produced 7 events, 2 nodes, and 1 edge.

This repo currently uses local path dependencies in `Cargo.toml`, so a clone alone cannot compile without the upstream source tree at the corresponding relative location. The upstream crates emit compiler warnings. No external API or credentials are required.
