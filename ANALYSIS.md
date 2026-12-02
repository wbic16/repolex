# Why repolex-forx needs 5,327 repositories — a trace

Measured 2026-12-01 (EE 2048–2050) against the live GitHub API:
all 54 enumeration pages fetched and parse-verified (5,327 repos,
matching the org's `public_repos` exactly), one graph repo
(`supermodeltools--bigiron`, the smallest class) cloned and its
manifest and README read.

## What the org is

[repolex](https://repolex.ai) is open-source code intelligence:
tree-sitter parses a codebase (173 dialects), LSP resolves symbols,
and the result is stored as an RDF knowledge graph (N-Quads),
queryable with SPARQL via their `lexq` tool. Their thesis
([git-lex](https://git-lex.com)): *git is the knowledge graph* —
content-addressed storage, branching, merging, all already there.

## The storage unit is the repository

Each upstream project gets **one dedicated GitHub repository** in
the `repolex-forx` org, named `<owner>--<repo>`, holding that
project's parsed graph and nothing else:

- **5,327 repos, 0 forks**, covering **1,218 upstream owners**
  (top: `block` 109, `sphinx-contrib` 108, `NousResearch` 98).
- Description grammar is mechanical: 5,307 of 5,327 read
  *"RDF parse data for `<owner>/<repo>`"*.
- Inside each repo (verified on `supermodeltools--bigiron`):
  `manifest.json` + content-addressed shards of gzipped N-Quads —
  `blob/<blob-sha>.nq.gz` (per-file AST), `aggregate/ast|lsp|repolex/
  <commit>.nq.gz` (combined graphs), `filetree/`, `dep/`,
  `commit/`, `branch/`, `tag/`.
- Consumption matches the layout: `lexq download owner/repo`
  clones one repo to get one project's graph.

So the 5K repos are not sprawl or accident. They fall out of three
load-bearing choices:

1. **Git is the database, GitHub is the distribution.** A repo is
   the unit of cloning, versioning, and discovery GitHub gives
   away for free. One project per repo = one `git clone` per
   install, per-project history for free.
2. **The graph mirrors git's own addressing.** Shards are named
   by git blob/commit SHAs, so the graph repo's structure rhymes
   with the source repo's — at the cost of re-implementing a
   content-addressed store *inside* each of 5,327 repos.
3. **Isolation over union.** Each graph versions independently
   with its upstream. The price is paid at query time: their
   headline feature — *cross-repo* intelligence — needs many
   repos downloaded and unioned, plus a separate `index` repo
   (and a second one, `forx-index`) because 5,327 repos have no
   native table of contents.

## What it costs

- **480.2 GiB** of GitHub repo size across the org (mean 92 MiB,
  median 5.9 MiB). The tail is heavy: **81 repos ≥ 1 GiB** —
  `eslint--eslint` 19.18 GiB, `openjdk--jdk` 18.91 GiB,
  `rollup--rollup` 16.58 GiB — for source trees that are tens of
  MB. N-Quads are verbose, every repo re-carries the shared
  vocabulary, and git history multiplies it.
- **Burst-manufactured**: org created 2026-02-01; 2,967 repos in
  Oct 2026 and 1,550 in Nov 2026; peak day 2026-10-11 created 588.
  This is a pipeline's output, and the pipeline's unit is a repo
  because the storage design says so.
- **Edges are second-class.** A dependency between two upstream
  projects (e.g. bigiron → pytest) lives in a manifest inside one
  repo and can only be *followed* by downloading the other repo —
  another 3.8 GiB for pytest. The graph of graphs has no home.

## The compression

The workload itself is small and regular: per project — a
manifest, a set of subject-keyed triple groups in a handful of
layers, and edges to other projects. That is exactly what a
phext holds natively: subjects become scrolls, layers become a
coordinate dimension, projects become coordinates in one file,
and a cross-project edge becomes a coordinate reference in the
same file. See DESIGN.md.

What this repo does **not** claim: the 480 GiB of graph bytes do
not vanish. They re-encode (subject-grouped scrolls instead of
per-file gzipped shards, shared vocabulary stated once) and they
stop paying per-repo overhead — one history, one clone, one
index that is the file itself. The parse pipeline (tree-sitter,
LSP) is repolex's and stays theirs; this is the storage and
query layer, reformed.

*Method note: repo metadata came from the GitHub API, not from
cloning the org. One repo was cloned for structure; its `.nq.gz`
shards were not decompressed in this pass — the layout above is
from its manifest and README, which document it fully.*
