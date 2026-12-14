//! **D-43 — the transport-token handshake is liveness-critical: the token line
//! must be emitted BEFORE the boot's provider work.**
//!
//! The defect's consumer measurement: with a configured and reachable Ollama the
//! boot called `/api/tags`, the width embed and the R-3 two-embed probe **before**
//! printing the token, so a slow provider blocked the handshake entirely (no
//! token in 25 s). The fix moves the hand-over to the top of `main` (generate →
//! construct/validate → write + flush) and leaves the provider probe/measurement,
//! the store open, the boot wiring and the layer's single installation site
//! downstream. These cells assert the property over a spawned binary:
//!
//! * `d43g01` — a **slow provider stub** (a multi-second `/api/tags` delay) cannot
//!   delay the token, and **no embed has been requested** when the token is read;
//! * `d43g02` — a no-provider boot's token is immediate;
//! * `d43g03` — a store-open refusal still emits one stderr diagnostic and exits
//!   non-zero, with the token already emitted (the amended §8.3 consequence).
//!
//! The stub's `/api/tags` delay is the instrument, not a sleep in the test: the
//! boot cannot reach the width embed (let alone R-3's two embeds) until that
//! response lands, so `embeds == 0` at token-read time is deterministic.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";
const TOKEN_HEX_LEN: usize = 64;

// ---------------------------------------------------------------------------
// A provider stub whose `/api/tags` answer is delayed (D-43's slow provider)
// ---------------------------------------------------------------------------

struct SlowStub {
    port: u16,
    stop: Arc<AtomicBool>,
    tags_seen: Arc<AtomicUsize>,
    embeds: Arc<AtomicUsize>,
}

