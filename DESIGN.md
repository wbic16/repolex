# Design — one repo, coordinates instead of clones

## The move

repolex-forx: **repository = unit of storage** (5,327 units).
Here: **coordinate = unit of storage** (one repository, two kinds
of phext).

## corpus.phext — the org, compressed

The index of the entire org as a single phext (built by
`tools/build_corpus.py` from the verified API enumeration):

| Coordinate | Holds |
|---|---|
| `1.1.1/1.1.1/1.1.1` | Corpus manifest: counts, scheme, provenance |
| `1.1.1/1.<v>.1/1.1.1` | Special org repos (`.github`, `index`, `forx-index`) |
| `1.1.1/<c>.1.1/1.1.1` | Upstream owner scroll (c ≥ 2; owners by repo count desc, then name) |
| `1.1.1/<c>.<v>.1/1.1.1` | One upstream repo's graph record (name, upstream URL, graph size, dates) |
| `1.1.1/<c>.<v>.1/2.1.1` | That repo's dependency edges, as coordinates in this file |

The dependency edge is the point: in the org, following
bigiron → pytest costs a second multi-GiB clone. Here bigiron's
chapter-2 scroll names pytest's coordinate — `1.1.1/<c>.<v>.1/1.1.1`
— inside the same file. Cross-repo reference becomes intra-file
navigation.

## Graph phexts — the workload itself

One phext per upstream project (or one phext for many — the
format doesn't care), produced by `repolex ingest` from the same
N-Quads the org stores in shards:

| Dimension | Meaning |
|---|---|
| library.shelf.series | the graph corpus (`1.1.1`) |
| collection.volume | the project (assigned at ingest) |
| book | **layer**: 1 manifest, 2 filetree, 3 blob/AST, 4 LSP, 5 aggregate, 6 commit/branch/tag, 7 dep |
| chapter.section.scroll | subject ordinal (first-seen order, base-100 spread) |

A subject scroll reads:

```
SUBJECT <iri>
<predicate> <object>
<predicate> <object>
```

This is the phext form of their content-addressed shard: one
subject, one address, fetchable in one split-walk — no shard
file, no gzip, no repo. `repolex query` pattern-matches
subject/predicate/object across the file (the `SELECT ?s ?p ?o`
core that `lexq` is most often asked for); `repolex export`
writes the triples back out as N-Triples, losslessly.

## What maps, what doesn't

Maps cleanly:
- Per-file AST graphs → layer 3, grouped by subject.
- Aggregate/LSP/dataflow graphs → layers 4–5, same treatment.
- commit/branch/tag/filetree/dep graphs → layers 2, 6, 7.
- Manifests → layer 1 scrolls; dep edges → coordinates.
- Versioning → git, once, at the repo level — the same trick
  they use, one level up.

Deliberately out of scope (named, not smoothed over):
- **Full SPARQL.** Pattern query is the core; SPARQL algebra is
  future work and would be dishonest to stub.
- **The parse pipeline.** tree-sitter/LSP extraction is
  repolex's engine and stays upstream of this storage layer.
- **`.nq.gz` reading.** The tool reads plain N-Triples/N-Quads;
  shards pipe through `gunzip -c` — gzip is a transport detail,
  not a storage model.
- **480 GiB of graph bytes.** Compression here is structural
  (one history, shared vocabulary, no per-repo overhead), not a
  claim that the triples themselves shrink to nothing.

## Why this is the same workload

Every operation the org's layout supports has a coordinate form:
download a project = fetch its coordinate subtree; load a graph
= open one file; follow a dependency = resolve a coordinate;
index the org = the corpus phext's own table of contents. The
5,327 repos were a storage decision. This is the same decision
made one level down, where the addressing is free.
