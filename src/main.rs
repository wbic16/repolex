//! repolex — the repolex-forx workload, reformed into one repository.
//!
//! repolex-forx stores one GitHub repository per parsed upstream
//! project (5,327 repos): each holds gzipped N-Quads shards of that
//! project's RDF code graph. The unit of storage is a repo because
//! git is their distribution mechanism.
//!
//! Here the unit of storage is a coordinate. This tool stores the
//! same graphs in phext files — one file can hold the whole corpus —
//! and answers the same core questions lexq answers: fetch one
//! subject's triples, pattern-match across the graph, get the data
//! back out as N-Triples, losslessly.
//!
//! Phext addressing follows libphext semantics (the reference
//! implementation is wbic16/libphext-rs): a coordinate is nine
//! dimensions — library.shelf.series / collection.volume.book /
//! chapter.section.scroll — and the text is nested splits on the
//! break bytes \x09..\x01, highest dimension outermost.
//!
//! Zero dependencies. The format is the database.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

// ---------------------------------------------------------------- phext core

/// Dimension breaks, outermost (library) to innermost (scroll),
/// exactly as libphext defines them (phext.rs): library \x01,
/// shelf \x1F, series \x1E, collection \x1D, volume \x1C,
/// book \x1A, chapter \x19, section \x18, scroll \x17.
/// (An earlier version of this tool used \x09..\x01 and produced
/// files only its own parser could read; libphext alignment is
/// verified against phext-tool, SQ, and phext-edit.)
const BREAKS: [char; 9] = [
    '\u{1}', '\u{1f}', '\u{1e}', '\u{1d}', '\u{1c}', '\u{1a}', '\u{19}', '\u{18}', '\u{17}',
];

type Coord = [usize; 9];

fn fmt_coord(c: &Coord) -> String {
    format!(
        "{}.{}.{}/{}.{}.{}/{}.{}.{}",
        c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8]
    )
}

fn parse_coord(s: &str) -> Option<Coord> {
    let mut out = [0usize; 9];
    let groups: Vec<&str> = s.split('/').collect();
    if groups.len() != 3 {
        return None;
    }
    for (g, grp) in groups.iter().enumerate() {
        let parts: Vec<&str> = grp.split('.').collect();
        if parts.len() != 3 {
            return None;
        }
        for (i, p) in parts.iter().enumerate() {
            out[g * 3 + i] = p.parse().ok()?;
            if out[g * 3 + i] == 0 {
                return None;
            }
        }
    }
    Some(out)
}

/// Fetch the scroll at `coord` (libphext nested-split semantics).
fn fetch(text: &str, coord: &Coord) -> String {
    let mut node = text;
    for (i, &dim) in coord.iter().enumerate() {
        let parts: Vec<&str> = node.split(BREAKS[i]).collect();
        node = if dim - 1 < parts.len() { parts[dim - 1] } else { "" };
    }
    node.to_string()
}

/// Enumerate all non-empty scrolls with their coordinates.
fn toc(text: &str) -> Vec<(Coord, String)> {
    fn walk(node: &str, depth: usize, coord: &mut Coord, out: &mut Vec<(Coord, String)>) {
        if depth == 9 {
            if !node.trim().is_empty() {
                out.push((*coord, node.to_string()));
            }
            return;
        }
        for (i, part) in node.split(BREAKS[depth]).enumerate() {
            coord[depth] = i + 1;
            walk(part, depth + 1, coord, out);
        }
    }
    let mut out = Vec::new();
    walk(text, 0, &mut [1; 9], &mut out);
    out
}

/// Serialize a coordinate->scroll map back into phext text.
fn build(scrolls: &BTreeMap<Coord, String>) -> String {
    // nested tree of maps; leaves are scroll text
    #[derive(Default)]
    struct Node {
        kids: BTreeMap<usize, Node>,
        leaf: Option<String>,
    }
    let mut root = Node::default();
    for (coord, text) in scrolls {
        let mut node = &mut root;
        for &dim in &coord[..8] {
            node = node.kids.entry(dim).or_default();
        }
        let leaf = node.kids.entry(coord[8]).or_default();
        leaf.leaf = Some(text.clone());
    }
    fn emit(node: &Node, depth: usize) -> String {
        if let Some(t) = &node.leaf {
            return t.clone();
        }
        if node.kids.is_empty() {
            return String::new();
        }
        let max = *node.kids.keys().max().unwrap();
        let parts: Vec<String> = (1..=max)
            .map(|i| node.kids.get(&i).map(|k| emit(k, depth + 1)).unwrap_or_default())
            .collect();
        parts.join(&BREAKS[depth].to_string())
    }
    emit(&root, 0)
}

