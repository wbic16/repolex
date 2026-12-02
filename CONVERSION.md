# Re-processing repolex-forx into a minimum viable phext network

Method and measured results, 2026-12-01. Everything below was
produced with the `repolex` tool in this repo and verified by
round-trip: exported triple counts equal ingested triple counts,
exactly, for every converted repository.

## The network (a handful of phexts)

| file | what it holds |
|---|---|
| `corpus.phext` | the index: all 5,327 forx repos + 1,218 owners, coordinate-addressed (1,357,499 B, 6,547 scrolls) |
| `tooling.phext` | the builders: all 47 repolex-ai repos, with history digests for the six core tools |
| `vocabulary.phext` | the shared ontology in use: 80 distinct predicates observed across the converted graphs, with counts |
| `network.phext` | the topology: how the orgs, tools, and graphs connect, with coordinates into the other phexts |
| `graphs/supermodeltools--bigiron.phext` | full conversion, all layers (209,021 triples) |
| `graphs/scrapy--slybot.phext` | full conversion (2,901 triples) |
| `graphs/agronholm--pyproject-flake8.phext` | full conversion (5,482 triples) |

Any other forx repo converts on demand with the same pipeline
(`repolex ingest` per layer into one phext), so the network grows
mechanically instead of by another 5,000 repos.

## Measured: supermodeltools/bigiron, layer by layer

| layer (book) | shards | raw quad bytes | triples |
|---|---|---|---|
| 2 filetree | 1 | 122,658 | 378 |
| 3 blob ASTs | 33 | 47,947,677 | 139,015 |
| 4 LSP aggregate | 1 | 1,212,544 | 3,066 |
| 5 AST aggregate | 1 | 25,898,228 | 66,524 |
| 6 commit/branch/tag | 3 | 8,596 | 30 |
| 7 dependencies | 1 | 2,039 | 8 |
| **total** | | **75,191,742** | **209,021** |

Result: one 30,565,296-byte phext — 2.46× smaller than the raw
quads, because each subject and graph IRI is stated once as an
address instead of repeated on every triple.

**Honest limit:** the gzipped shards total ~3.0 MB. Gzip wins on
raw ratio — repetition is what it eats. The phext form trades
that ratio for *addressability*: any subject is one coordinate
fetch, no decompress-and-scan of 40 shards, and the corpus index
makes the whole org one table of contents. A v2 encoding could
also localize the full IRIs still repeated inside object
positions (parent links), closing much of the gzip gap.

## Findings from the shards

- **Their quad streams contain blank lines** (33 across the
  converted layers) — harmless, but a naive `awk` count reads
  them as an 81st "predicate"; the true distinct count is 80.

- **~9 triples per AST node, always.** Across the samples, every
  node carries the same tree-sitter core set (type, label,
  grammarName, startRow, startColumn, endRow, endColumn, parent,
  text). 16,856 nodes in three small repos produced 80 distinct
  predicates total. The 480 GiB is this fixed per-node tax,
  multiplied by all of open source, times full-IRI repetition.
- **Enrichment is uneven.** bigiron has LSP and aggregate layers;
  slybot and pyproject-flake8 ship those shards *empty* (0 bytes).
  slybot's graph is mostly git history: 2,320 of its 2,901
  triples are the commit layer, not code.
- **Coordinates are already there, hiding in strings.** Subject
  fragments encode node type + start/end row/column
  (`#echo_54_2_54_9`). The phext conversion makes that positional
  information structural: layer = book, subject = scroll.
- **Queries work on the converted form.** Example, run against
  `graphs/supermodeltools--bigiron.phext`: subjects with
  tree-sitter `grammarName` `"command"` → 452 shell command nodes.

## Ask it questions — the PhextQL surface

PhextQL (Will's unified grammar of every text format, unified by
selection) is integrated as three primitives on the graph phexts:

```
repolex analyze graphs/scrapy--slybot.phext
  # extent map: 283 subjects, 2,901 triples, extents per layer,
  # predicate census (slybot is mostly git history: 224 of 283
  # subjects live in the commit layer)

repolex select graphs/supermodeltools--bigiron.phext 'p=<.../grammarName>,o="command"'
  # selection is scroll-granular (PhextQL selects extents, then
  # you read them); --out inscribes the selection as a phext with
  # its provenance as a standoff scroll in book 9 — base untouched

repolex follow corpus.phext 1.1.1/347.2.1/2.1.1
  # cross-scroll fetch: bigiron's dependency scroll names pytest's
  # coordinate; follow resolves it and returns pytest's record
```

## Grow the network

```
git clone git@github.com:repolex-forx/<owner>--<repo>.git
cd <owner>--<repo>
G=../graphs/<owner>--<repo>.phext
gunzip -c filetree/*.nq.gz          | repolex ingest /dev/stdin $G 2
gunzip -c blob/*.nq.gz              | repolex ingest /dev/stdin $G 3
gunzip -c aggregate/lsp/*.nq.gz     | repolex ingest /dev/stdin $G 4
gunzip -c aggregate/ast/*.nq.gz     | repolex ingest /dev/stdin $G 5
gunzip -c commit/*.nq.gz branch/*.nq.gz tag/*.nq.gz | repolex ingest /dev/stdin $G 6
gunzip -c dep/*.nq.gz               | repolex ingest /dev/stdin $G 7
repolex export $G | wc -l   # == source triple count
```

Note the real layout: there is no single `aggregate.nq.gz` — the
aggregates live at `aggregate/ast/<commit>.nq.gz`,
`aggregate/lsp/<commit>.nq.gz`, and `aggregate/repolex/<commit>.nq.gz`
(the last is the union of the AST+LSP+dataflow layers; ingest it
only if you want it as its own book). The tool refuses a 0-triple
ingest, so a mistyped path fails loudly instead of writing an
empty phext.
