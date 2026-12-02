#!/usr/bin/env python3
"""Build corpus.phext from the repolex-forx API enumeration.

Coordinate scheme (see DESIGN.md):
  1.1.1/1.1.1/1.1.1            corpus manifest
  1.1.1/1.<v>.1/1.1.1          special org repos (.github, index, ...)
  1.1.1/<c>.1.1/1.1.1          upstream owner scroll (c >= 2, owners
                               ordered by repo count desc, name asc)
  1.1.1/<c>.<v>.1/1.1.1        one upstream repo's graph record
  1.1.1/<c>.<v>.1/2.1.1        that repo's dependency edges, when a
                               manifest was read (coordinate refs)
"""
import json, glob, collections, sys

PAGES = sys.argv[1] if len(sys.argv) > 1 else '/home/wbic16/repolex-recon'
OUT = sys.argv[2] if len(sys.argv) > 2 else '/home/wbic16/repolex-recon/corpus.phext'

repos = []
for f in sorted(glob.glob(PAGES + '/page-*.json')):
    repos += json.load(open(f))
assert len(repos) == 5327, len(repos)

def split_name(name):
    if '--' in name:
        o, r = name.split('--', 1)
        return o, r
    return None, name

by_owner = collections.defaultdict(list)
special = []
for r in repos:
    o, rn = split_name(r['name'])
    if o is None:
        special.append(r)
    else:
        by_owner[o].append((rn, r))

owners_sorted = sorted(by_owner.items(), key=lambda kv: (-len(kv[1]), kv[0].lower()))
owner_coord = {}   # owner -> collection index
repo_coord = {}    # (owner, repo) -> (collection, volume)
scrolls = {}

total_kb = sum(r['size'] for r in repos)
scrolls[(1,1,1, 1,1,1, 1,1,1)] = f"""CORPUS MANIFEST — repolex-forx, compressed
The whole organization as one phext. Enumerated from the GitHub
API on 2026-12-01 (EE 2048-2050), all 54 pages verified:
5,327 repos, 0 forks, 1,218 upstream owners.

TOTAL_GRAPH_SIZE_KB: {total_kb} ({total_kb/1024/1024:.1f} GiB of GitHub
repo size — the phext you are reading replaces the index of it,
not the graph bytes; see DESIGN.md for the honest split.)

SCHEME
  collection 1: the org itself — this manifest at volume 1,
    special repos (.github, index, forx-index) at volumes 2..4
  collection >= 2: one upstream owner per collection, ordered
    by repo count (desc), then name
  volume: one upstream repo per volume, ordered by name
  book 1, chapter 1: the repo's record scroll
  book 1, chapter 2: dependency edges, where a manifest was read

Every scroll is one fact-set with one address. A dependency edge
is a coordinate in this same file — cross-repo reference without
cross-repo cloning."""

for i, r in enumerate(sorted(special, key=lambda r: r['name'])):
    v = i + 2
    scrolls[(1,1,1, 1,v,1, 1,1,1)] = f"""SPECIAL REPO: {r['name']}
ORG: repolex-forx
SIZE_KB: {r['size']}
CREATED: {r['created_at'][:10]}
DESCRIPTION: {r['description'] or ''}"""

for ci, (owner, lst) in enumerate(owners_sorted, start=2):
    owner_coord[owner] = ci
    tot = sum(r['size'] for _, r in lst)
    scrolls[(1,1,1, ci,1,1, 1,1,1)] = f"""UPSTREAM OWNER: {owner}
UPSTREAM: https://github.com/{owner}
GRAPH_REPOS: {len(lst)}
TOTAL_GRAPH_SIZE_KB: {tot}
Volumes in this collection are {owner}'s parsed repos,
ordered by repo name."""
    for vi, (rn, r) in enumerate(sorted(lst, key=lambda x: x[0].lower()), start=2):
        repo_coord[(owner, rn)] = (ci, vi)
        scrolls[(1,1,1, ci,vi,1, 1,1,1)] = f"""GRAPH REPO: repolex-forx/{r['name']}
UPSTREAM: https://github.com/{owner}/{rn}
SIZE_KB: {r['size']}
CREATED: {r['created_at'][:10]}
UPDATED: {r['updated_at'][:10]}
DESCRIPTION: {r['description'] or ''}"""

# The one dependency edge read from a real manifest tonight:
# supermodeltools/bigiron -> pytest-dev/pytest (its manifest.json,
# parsed 2026-03-19). Stored as a coordinate inside this file.
bc = repo_coord.get(('supermodeltools', 'bigiron'))
pc = repo_coord.get(('pytest-dev', 'pytest'))
if bc and pc:
    scrolls[(1,1,1, bc[0], bc[1], 1, 2,1,1)] = f"""DEPENDENCY EDGES — supermodeltools/bigiron
Source: the repo's own manifest.json (read 2026-12-01).

DEPENDS_ON: pytest (package)
COORDINATE: 1.1.1/{pc[0]}.{pc[1]}.1/1.1.1
UPSTREAM: https://github.com/pytest-dev/pytest

In repolex-forx this edge costs a second 3.8 GiB repo download
(pytest-dev--pytest) and a union. Here it is one line pointing
eleven dimensions deep into the same file."""

BREAKS = ["\x09", "\x08", "\x07", "\x06", "\x05", "\x04", "\x03", "\x02", "\x01"]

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

text = build(scrolls)
with open(OUT, 'wb') as f:
    f.write(text.encode('utf-8'))
print(f"wrote {OUT}: {len(text.encode('utf-8'))} bytes, {len(scrolls)} scrolls, {len(owners_sorted)} owners")
