use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const VERSION: &str = "0.0.1";
const HOST: &str = "127.0.0.1";

fn main() {
    let port: u16 = env::var("QRIA_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(4310);
    let root = project_root();
    let ui_dir = root.join("apps/ui");
    let core_dir = root.join("packages/core");
    let home = env::var("HOME").unwrap_or_default();
    let runtime_dir = PathBuf::from(&home).join("Library/Application Support/Qria");
    let cache_dir = PathBuf::from(&home).join("Library/Caches/Qria");
    let _ = fs::create_dir_all(&runtime_dir);
    let _ = fs::create_dir_all(&cache_dir);

    let agents_json = fs::read_to_string(core_dir.join("agents.json")).unwrap_or_else(|_| "[]".into());
    let model = load_model(&core_dir);
    let presence = load_presence(&agents_json);
    let started = now_secs();
    let pid = std::process::id();
    write_runtime(&runtime_dir, &port, pid, &model, &presence);
    log_line(&cache_dir, &format!("broker start pid={pid} port={port}"));

    let listener = TcpListener::bind(format!("{HOST}:{port}")).expect("bind failed");
    println!("Qria v{VERSION} listening on http://{HOST}:{port}");

    for stream in listener.incoming() {
        match stream {
            Ok(mut s) => {
                let ui = ui_dir.clone();
                let model = model.clone();
                let presence = presence.clone();
                let cache = cache_dir.clone();
                thread::spawn(move || {
                    if let Err(e) = handle(&mut s, &ui, &model, &presence, started, pid, port) {
                        let _ = log_line(&cache, &format!("err: {e}"));
                    }
                });
            }
            Err(e) => { let _ = log_line(&cache_dir, &format!("accept err: {e}")); }
        }
    }
}

fn handle(stream: &mut TcpStream, ui_dir: &Path, model: &str, presence: &str, started: u64, pid: u32, port: u16) -> std::io::Result<()> {
    let mut buf = [0u8; 8192];
    let n = stream.read(&mut buf)?;
    if n == 0 { return Ok(()); }
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut parts = req.lines().next().unwrap_or("").split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    if method != "GET" { return respond(stream, 405, "text/plain; charset=utf-8", b"Method not allowed"); }

    match path {
        "/api/status" => {
            let uptime = now_secs().saturating_sub(started);
            let body = format!("{{\"ok\":true,\"name\":\"qria\",\"version\":\"{VERSION}\",\"pid\":{pid},\"host\":\"{HOST}\",\"port\":{port},\"uptimeSec\":{uptime}}}");
            respond(stream, 200, "application/json; charset=utf-8", body.as_bytes())
        }
        "/api/model" => respond(stream, 200, "application/json; charset=utf-8", model.as_bytes()),
        "/api/presence" => respond(stream, 200, "application/json; charset=utf-8", presence.as_bytes()),
        _ => serve_static(stream, ui_dir, path),
    }
}

fn serve_static(stream: &mut TcpStream, ui_dir: &Path, req_path: &str) -> std::io::Result<()> {
    let clean = req_path.split('?').next().unwrap_or("/");
    let rel = if clean == "/" { "index.html" } else { clean.trim_start_matches('/') };
    if rel.contains("..") { return respond(stream, 403, "text/plain", b"Forbidden"); }
    let file = ui_dir.join(rel);
    let canon_ui = ui_dir.canonicalize().unwrap_or_else(|_| ui_dir.to_path_buf());
    let canon_file = match file.canonicalize() { Ok(p) => p, Err(_) => return respond(stream, 404, "text/plain; charset=utf-8", b"Not found") };
    if !canon_file.starts_with(&canon_ui) { return respond(stream, 403, "text/plain", b"Forbidden"); }
    let body = fs::read(&canon_file)?;
    let ct = content_type(&canon_file);
    respond(stream, 200, ct, &body)
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &[u8]) -> std::io::Result<()> {
    let reason = match status { 200 => "OK", 403 => "Forbidden", 404 => "Not Found", 405 => "Method Not Allowed", _ => "OK" };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        _ => "application/octet-stream",
    }
}