impl SlowStub {
    fn start(tags_delay: Duration, width: usize) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("stub bind");
        let port = listener.local_addr().expect("stub addr").port();
        listener.set_nonblocking(true).expect("stub nonblocking");
        let stop = Arc::new(AtomicBool::new(false));
        let tags_seen = Arc::new(AtomicUsize::new(0));
        let embeds = Arc::new(AtomicUsize::new(0));
        let stop_t = Arc::clone(&stop);
        let tags_t = Arc::clone(&tags_seen);
        let embeds_t = Arc::clone(&embeds);
        std::thread::spawn(move || {
            while !stop_t.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let stop = Arc::clone(&stop_t);
                        let tags = Arc::clone(&tags_t);
                        let embeds = Arc::clone(&embeds_t);
                        std::thread::spawn(move || {
                            let _ = serve(stream, tags_delay, width, stop, tags, embeds);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            port,
            stop,
            tags_seen,
            embeds,
        }
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn tags_seen(&self) -> usize {
        self.tags_seen.load(Ordering::SeqCst)
    }

    fn embeds(&self) -> usize {
        self.embeds.load(Ordering::SeqCst)
    }
}

impl Drop for SlowStub {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

/// Serve one request. `/api/tags` waits out `tags_delay` (interruptibly, so a
/// dropped stub does not leave a sleeping thread behind); `/api/embed` counts
/// itself and answers with a `width`-coordinate vector.
fn serve(
    mut stream: TcpStream,
    tags_delay: Duration,
    width: usize,
    stop: Arc<AtomicBool>,
    tags: Arc<AtomicUsize>,
    embeds: Arc<AtomicUsize>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            return Ok(());
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    let path = String::from_utf8_lossy(&buf)
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .unwrap_or("/")
        .to_string();
    let body = if path.contains("/api/tags") {
        tags.fetch_add(1, Ordering::SeqCst);
        let deadline = Instant::now() + tags_delay;
        while Instant::now() < deadline && !stop.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(10));
        }
        r#"{"models":[{"name":"stub:latest","model":"stub:latest"}]}"#.to_string()
    } else if path.contains("/api/embed") {
        embeds.fetch_add(1, Ordering::SeqCst);
        let coords = vec!["0.0"; width].join(",");
        format!(r#"{{"embedding":[{coords}],"embeddings":[[{coords}]]}}"#)
    } else {
        "{}".to_string()
    };
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    stream.write_all(resp.as_bytes())?;
    stream.flush()
}

// ---------------------------------------------------------------------------
// Spawn + hand-over helpers
// ---------------------------------------------------------------------------

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("bind free port")
        .local_addr()
        .expect("free addr")
        .port()
}

struct Server {
    child: Child,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn_with(port: u16, envs: &[(&str, &str)]) -> Server {
    let mut cmd = Command::new(SERVER_BIN);
    cmd.arg("--port")
        .arg(port.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // A clean provider/store slate: the caller sets only what its cell needs.
    for var in [
        "GNOSIS_SERVER_OLLAMA_URL",
        "GNOSIS_SERVER_OLLAMA_MODEL",
        "GNOSIS_SERVER_OLLAMA_TIMEOUT_MS",
        "GNOSIS_SERVER_STORE_PATH",
    ] {
        cmd.env_remove(var);
    }
    for (k, v) in envs {
        cmd.env(k, v);
    }
    Server {
        child: cmd.spawn().expect("spawn gnosis-server"),
    }
}

/// Read exactly the framed token line, with a wall-clock bound measured from
/// before the spawn. Returns the token and the elapsed time.
fn read_token_within(server: &mut Server, bound: Duration) -> Result<(String, Duration), String> {
    let start = Instant::now();
    let stdout = server.child.stdout.take().expect("stdout piped");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => {
                    let _ = tx.send(Err(
                        "the child closed stdout before the hand-over line".to_string()
                    ));
                    return;
                }
                Ok(_) => {
                    if let Some(token) = line.strip_prefix(FRAME_PREFIX) {
                        let _ = tx.send(Ok(token.trim_end_matches(['\r', '\n']).to_string()));
                        return;
                    }
                }
                Err(e) => {
                    let _ = tx.send(Err(format!("stdout read failed: {e}")));
                    return;
                }
            }
        }
    });
    match rx.recv_timeout(bound) {
        Ok(Ok(token)) => Ok((token, start.elapsed())),
        Ok(Err(e)) => Err(e),
        Err(_) => Err(format!(
            "no transport-token line within {bound:?} (the handshake was blocked)"
        )),
    }
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "d43-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

// ---------------------------------------------------------------------------
// d43g01 — the slow provider cannot block the handshake
// ---------------------------------------------------------------------------

/// The defect instance: a provider whose `/api/tags` takes seconds. The token
/// must arrive within a small bound, and **no embed may have been requested**
/// when it does — the boot's provider work starts only after the token line.
#[tokio::test]
async fn d43g01_slow_provider_does_not_block_the_token() {
    const TAGS_DELAY: Duration = Duration::from_secs(4);
    const TOKEN_BOUND: Duration = Duration::from_secs(2);

    let stub = SlowStub::start(TAGS_DELAY, 4);
    let store = temp_dir("slow-provider");
    let store = store.to_string_lossy().to_string();
    let port = free_port();
    let mut server = spawn_with(
        port,
        &[
            ("GNOSIS_SERVER_STORE_PATH", &store),
            ("GNOSIS_SERVER_OLLAMA_URL", &stub.url()),
            ("GNOSIS_SERVER_OLLAMA_MODEL", "stub:latest"),
            ("GNOSIS_SERVER_OLLAMA_TIMEOUT_MS", "30000"),
        ],
    );

    let (token, elapsed) =
        read_token_within(&mut server, TOKEN_BOUND).unwrap_or_else(|e| panic!("D-43: {e}"));
    assert_eq!(
        token.len(),
        TOKEN_HEX_LEN,
        "§7.2: the hand-over frame carries 64 lower-case hex characters"
    );
    assert!(
        elapsed < TOKEN_BOUND,
        "D-43: the token line must not wait for the provider; measured {elapsed:?} against a \
         {TAGS_DELAY:?} `/api/tags` delay"
    );
    // The provider work is under way (the boot issues `/api/tags` right after the
    // hand-over) but cannot have progressed to an embed: the stub delays that
    // answer for `TAGS_DELAY`, and the token was read well inside it.
    let spin_until = Instant::now() + Duration::from_secs(2);
    while stub.tags_seen() == 0 && Instant::now() < spin_until {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(
        stub.embeds(),
        0,
        "D-43: NO embed may be requested before the token is read — the token line precedes the \
         provider's width measurement and R-3's two-embed probe (tags_seen={}, embeds={})",
        stub.tags_seen(),
        stub.embeds()
    );
    println!(
        "[d43g01] token in {elapsed:?} with `/api/tags` delayed {TAGS_DELAY:?}; \
         tags_seen={} embeds={}",
        stub.tags_seen(),
        stub.embeds()
    );
}

// ---------------------------------------------------------------------------
// d43g02 — the no-provider boot's token is immediate
// ---------------------------------------------------------------------------

#[tokio::test]
async fn d43g02_no_provider_token_is_immediate() {
    const TOKEN_BOUND: Duration = Duration::from_secs(2);
    let port = free_port();
    let mut server = spawn_with(port, &[]);
    let (token, elapsed) =
        read_token_within(&mut server, TOKEN_BOUND).unwrap_or_else(|e| panic!("D-43: {e}"));
    assert_eq!(token.len(), TOKEN_HEX_LEN);
    assert!(
        elapsed < TOKEN_BOUND,
        "D-43: a no-provider boot's token is immediate; measured {elapsed:?}"
    );
    // The boot still serves: `/engine/status` is the exempt readiness gate.
    let base = format!("http://127.0.0.1:{port}");
    let mut ready = false;
    for _ in 0..200 {
        if let Ok(resp) = reqwest::get(format!("{base}/engine/status")).await {
            if resp.status().is_success() {
                ready = true;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(ready, "D-43: the no-provider boot must still serve {base}");
    println!("[d43g02] token in {elapsed:?}; status ready");
}

// ---------------------------------------------------------------------------
// d43g03 — a store-open refusal keeps the token and exits non-zero
// ---------------------------------------------------------------------------

/// The amended §8.3 failure semantics: the hand-over lands first, so a later
/// store refusal prints its one-line diagnostic and exits non-zero, and the
/// consumer discards the already-emitted token.
#[tokio::test]
async fn d43g03_store_refusal_keeps_the_token_and_exits_nonzero() {
    const TOKEN_BOUND: Duration = Duration::from_secs(2);
    let dir = temp_dir("legacy-refusal");
    std::fs::write(dir.join("gnosis-store.json"), b"{}").expect("legacy artifact");
    let store = dir.to_string_lossy().to_string();
    let port = free_port();
    let mut server = spawn_with(port, &[("GNOSIS_SERVER_STORE_PATH", &store)]);

    let (token, _elapsed) = read_token_within(&mut server, TOKEN_BOUND)
        .unwrap_or_else(|e| panic!("D-43: the amended order emits the token first: {e}"));
    assert_eq!(token.len(), TOKEN_HEX_LEN);

    let status = server.child.wait().expect("the child exits on refusal");
    assert!(
        !status.success(),
        "§8.2: a refusing boot exits non-zero, measured {status:?}"
    );
    let mut stderr = String::new();
    server
        .child
        .stderr
        .take()
        .expect("stderr piped")
        .read_to_string(&mut stderr)
        .expect("stderr read");
    assert!(
        stderr.contains("gnosis-server: "),
        "§8.2: the refusal is ONE stderr line on the fixed marker; measured {stderr:?}"
    );
    assert!(
        stderr.contains("refusing"),
        "the legacy-artifact refusal names what it refused; measured {stderr:?}"
    );
    println!(
        "[d43g03] token emitted first; refusal exit {:?}; stderr={:?}",
        status.code(),
        stderr.trim_end()
    );
    let _ = std::fs::remove_dir_all(&dir);
}
