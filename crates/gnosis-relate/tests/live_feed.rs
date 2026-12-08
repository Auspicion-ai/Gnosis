//! Live `GET /changes` subscription over the real host: the retained window is
//! framed on connect, and an entry committed AFTER the subscription opened is
//! delivered without reconnecting (the landed subscription semantics).

use std::process::Stdio;
use std::time::Duration;

use futures::StreamExt;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

fn envelope(method: &str, args: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": method, "args": args}
    })
}

struct Host {
    child: tokio::process::Child,
    addr: String,
    token: String,
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}

async fn spawn_host() -> Host {
    let mut child = Command::new(env!("CARGO_BIN_EXE_gnosis-relate-server"))
        .env("GNOSIS_RELATE_BIND", "127.0.0.1:0")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn the host");
    let stdout = child.stdout.take().expect("host stdout");
    let mut lines = BufReader::new(stdout).lines();
    let mut token = None;
    let mut addr = None;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
    while token.is_none() || addr.is_none() {
        let line = tokio::time::timeout_at(deadline, lines.next_line())
            .await
            .expect("host boot line (timeout)")
            .expect("host stdout closed")
            .expect("host boot line");
        if let Some(t) = line.strip_prefix("gnosis-server: transport token: ") {
            token = Some(t.to_string());
        }
        if let Some(a) = line.strip_prefix("gnosis-relate-server listening on http://") {
            addr = Some(a.to_string());
        }
    }
    Host {
        child,
        addr: addr.expect("listen address"),
        token: token.expect("transport token"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn live_feed_streams_entries_committed_after_connect() {
    let host = spawn_host().await;
    let client = reqwest::Client::new();

    // Subscribe BEFORE the mutations.
    let feed = client
        .get(format!("http://{}/changes", host.addr))
        .bearer_auth(&host.token)
        .send()
        .await
        .expect("open the feed");
    assert_eq!(feed.status(), 200);
    assert_eq!(
        feed.headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("text/event-stream")
    );
    let mut stream = feed.bytes_stream();

    // Commit after the subscription is open.
    let post = |path: &str, body: serde_json::Value| {
        let client = client.clone();
        let url = format!("http://{}{path}", host.addr);
        let token = host.token.clone();
        async move {
            let resp = client
                .post(url)
                .bearer_auth(token)
                .json(&body)
                .send()
                .await
                .expect("post");
            assert_eq!(
                resp.status(),
                200,
                "{}",
                resp.text().await.unwrap_or_default()
            );
        }
    };
    post(
        "/wikis",
        envelope(
            "createWiki",
            serde_json::json!({"caller": "u", "name": "w"}),
        ),
    )
    .await;
    post(
        "/documents",
        envelope(
            "createDocument",
            serde_json::json!({
                "caller": "u", "wikiId": "wiki-0",
                "body": {"title": "L", "tags": null, "author": null}
            }),
        ),
    )
    .await;

    // Collect frames until the live create_document frame arrives.
    let mut buf = String::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while tokio::time::Instant::now() < deadline {
        match tokio::time::timeout(Duration::from_millis(300), stream.next()).await {
            Ok(Some(Ok(bytes))) => {
                buf.push_str(&String::from_utf8_lossy(&bytes));
                if buf.contains("\"kind\":\"create_document\"") {
                    break;
                }
            }
            Ok(Some(Err(e))) => panic!("feed stream error: {e}"),
            Ok(None) => break,
            Err(_) => continue,
        }
    }

    assert!(
        buf.starts_with("event: cursor"),
        "cursor-first frame: {buf:?}"
    );
    assert!(
        buf.contains("\"kind\":\"create_document\""),
        "the entry committed after connect is framed live: {buf:?}"
    );
    assert!(
        buf.contains("\"wikiId\":\"wiki-0\""),
        "wikiId carried: {buf:?}"
    );

    // The frame's exact key order and metadata.
    let data = buf
        .lines()
        .find(|l| l.starts_with("data:") && l.contains("\"kind\":\"create_document\""))
        .map(|l| &l["data: ".len()..])
        .expect("create_document frame");
    let v: serde_json::Value = serde_json::from_str(data).expect("frame json");
    let keys: Vec<&str> = v
        .as_object()
        .expect("object")
        .keys()
        .map(|k| k.as_str())
        .collect();
    for key in [
        "type",
        "cursor",
        "wikiId",
        "kind",
        "nodeIds",
        "edgeIds",
        "timestamp",
    ] {
        assert!(
            data.contains(&format!("\"{key}\"")),
            "missing {key}: {data}"
        );
    }
    assert_eq!(keys.len(), 7, "exact key set: {keys:?}");
    assert!(v["timestamp"]
        .as_str()
        .map(|t| t.contains('T'))
        .unwrap_or(false));
    assert!(v["nodeIds"].is_array() && v["edgeIds"].is_array());
}