fn load_model(core_dir: &Path) -> String {
    let realms = fs::read_to_string(core_dir.join("realms.json")).unwrap_or_else(|_| "[]".into());
    let agents = fs::read_to_string(core_dir.join("agents.json")).unwrap_or_else(|_| "[]".into());
    let rooms = fs::read_to_string(core_dir.join("rooms.json")).unwrap_or_else(|_| "[]".into());
    let states = fs::read_to_string(core_dir.join("states.json")).unwrap_or_else(|_| "{}".into());
    format!("{{\"realms\":{realms},\"agents\":{agents},\"rooms\":{rooms},\"states\":{states}}}")
}

fn extract_ids(json: &str) -> Vec<String> {
    // Extrae valores de "id": "..." de forma simple (sin deps). Suficiente para JSON controlado.
    let mut ids: Vec<String> = Vec::new();
    let mut rest = json;
    while let Some(pos) = rest.find("\"id\"") {
        let after_key = &rest[pos + 4..];
        // saltar espacios y ':'
        let after_colon = after_key.trim_start().strip_prefix(':').unwrap_or("");
        let after_space = after_colon.trim_start();
        if let Some(after_quote) = after_space.strip_prefix('"') {
            if let Some(end) = after_quote.find('"') {
                let id = after_quote[..end].to_string();
                if !id.is_empty() && !ids.iter().any(|x| x == &id) {
                    ids.push(id);
                }
                rest = &after_quote[end + 1..];
                continue;
            }
        }
        rest = after_key;
    }
    ids
}

fn load_presence(agents_json: &str) -> String {
    // Presencia inicial desde la lista real de agentes. Sin fingir estados.
    let since = now_iso();
    let mut entries: Vec<String> = Vec::new();
    entries.push(format!(
        "\"maxasum\":{{\"agentId\":\"maxasum\",\"state\":\"disponible\",\"since\":\"{since}\",\"source\":\"local\"}}"
    ));
    for id in extract_ids(agents_json) {
        entries.push(format!(
            "\"{id}\":{{\"agentId\":\"{id}\",\"state\":\"desconocido\",\"since\":\"{since}\",\"source\":\"seed\"}}"
        ));
    }
    format!("{{{}}}", entries.join(","))
}

fn write_runtime(runtime_dir: &Path, port: &u16, pid: u32, model: &str, presence: &str) {
    let state = format!("{{\"version\":\"{VERSION}\",\"host\":\"{HOST}\",\"port\":{port},\"pid\":{pid},\"updatedAt\":\"{}\",\"presence\":{presence},\"model\":{model}}}", now_iso());
    let _ = fs::write(runtime_dir.join("state.json"), state);
    let _ = fs::write(runtime_dir.join("broker.pid"), pid.to_string());
}

fn log_line(cache_dir: &Path, msg: &str) {
    let _ = fs::create_dir_all(cache_dir);
    let line = format!("[{}] {msg}\n", now_iso());
    let path = cache_dir.join("qria.log");
    use std::fs::OpenOptions;
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn now_secs() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }
fn now_iso() -> String {
    // ISO simple sin deps (UTC)
    let secs = now_secs();
    let days = secs / 86400;
    let time = secs % 86400;
    let (y, m, d) = days_to_date(days as i64);
    let hh = time / 3600;
    let mm = (time % 3600) / 60;
    let ss = time % 60;
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}
fn days_to_date(days_since_epoch: i64) -> (i64, i64, i64) {
    // civil_from_days (Howard Hinnant)
    let z = days_since_epoch + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe/1460 + doe/36524 - doe/146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365*yoe + yoe/4 - yoe/100);
    let mp = (5*doy + 2)/153;
    let d = doy - (153*mp + 2)/5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m, d)
}

fn project_root() -> PathBuf {
    // bin is at target/... or apps/broker/src via cargo run; use CARGO_MANIFEST_DIR at compile time fallback to cwd
    if let Ok(dir) = env::var("QRIA_ROOT") { return PathBuf::from(dir); }
    // when running via cargo from project root
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("apps/ui").exists() { return cwd; }
    // fallback: relative to executable
    if let Ok(exe) = env::current_exe() {
        if let Some(p) = exe.parent() {
            // target/debug/...
            let candidate = p.join("../../..");
            if candidate.join("apps/ui").exists() { return candidate.canonicalize().unwrap_or(candidate); }
        }
    }
    cwd
}