// ---------------------------------------------------------------- triples

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Triple {
    subject: String,
    predicate: String,
    object: String,
}

/// Parse one N-Triples / N-Quads line. Subjects and predicates are
/// `<iri>` or bare tokens; objects may be `<iri>`, `"literal"`, or a
/// bare token; an optional 4th term (graph) is accepted and dropped
/// (the layer is carried by the phext book dimension instead).
/// Returns None for comments/blank lines. This is a scanner for the
/// well-formed subset repolex-forx emits, not a full RDF parser.
fn parse_triple(line: &str) -> Option<Triple> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let mut terms: Vec<String> = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while terms.len() < 3 && i < bytes.len() {
        // skip spaces
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'<' {
            let start = i;
            while i < bytes.len() && bytes[i] != b'>' {
                i += 1;
            }
            i = (i + 1).min(bytes.len());
            terms.push(line[start..i].to_string());
        } else if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            // datatype / lang suffix rides along with the literal
            while i < bytes.len() && bytes[i] != b' ' {
                if bytes[i] == b'^' && i + 1 < bytes.len() && bytes[i + 1] == b'^' {
                    i += 2;
                    if i < bytes.len() && bytes[i] == b'<' {
                        while i < bytes.len() && bytes[i] != b'>' {
                            i += 1;
                        }
                        i = (i + 1).min(bytes.len());
                    }
                    break;
                }
                i += 1;
            }
            terms.push(line[start..i].to_string());
        } else {
            let start = i;
            while i < bytes.len() && bytes[i] != b' ' {
                i += 1;
            }
            terms.push(line[start..i].to_string());
        }
    }
    if terms.len() == 3 {
        Some(Triple {
            subject: terms[0].clone(),
            predicate: terms[1].clone(),
            object: terms[2].clone(),
        })
    } else {
        None
    }
}

// ------------------------------------------------------- graph phext layout
//
// A graph phext for one upstream repo:
//   book (dim 6) = layer: 1 manifest, 2 filetree, 3 blob/AST,
//                  4 LSP, 5 aggregate, 6 commit/branch/tag, 7 dep
//   chapter.section.scroll (dims 7..9) = subject ordinal, assigned
//                  in first-seen order within the layer.
// A subject scroll reads:
//   SUBJECT <iri>
//   <predicate> <object>
//   ...
// One subject, one scroll, one address — the phext form of a
// content-addressed shard, without the shard file or the repo.

fn ingest(nq_text: &str, layer: usize, base: &str) -> String {
    // subjects already in the base phext under this layer keep their
    // coordinates; new subjects continue the ordinal sequence.
    let mut scrolls: BTreeMap<Coord, String> = toc(base).into_iter().collect();
    let mut existing: BTreeMap<String, Coord> = BTreeMap::new();
    let mut max_ord: i64 = -1;
    for (coord, scroll) in &scrolls {
        if coord[5] != layer {
            continue;
        }
        if let Some(first) = scroll.lines().next() {
            if let Some(subj) = first.strip_prefix("SUBJECT ") {
                existing.insert(subj.to_string(), *coord);
                let ord = ((coord[6] - 1) * 10000 + (coord[7] - 1) * 100 + (coord[8] - 1)) as i64;
                max_ord = max_ord.max(ord);
            }
        }
    }
    let mut by_subject: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for line in nq_text.lines() {
        if let Some(t) = parse_triple(line) {
            if !by_subject.contains_key(&t.subject) {
                order.push(t.subject.clone());
            }
            by_subject
                .entry(t.subject)
                .or_default()
                .push((t.predicate, t.object));
        }
    }
    let mut next_ord = (max_ord + 1) as usize;
    for subject in &order {
        let coord = if let Some(c) = existing.get(subject) {
            *c
        } else {
            let m = next_ord;
            next_ord += 1;
            [
                1, 1, 1, // library.shelf.series — the graph corpus
                1, 1, layer, // collection.volume.book — book = layer
                m / 10000 + 1,
                (m / 100) % 100 + 1,
                m % 100 + 1,
            ]
        };
        let mut text = format!("SUBJECT {}\n", subject);
        // when extending a subject that already has a scroll, keep
        // its existing lines and append the new ones
        if existing.contains_key(subject) {
            if let Some(old) = scrolls.get(&coord) {
                text = old.clone();
                if !text.ends_with('\n') {
                    text.push('\n');
                }
            }
        }
        for (p, o) in &by_subject[subject] {
            text.push_str(&format!("{} {}\n", p, o));
        }
        scrolls.insert(coord, text);
    }
    build(&scrolls)
}

