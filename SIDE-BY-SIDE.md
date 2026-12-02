# Side by side: repolex as built vs the phext re-processing

The deep dive, 2026-12-01/02. Every number below was measured in
this repo's working sessions; every claim about the phext side was
verified against the reference tooling (libphext via phext-tool,
SQ v0.6.1, phext-edit from phext-lattice) — not just against this
repo's own parser. That distinction mattered; see "The format
finding" below.

## What repolex does

1. **Parse all of open source into RDF.** tree-sitter ASTs for 173
   dialects + LSP semantics + git history, emitted as gzipped
   N-Quads, one git repo per upstream project: the repolex-forx
   org, 5,327 repos, 480.2 GiB, 1,218 upstream owners.
2. **Query it with SPARQL.** lexq (Python, agent-facing) and rlex
   (Rust, OxiGraph) union named graphs across repos.
3. **Remember with it.** git-lex runs the same trick on Markdown:
   SPARQL over git as persistent agent memory — soul kits,
   ontology seeds, squads (Subtexture).

The thesis: git is the knowledge graph — storage, versioning,
and distribution in one substrate, no database server.

## The comparison

| dimension | repolex as built | the phext network (this repo) |
|---|---|---|
| storage unit | one git repo per upstream project (5,327 repos) | one phext per project (`graphs/`) + one index phext for the org |
| node identity | IRI + fragment smuggling coordinates: `#echo_54_2_54_9` (type, start/end row/col) | the coordinate *is* the address: layer = book, subject = scroll |
| table of contents | none natively — 3 extra index repos maintained by hand | `corpus.phext`: 6,547 scrolls, 1.36 MB, every repo one fetch |
| cross-repo edge | download the second repo (up to 19 GiB) + SPARQL union | a coordinate reference inside one file (`follow` resolves it) |
| one subject fetch | decompress shards / load an Oxigraph store | one coordinate fetch — mmap + binary search in phext-lattice (~2.4 µs class) |
| project setup | clone graph repo, `lexq download`, build/load store | `repolex convert <owner>--<repo>`: clone + all layers + fidelity proof, ~45 s for 530K triples |
| query | full SPARQL: joins, property paths, aggregates | PhextQL selection (scroll-granular extents) + triple pattern query; **SPARQL is strictly stronger today** |
| compression | gzip: bigiron's shards ≈ 3.0 MB | phext: 30.6 MB for the same graph (gzip wins ~10×; phext trades ratio for addressability) |
| raw size | bigiron 75.2 MB of quads (gzipped to ~3 MB in a 3.1 MB repo) | 30.6 MB phext — 2.46× smaller than raw quads, larger than gz |
| versioning | git per repo: history, branches, GitHub as CDN | git per repo too — the phexts live in this repo the same way |
| parsing | tree-sitter + LSP extraction (theirs, unchanged) | identical input — phext starts where their parser ends |
| agent memory | git-lex + kits (Markdown in, SPARQL out) | out of scope here; the same selection surface applies |

## Where phext helps them — the short list

- **The index.** Their org needs index repos because git has no
  TOC for 5,327 siblings. The corpus phext is that TOC, and every
  entry is addressable.
- **Identity.** Their fragments already encode coordinates in
  strings (`#word_38_0_38_11`). Phext says the coordinate out
  loud and makes it the storage address — the subject IRI is
  stated once per scroll instead of on every triple, which is
  where the 2.46× over raw quads comes from.
- **Edges.** A dependency stops being a second download + union
  and becomes a pointer: `repolex follow corpus.phext
  1.1.1/347.2.1/2.1.1` walks bigiron's dep scroll to pytest's
  record in one step.
- **Setup and hosting.** One command converts a project; the
  result serves whole under phext-edit (46,283 of 46,283 scrolls,
  deep coordinates included), SQ (283 of 283 on slybot), or the
  repo's own minimal `serve`.

## Where it doesn't

- **SPARQL.** Call-graph traversal, joins, and aggregates are
  real work rlex does today and PhextQL selection does not.
  The honest architecture is phext as the storage/addressing
  layer with their query engine — or a SPARQL-to-selection
  compiler — on top.
- **Compression.** gzip's 10× on their shards is real. A v2
  encoding that localizes the IRIs still repeated in object
  positions (parent links) would close much of it; not built.
- **Enrichment gaps are theirs to fix either way.** Two of three
  sampled repos ship empty LSP/aggregate shards; slybot's graph
  is 80% git history. Phext makes the gaps *visible* (analyze
  reports extents per layer) but doesn't fill them.

## The format finding (read this before trusting any phext benchmark)

The first version of this repo's toolchain wrote phext dimension
breaks as `\x09..\x01`. The real libphext breaks are: library
`\x01`, shelf `\x1F`, series `\x1E`, collection `\x1D`, volume
`\x1C`, book `\x1A`, chapter `\x19`, section `\x18`, scroll
`\x17`. Every self-consistent test passed — ingest/export
round-trips were exact — because the same wrong table wrote and
read the files. The ecosystem told the truth instead: SQ served
"100 scrolls," phext-edit returned empty contents, and phext-tool
counted a different number of scrolls at shifted coordinates.

Fix applied (commit `6350562` and follow-ups): both emitters
aligned to libphext's constants, every phext rebuilt, and the
acceptance test changed to the reference tools — phext-tool
count/select (283 = 283, 6,547 = 6,547, exact content at real
coordinates), SQ serving all 283 slybot scrolls, phext-edit
serving all 46,283 lexq scrolls including the deep coordinate
`1.1.1/1.1.3/2.95.70` that failed before. **An earlier claim in
this repo's README blamed SQ's "universe" model for the
100-scroll window; that was wrong — the defect was ours, and
the correction is recorded here and in the commit log.**

The lesson generalizes, and it is the deepest one in the dive:
a phext artifact is only phext when the reference implementation
reads it as such. Self-consistency is not interop.

## Verdict

Repolex is searching for a coordinate-addressed substrate and
paying for its absence in index repos, fragment-encoded
positions, and per-triple IRI repetition. Phext supplies that
substrate — measurably, tonight, on their own data — while
their parser and SPARQL engine remain the stronger halves of
their stack. The minimum viable network in this repo is the
proof: their whole sprawl, re-processed into seven phexts,
queryable by selection, walkable by coordinate, and readable
by the reference phext tools.
