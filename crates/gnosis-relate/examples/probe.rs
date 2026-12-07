//! Diagnostic probe for the BM25 timing anomaly. Run manually:
//!
//!     cargo run --manifest-path crates/gnosis-relate/Cargo.toml --release --example probe -- 2000

use std::collections::BTreeMap;
use std::time::Instant;

use relate::Value;

const DIM: usize = 16;

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(2000);
    let db = relate::Database::open(":memory:").expect("open");
    let mut c = db.connect().expect("connect");
    c.query("CREATE CONSTRAINT node_key FOR (n:N) REQUIRE n.key IS UNIQUE")
        .expect("constraint");
    c.query("CREATE FULLTEXT INDEX node_text FOR (n:N) ON EACH [n.text]")
        .expect("fts");

    let mut rows = Vec::new();
    for i in 0..n {
        let mut m = BTreeMap::new();
        m.insert("key".to_string(), Value::String(format!("d/n{i}").into()));
        m.insert("nid".to_string(), Value::String(format!("n{i}").into()));
        m.insert(
            "text".to_string(),
            Value::String(
                format!(
                    "document {i} covers topic{} with the rare token term{i} and filler words",
                    i % 100
                )
                .into(),
            ),
        );
        rows.push(Value::Map(m.into()));
    }
    c.query_with_params(
        "UNWIND $rows AS r CREATE (n:N {key: r.key, wiki_id: 'w', doc_id: 'd', \
         node_id: r.nid, text: r.text})",
        BTreeMap::from([("rows".to_string(), Value::List(rows.into()))]),
    )
    .expect("seed");

    let mut cs = Vec::new();
    for _ in 0..50 {
        let t0 = Instant::now();
        let _c = db.connect().expect("connect");
        cs.push(t0.elapsed());
    }
    cs.sort();
    println!("\nN = {n}");
    println!("connect() median {:?}", cs[25]);
    for (name, q) in [
        (
            "rare term (1 hit)",
            "MATCH (n:N) SEARCH n IN (FULLTEXT INDEX node_text FOR 'term42' LIMIT 10) SCORE AS score RETURN n.node_id, score",
        ),
        (
            "common term (all hits)",
            "MATCH (n:N) SEARCH n IN (FULLTEXT INDEX node_text FOR 'document' LIMIT 10) SCORE AS score RETURN n.node_id, score",
        ),
        (
            "rare + outer WHERE",
            "MATCH (n:N) SEARCH n IN (FULLTEXT INDEX node_text FOR 'term42' LIMIT 10) SCORE AS score WHERE n.wiki_id = 'w' RETURN n.node_id, score",
        ),
        (
            "procedure form",
            "CALL db.index.fulltext.queryNodes('node_text', 'term42') YIELD node, score RETURN node.node_id, score",
        ),
        ("label scan count", "MATCH (n:N) RETURN count(n) AS c"),
    ] {
        let mut samples = Vec::new();
        for i in 0..20 {
            let t0 = Instant::now();
            let r = c.query_with_params(q, BTreeMap::new());
            samples.push(t0.elapsed());
            if i == 0 {
                match &r {
                    Ok(r) => println!("\n{name}: rows={:?}", r.rows.len()),
                    Err(e) => println!("\n{name}: ERROR {e}"),
                }
            }
        }
        samples.sort();
        println!("{name:<24} median {:?}", samples[10]);
    }

    for show in [
        "SHOW INDEXES YIELD name, type, state",
        "SHOW INDEXES YIELD *",
    ] {
        match c.query(show) {
            Ok(r) => println!("\n{show}\n{:?}", r.rows),
            Err(e) => println!("\n{show}\nERROR {e}"),
        }
    }

    let q = "MATCH (n:N) SEARCH n IN (FULLTEXT INDEX node_text FOR 'term42' LIMIT 10) SCORE AS score RETURN n.node_id, score";
    match c.query(&format!("EXPLAIN {q}")) {
        Ok(r) => println!("\nplan: {:#?}", r.plan),
        Err(e) => println!("explain error: {e}"),
    }
}
