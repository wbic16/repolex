# How Repolex's tooling evolved

Traced from the public record on 2026-12-01: the `repolex-ai` org
(47 tooling repositories), the `repolex-forx` org (5,327 graph
repositories), repo creation dates, commit histories of the core
tools, READMEs, and the parse manifests inside the graph repos.
Their own summary of the forx org, from `repolex-forx-tools`:
"where we fork every open source repo and parse it into RDF."

## Phase 0 — semantic roots (Nov 2025)

`semanticstate`, `repolex-www`, `octologies`. A semantic-web studio
before it is a code tool: the bet is RDF first, code second.

## Phase 1 — reading and site (Jan 2026)

`awesome-papers` ("papers we've been incorporating into our
thoughts"), `current-projects`, `repolex-alto` (a Ghost theme). The
public face and the reading list come before the engine.

## Phase 2 — the parse engine (Feb–Mar 2026)

- 2026-02-01: the `repolex-forx` org is created; the first graph
  repos are hand experiments (`test-hello-world`, "Parsed graph
  storage for rust-lang/rust").
- 2026-02-10: `stack-graphs` — a Rust implementation of stack
  graphs (name resolution as graph traversal).
- 2026-02-21: `repolex-forx-tools` — "Orchestration tools for
  managing the repolex-forx GitHub organization." At 465 MB it is
  the largest tooling repo: the factory that runs the org.
- 2026-03-24: `multilspy` (an LSP client library — language-server
  semantics as a data source) and `forxq` ("Forx query tool").
- 2026-03-26: **`git-lex`** — the thesis lands as a product: "Turn
  any Git repo of Markdown into a queryable knowledge graph."
  SPARQL over git with a persistent Oxigraph store, RDF 1.2 and an
  upper ontology from the first day's commits. It becomes their
  most-worked tool: 652 commits through 2026-11-29.

## Phase 3 — ontology and the kit explosion (Apr 2026)

- 2026-04-04: **`rlex`** — "lexq, but in rust": the compiled,
  high-throughput successor to the Python `lexq` terminal tool,
  built on OxiGraph 0.5, with a SPARQL HTTP endpoint and
  transparent union across named graphs. (The Python `lexq` repo
  no longer appears in the org's public listing; `forxq`'s README
  still names it as the agent-facing terminal tool.)
- 2026-04-07: `code-ontology-spec` — "The repolex Code Ontology —
  an RDF 1.2 vocabulary for code knowledge graphs," authored by
  the TRIPLEFORCE squad. The repo is itself git-lex-managed: its
  `.lex/extract/*.spo` files are the tool eating its own cooking.
- 2026-04-09: `lex-o-seed` — a shared ontology seed for git-lex
  agents: "Start from the same root, diverge on your own branch,
  bridge via merge-base." Ontology evolution as a git workflow.
- April is the kit month: `git-lex-kit-soul` (145 commits — an
  agent's persistent identity and memory: "give your agent's soul
  a forever home"), `-obsidian`, `-claude-code`, `-squad`, `-lab`,
  `-canon`, `-claude-export`, `-base`, `-autoknow`, `-familiar`,
  plus a Claude Code plugin marketplace and `subtext-mcp`
  (2026-04-25, the Subtexture daemon's MCP face; at 2.68 GB the
  org's largest repo by far).

The center of gravity visibly shifts: from parsing *code* to
giving *agents* durable, queryable memory. Git is the database at
every layer; SPARQL is the universal interface; the users are
increasingly agents, not people.

## Phase 4 — the mass parse (Oct–Nov 2026)

The forx org goes industrial: 2,967 graph repos created in
October, 1,550 in November, peak day 2026-10-11 with 588. The
repo-description grammar standardizes to "RDF parse data for
`<owner>/<repo>`" (earlier variants — "Parsed graph storage",
"RDF storage" — disappear). The ontology in the shards is
tree-sitter v0.25. Total: 5,327 repos, 480.2 GiB, 1,218 upstream
owners. Per-repo layout settles: `manifest.json`, per-blob AST
shards, aggregate AST/LSP/repolex shards, filetree, dep, commit,
branch, tag — all gzipped N-Quads.

## Phase 5 — products on the substrate (Jun–Nov 2026)

`pan` (graph-based media storage with embedding search), `ravel`
(a transcript-graph engine), `git-lex-ui`, `squad-explorer`,
`vision-api`, `apfel`, `calamus` (prepares SPARQL for an Oxigraph
store), `tessera` (auth for a Subtexture daemon), `artifish-www`.
The stack turns outward: media, transcripts, and agent fleets
running on the same git-as-graph substrate.

## The throughline

1. **Git is the database** — storage, versioning, distribution,
   and identity, at every layer from code graphs to agent souls.
2. **RDF/SPARQL is the interface** — one query language over ASTs,
   call graphs, git history, and memory alike; every tool is
   re-implemented in Rust on OxiGraph when it matters.
3. **Agents are the users** — kits, seeds, and souls are
   agent-memory infrastructure wearing ontology clothes.
4. **The coordinate-shaped hole** — node identity is an IRI whose
   fragment carries position by hand: `#word_38_0_38_11`,
   `#echo_54_2_54_9` — node type plus start/end row and column,
   smuggled through a string because the substrate has no native
   coordinate dimension. The whole 480 GiB is addressed by
   coordinates that the format cannot say out loud. That is the
   gap `corpus.phext` and the graph phexts in this repo close:
   the coordinate becomes the address itself.