/// Read every triple stored in a graph phext.
fn read_triples(text: &str) -> Vec<Triple> {
    let mut out = Vec::new();
    for (_coord, scroll) in toc(text) {
        let mut lines = scroll.lines();
        let subject = match lines.next() {
            Some(l) if l.starts_with("SUBJECT ") => l["SUBJECT ".len()..].to_string(),
            _ => continue,
        };
        for line in lines {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            // predicate is the first term; object is the rest
            if let Some(t) = parse_triple(&format!("{} {}", subject, line)) {
                out.push(t);
            } else if let Some(sp) = line.find(' ') {
                out.push(Triple {
                    subject: subject.clone(),
                    predicate: line[..sp].to_string(),
                    object: line[sp + 1..].to_string(),
                });
            }
        }
    }
    out
}

// ---------------------------------------------------------------- commands

fn usage() -> ! {
    eprintln!(
        "repolex — one repo for the whole repolex-forx workload\n\n\
         USAGE:\n\
         \trepolex convert <forx-repo-name | path> [out.phext]  (one command: clone + ingest all layers + verify)\n\
         \trepolex serve <file.phext> [port]  (host the whole graph over HTTP: /select /toc /query)\n\
         \trepolex ingest <in.nq> <out.phext> [layer]\n\
         \trepolex query  <file.phext> [subject] [predicate] [object]\n\
         \trepolex export <file.phext>\n\
         \trepolex fetch  <file.phext> <coord>\n\
         \trepolex toc    <file.phext>\n\n\
         query terms are exact matches; '-' or omitted means any."
    );
    exit(2)
}

fn read_file(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("cannot read {}: {}", path, e);
        exit(1)
    })
}

