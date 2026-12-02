# repolex — the 5,327-repo workload, in one repo

[repolex-forx](https://github.com/repolex-forx) stores the RDF
code graph of every parsed open-source project in its **own
GitHub repository** — 5,327 repos, 480 GiB, one per upstream
project — because git is their database and a repo is its unit
of distribution.

This repo handles the same workload with the unit moved one
level down: from repositories to **phext coordinates**.

- `ANALYSIS.md` — the trace: why they need 5K repos, measured
  against the live API (counts, sizes, naming and description
  grammar, creation bursts, one repo's internal layout).
- `DESIGN.md` — the coordinate scheme that replaces the org.
- `corpus.phext` — the entire org's index as one phext: every
  owner and every graph repo at its own coordinate, dependency
  edges as intra-file references.
- `src/main.rs` — `repolex`, a zero-dependency Rust tool that
  ingests N-Quads into graph phexts (subjects as scrolls, layers
  as a coordinate dimension) and queries/exports them losslessly.
- `tools/build_corpus.py` — regenerates `corpus.phext` from a
  GitHub API enumeration of the org.
- `samples/` — a worked ingest example.

## Use

```bash
cargo build --release

# the org index, in one file
./target/release/repolex toc corpus.phext | head
./target/release/repolex fetch corpus.phext 1.1.1/1.1.1/1.1.1

# a project's graph: shards in, coordinates out
gunzip -c aggregate.nq.gz | ./target/release/repolex ingest /dev/stdin graph.phext 5
./target/release/repolex query graph.phext - <http://repolex.ai/ns#dependsOn> -
./target/release/repolex export graph.phext | head
```

## Standing

Storage and query layer only: the tree-sitter/LSP parse pipeline
is repolex's own work and stays upstream. Full SPARQL is named
future work in DESIGN.md, not stubbed. Graph shards from the org
were not decompressed for the sample; its facts come from the
repo's own manifest and README.

Copyright (c) Phext, Inc.

## The minimum viable phext network

The re-processing of the whole sprawl into a handful of phexts:
 (the 5,327-repo index),  (the 47
builders),  (the shared ontology in use),
 (how it connects), and full graph conversions
under . Method and measurements: [CONVERSION.md](CONVERSION.md).
How their tooling evolved: [EVOLUTION.md](EVOLUTION.md).
