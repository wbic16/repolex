#!/usr/bin/env python3
"""Rebuild vocabulary/tooling/network phexts with libphext breaks."""
import json

BREAKS = ["\x01", "\x1f", "\x1e", "\x1d", "\x1c", "\x1a", "\x19", "\x18", "\x17"]

def build(scrolls):
    tree = {}
    for coord, text in scrolls.items():
        node = tree
        for dim in coord[:-1]:
            node = node.setdefault(dim, {})
        node[coord[-1]] = text
    def emit(node, depth):
        if isinstance(node, str):
            return node
        if not node:
            return ""
        keys = sorted(node)
        return BREAKS[depth].join(emit(node.get(i, {}), depth + 1) for i in range(1, max(keys) + 1))
    return emit(tree, 0)

# vocabulary
preds = []
for line in open('/tmp/conv/predicates.txt'):
    parts = line.split(None, 1)
    if len(parts) == 2 and parts[1].strip():
        preds.append((int(parts[0]), parts[1].strip()))
assert len(preds) == 80, len(preds)
s = {(1,1,1,1,1,1,1,1,1): "MANIFEST\nvocabulary.phext - the shared ontology observed across the converted repolex-forx graphs.\nSource: distinct predicates in blob + AST-aggregate layers of supermodeltools--bigiron, scrapy--slybot, agronholm--pyproject-flake8 (converted 2026-12-01).\nScrolls: one per predicate at 1.1.1/2.<rank>.1/1.1.1, ordered by observed count, descending.\nDistinct predicates: 80\n"}
for i, (count, pred) in enumerate(preds):
    s[(1,1,1,2,i+2,1,1,1,1)] = "PREDICATE %s\nobserved: %d\n" % (pred, count)
open('vocabulary.phext', 'w').write(build(s))
print('vocabulary:', len(s))

# tooling
repos = json.load(open('/home/wbic16/repolex-recon/repolex-ai.json'))
repos.sort(key=lambda r: r['created_at'])
digests = {
 'git-lex': 'commits: 652 | 2026-03-26 .. 2026-11-29 | files: 78 | Turn any Git repo of Markdown into a queryable knowledge graph. SPARQL over git, persistent Oxigraph store, RDF 1.2 from day one.',
 'rlex': 'commits: 31 | 2026-04-04 .. 2026-11-22 | files: 39 | lexq, but in rust. Rust SPARQL engine/catalog/viz server on OxiGraph 0.5; SPARQL HTTP via axum; transparent graph union.',
 'forxq': 'commits: 1 | 2026-09-17 | files: 1 | Designated query interface for Forx graphs; points at rlex (native) and lexq (Python terminal tool).',
 'code-ontology-spec': 'commits: 6 | 2026-04-07 | files: 24 | The repolex Code Ontology - an RDF 1.2 vocabulary for code knowledge graphs. Itself git-lex-managed (.lex/extract/*.spo).',
 'lex-o-seed': 'commits: 4 | 2026-04-09 .. 2026-06-20 | files: 2 | Shared ontology seed for git-lex agents: same root, divergent branches, bridge via merge-base.',
 'git-lex-kit-soul': 'commits: 145 | 2026-04-04 .. 2026-11-29 | files: 25 | Agent identity/memory kit for git-lex: SOUL.md, FOUNDATION.md, daily journal classes.',
}
s = {(1,1,1,1,1,1,1,1,1): "MANIFEST\ntooling.phext - the builders: every public repo in the repolex-ai org (47), snapshot 2026-12-01.\nRecords at 1.1.1/2.<volume>.1/1.1.1 ordered by creation; history digests for the six core tools at chapter 2 (1.1.1/2.<volume>.1/2.1.1).\nFull story: EVOLUTION.md in wbic16/repolex.\n"}
for i, r in enumerate(repos):
    v = i + 2
    s[(1,1,1,2,v,1,1,1,1)] = "REPO repolex-ai/%s\ngithub: https://github.com/repolex-ai/%s\ncreated: %s\nsize_kb: %s\ndescription: %s\n" % (r['name'], r['name'], r['created_at'], r['size'], r['description'] or '')
    if r['name'] in digests:
        s[(1,1,1,2,v,1,2,1,1)] = "HISTORY repolex-ai/%s\n%s\n" % (r['name'], digests[r['name']])
open('tooling.phext', 'w').write(build(s))
print('tooling:', len(s))

# network
s = {(1,1,1,1,1,1,1,1,1): "MANIFEST\nnetwork.phext - the minimum viable phext network for the repolex corpus: how the pieces connect, with coordinates.\nMembers: corpus.phext (the 5,327-repo index), tooling.phext (the 47 builders), vocabulary.phext (80 predicates), graphs/*.phext (full conversions).\n"}
s[(1,1,1,2,1,1,1,1,1)] = """TOPOLOGY
repolex-ai (47 tooling repos, tooling.phext) builds and runs repolex-forx (5,327 graph repos, corpus.phext).
repolex-ai/repolex-forx-tools orchestrates the forx org (fork upstream -> parse -> publish graph repo).
repolex-ai/git-lex is the substrate thesis (SPARQL over git); repolex-ai/rlex + forxq query the graphs; repolex-ai/subtext-mcp serves Subtexture.
The tooling repos parse themselves: git-lex and rlex carry repolex-parse.yml workflows, and repolex-ai's own repos appear inside forx (e.g. repolex-ai--lexq).
"""
s[(1,1,1,3,1,1,1,1,1)] = """CONVERTED GRAPHS (full, verified lossless 2026-12-01)
supermodeltools--bigiron -> graphs/supermodeltools--bigiron.phext | corpus 1.1.1/347.2.1/1.1.1 | 209,021 triples | dep edge: -> pytest, corpus 1.1.1/11.16.1/1.1.1
scrapy--slybot -> graphs/scrapy--slybot.phext | 2,901 triples | manifest dependencies: none recorded
agronholm--pyproject-flake8 -> graphs/agronholm--pyproject-flake8.phext | 5,482 triples | manifest dependencies: none recorded
repolex-ai--lexq -> graphs/repolex-ai--lexq.phext | 530,540 triples | converted by the one command, 2026-12-02
"""
s[(1,1,1,4,1,1,1,1,1)] = """GROWTH
Any other forx repo joins by conversion, not by another git repo: repolex convert <owner>--<repo> (clone, all layers, fidelity verify), then add its line here; its record already exists in corpus.phext.
The 480 GiB stays where it is; the network holds the map, the vocabulary, the builders, and as many full graphs as are worth converting.
"""
open('network.phext', 'w').write(build(s))
print('network:', len(s))