/// All `.nq.gz` shards under a directory (non-recursive), sorted.
fn shards(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.to_string_lossy().ends_with(".nq.gz") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Decompress one shard with the system gzip (no crate dependency).
fn gunzip(path: &Path) -> String {
    let output = std::process::Command::new("gzip")
        .args(["-dc", &path.to_string_lossy()])
        .output()
        .expect("gzip failed to start");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// One-command project setup: take a repolex-forx repo (a name like
/// `psf--requests`, cloned shallow from the org, or a local path) and
/// produce its verified graph phext — every layer, one file.
fn convert(target: &str, out_arg: Option<&String>) -> Result<(), String> {
    let (name, dir) = if Path::new(target).is_dir() {
        let n = Path::new(target)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| target.to_string());
        (n, PathBuf::from(target))
    } else {
        let dir = PathBuf::from(format!("/tmp/repolex-convert/{}", target));
        if !dir.is_dir() {
            fs::create_dir_all(dir.parent().unwrap()).map_err(|e| e.to_string())?;
            let url = format!("git@github.com:repolex-forx/{}.git", target);
            println!("cloning {} (shallow) ...", url);
            let st = std::process::Command::new("git")
                .args(["clone", "--quiet", "--depth", "1", &url, &dir.to_string_lossy()])
                .status()
                .map_err(|e| e.to_string())?;
            if !st.success() {
                return Err(format!("git clone failed for {}", url));
            }
        }
        (target.to_string(), dir)
    };
    let out = out_arg
        .cloned()
        .unwrap_or_else(|| format!("graphs/{}.phext", name));
    if let Some(parent) = Path::new(&out).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    // (layer label, book, shard dirs) — the repolex aggregate is a
    // derived union of AST+LSP+dataflow, so it is not ingested.
    let layers: Vec<(&str, usize, Vec<PathBuf>)> = vec![
        ("filetree", 2, vec![dir.join("filetree")]),
        ("blob", 3, vec![dir.join("blob")]),
        ("lsp", 4, vec![dir.join("aggregate/lsp")]),
        ("ast", 5, vec![dir.join("aggregate/ast")]),
        (
            "meta",
            6,
            vec![dir.join("commit"), dir.join("branch"), dir.join("tag")],
        ),
        ("dep", 7, vec![dir.join("dep")]),
    ];
    let _ = fs::remove_file(&out);
    let mut total: usize = 0;
    for (label, book, dirs) in &layers {
        let files: Vec<PathBuf> = dirs.iter().flat_map(|d| shards(d)).collect();
        if files.is_empty() {
            println!("  layer {} (book {}): no shards", label, book);
            continue;
        }
        let mut layer_triples = 0usize;
        for f in &files {
            let text = gunzip(f);
            layer_triples += text.lines().filter(|l| parse_triple(l).is_some()).count();
            let base = fs::read_to_string(&out).unwrap_or_default();
            let phext = ingest(&text, *book, &base);
            fs::write(&out, &phext).map_err(|e| e.to_string())?;
        }
        println!(
            "  layer {} (book {}): {} shards, {} triples",
            label,
            book,
            files.len(),
            layer_triples
        );
        total += layer_triples;
    }
    if total == 0 {
        return Err("0 triples in every layer — not a repolex-forx repo?".into());
    }
    let written = fs::read_to_string(&out).map_err(|e| e.to_string())?;
    let exported = read_triples(&written).len();
    println!("{}: {} triples -> {} ({} bytes)", name, total, out, written.len());
    if exported == total {
        println!("verified: export count == source count ({})", exported);
        Ok(())
    } else {
        Err(format!("FIDELITY FAILURE: {} in, {} out", total, exported))
    }
}

/// Minimal percent-decoding for query strings.
fn urldecode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                let h = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
                if let Ok(v) = u8::from_str_radix(h, 16) {
                    out.push(v);
                    i += 3;
                } else {
                    out.push(b[i]);
                    i += 1;
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Host a graph phext over HTTP: the whole file, every scroll.
///   GET /                 index + endpoints
///   GET /select?c=<coord> one scroll
///   GET /toc              every coordinate, one per line
///   GET /query?s=&p=&o=   pattern query ('-' or empty = any)
fn serve(path: &str, port: u16) -> Result<(), String> {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let path = path.to_string();
    let scroll_count = toc(&text).len();
    let listener = TcpListener::bind(("0.0.0.0", port)).map_err(|e| e.to_string())?;
    println!(
        "repolex serve: {} ({} scrolls) on http://0.0.0.0:{}",
        path, scroll_count, port
    );
    for stream in listener.incoming() {
        let stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let text = text.clone();
        let path = path.clone();
        std::thread::spawn(move || {
            let mut writer = stream.try_clone().unwrap();
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() {
                return;
            }
            // drain headers
            let mut h = String::new();
            loop {
                h.clear();
                match reader.read_line(&mut h) {
                    Ok(0) => break,
                    Ok(_) if h == "\r\n" || h == "\n" => break,
                    Ok(_) => {}
                    Err(_) => break,
                }
            }
            let mut parts = line.split_whitespace();
            let _method = parts.next().unwrap_or("");
            let target = parts.next().unwrap_or("/").to_string();
            let (route, qs) = match target.split_once('?') {
                Some((r, q)) => (r.to_string(), q.to_string()),
                None => (target.clone(), String::new()),
            };
            let param = |k: &str| -> Option<String> {
                for pair in qs.split('&') {
                    if let Some((kk, vv)) = pair.split_once('=') {
                        if kk == k {
                            return Some(urldecode(vv));
                        }
                    }
                }
                None
            };
            let (status, ctype, body) = match route.as_str() {
                "/" => (
                    "200 OK",
                    "text/html",
                    format!(
                        "<!doctype html><meta charset=utf-8><title>repolex serve</title><body style='background:#111;color:#ddd;font-family:monospace'><h1>{}</h1><p>{} scrolls</p><ul><li>GET /select?c=1.1.1/1.1.1/1.1.1</li><li>GET /toc</li><li>GET /query?s=-&p=-&o=-</li></ul></body>",
                        path, scroll_count
                    ),
                ),
                "/select" => {
                    let c = param("c").unwrap_or_default();
                    match parse_coord(&c).and_then(|coord| {
                        toc(&text).into_iter().find(|(cc, _)| *cc == coord).map(|(_, s)| s)
                    }) {
                        Some(s) => ("200 OK", "text/plain", s),
                        None => ("404 Not Found", "text/plain", format!("no scroll at {}", c)),
                    }
                }
                "/toc" => {
                    let mut out = String::new();
                    for (coord, _) in toc(&text) {
                        out.push_str(&fmt_coord(&coord));
                        out.push('\n');
                    }
                    ("200 OK", "text/plain", out)
                }
                "/query" => {
                    let f = |k: &str| param(k).filter(|v| !v.is_empty() && v != "-");
                    let (s, p, o) = (f("s"), f("p"), f("o"));
                    let mut out = String::new();
                    for t in read_triples(&text) {
                        if s.as_deref().map_or(true, |v| t.subject == v)
                            && p.as_deref().map_or(true, |v| t.predicate == v)
                            && o.as_deref().map_or(true, |v| t.object == v)
                        {
                            out.push_str(&format!("{} {} {} .\n", t.subject, t.predicate, t.object));
                        }
                    }
                    ("200 OK", "text/plain", out)
                }
                _ => ("404 Not Found", "text/plain", "not found".to_string()),
            };
            let resp = format!(
                "HTTP/1.1 {}\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                status,
                ctype,
                body.len(),
                body
            );
            let _ = writer.write_all(resp.as_bytes());
            let _ = writer.flush();
        });
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
    }
    match args[1].as_str() {
        "convert" => {
            if args.len() < 3 {
                usage();
            }
            if let Err(e) = convert(&args[2], args.get(3)) {
                eprintln!("convert: {}", e);
                exit(1);
            }
        }
        "serve" => {
            if args.len() < 3 {
                usage();
            }
            let port: u16 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(19002);
            if let Err(e) = serve(&args[2], port) {
                eprintln!("serve: {}", e);
                exit(1);
            }
        }
        "ingest" => {
            if args.len() < 4 {
                usage();
            }
            let layer: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(3);
            let nq = read_file(&args[2]);
            let n_in = nq.lines().filter(|l| parse_triple(l).is_some()).count();
            if n_in == 0 {
                eprintln!(
                    "error: 0 triples parsed from {} — refusing to write an empty graph (check the input path; a failed gunzip upstream of the pipe is the usual cause)",
                    args[2]
                );
                std::process::exit(1);
            }
            // extend in place: if the output phext already exists,
            // the new layer/subjects are added to it
            let base = fs::read_to_string(&args[3]).unwrap_or_default();
            let phext = ingest(&nq, layer, &base);
            let subjects = toc(&phext).len();
            fs::write(&args[3], &phext).unwrap_or_else(|e| {
                eprintln!("cannot write {}: {}", args[3], e);
                exit(1)
            });
            println!(
                "ingested {} triples, {} subjects -> {} ({} bytes)",
                n_in,
                subjects,
                args[3],
                phext.len()
            );
        }
        "query" => {
            if args.len() < 3 {
                usage();
            }
            let text = read_file(&args[2]);
            let pat: Vec<Option<String>> = (0..3)
                .map(|i| args.get(3 + i).filter(|s| *s != "-").cloned())
                .collect();
            let mut n = 0;
            for t in read_triples(&text) {
                if pat[0].as_deref().map_or(true, |p| p == t.subject)
                    && pat[1].as_deref().map_or(true, |p| p == t.predicate)
                    && pat[2].as_deref().map_or(true, |p| p == t.object)
                {
                    println!("{} {} {} .", t.subject, t.predicate, t.object);
                    n += 1;
                }
            }
            eprintln!("({} triples)", n);
        }
        "export" => {
            if args.len() < 3 {
                usage();
            }
            let text = read_file(&args[2]);
            for t in read_triples(&text) {
                println!("{} {} {} .", t.subject, t.predicate, t.object);
            }
        }
        "fetch" => {
            if args.len() < 4 {
                usage();
            }
            let text = read_file(&args[2]);
            let coord = parse_coord(&args[3]).unwrap_or_else(|| {
                eprintln!("bad coordinate: {}", args[3]);
                exit(1)
            });
            print!("{}", fetch(&text, &coord));
        }
        "toc" => {
            if args.len() < 3 {
                usage();
            }
            let text = read_file(&args[2]);
            for (coord, scroll) in toc(&text) {
                let title = scroll.lines().next().unwrap_or("");
                println!("{}\t{}", fmt_coord(&coord), title);
            }
        }
        _ => usage(),
    }
}
