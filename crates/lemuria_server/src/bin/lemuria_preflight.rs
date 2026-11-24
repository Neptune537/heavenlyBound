//! Pure-Rust HeavenlyBound Release Preflight & Headless Chrome CDP Verifier.
//!
//! Replaces `scripts/release_preflight.py` and `scripts/capture_atlantis_route.py` with
//! zero Python or Node runtime dependencies.

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio_tungstenite::{connect_async, tungstenite::Message as TMsg};

fn bytes_to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn sha256_file(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let data = fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&data);
    Ok(bytes_to_hex(&hasher.finalize()))
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    fn val(b: u8) -> Option<u32> {
        match b {
            b'A'..=b'Z' => Some((b - b'A') as u32),
            b'a'..=b'z' => Some((b - b'a' + 26) as u32),
            b'0'..=b'9' => Some((b - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 {
        return Err("Invalid base64 length".into());
    }
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks_exact(4) {
        let a = val(chunk[0]).ok_or("Invalid base64 byte")?;
        let b = val(chunk[1]).ok_or("Invalid base64 byte")?;
        let pad2 = chunk[2] == b'=';
        let pad3 = chunk[3] == b'=';
        let c = if pad2 {
            0
        } else {
            val(chunk[2]).ok_or("Invalid base64 byte")?
        };
        let d = if pad3 {
            0
        } else {
            val(chunk[3]).ok_or("Invalid base64 byte")?
        };
        let triple = (a << 18) | (b << 12) | (c << 6) | d;
        out.push(((triple >> 16) & 0xff) as u8);
        if !pad2 {
            out.push(((triple >> 8) & 0xff) as u8);
        }
        if !pad3 {
            out.push((triple & 0xff) as u8);
        }
    }
    Ok(out)
}

fn has_flutter_or_dart_artifacts(
    root: &Path,
) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
    fn walk(dir: &Path) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let name_s = name.to_string_lossy();
            if name_s == "target" || name_s == ".git" || name_s == "node_modules" {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                if name_s == "stage2_flutter_pwa" {
                    return Ok(Some(path));
                }
                if let Some(found) = walk(&path)? {
                    return Ok(Some(found));
                }
            } else if name_s == "pubspec.yaml" || name_s.ends_with(".dart") {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }
    walk(root)
}

fn find_chrome_binary() -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        for name in [
            "google-chrome",
            "google-chrome-stable",
            "chromium",
            "chromium-browser",
        ] {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

struct ChromeGuard {
    child: Child,
    profile_dir: PathBuf,
}

impl Drop for ChromeGuard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.profile_dir);
    }
}

async fn run_cdp_capture(
    url: &str,
    screenshot_out: &Path,
    clip_seconds: Option<u32>,
    land: bool,
) -> Result<(bool, String), Box<dyn std::error::Error>> {
    let chrome = find_chrome_binary().ok_or("No Chrome/Chromium binary found on PATH")?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let profile_dir =
        std::env::temp_dir().join(format!("lemuria_cdp_{}_{nonce}", std::process::id()));
    fs::create_dir_all(&profile_dir)?;

    let child = Command::new(&chrome)
        .args([
            "--headless=new",
            "--no-sandbox",
            "--disable-dev-shm-usage",
            "--use-gl=angle",
            "--use-angle=swiftshader",
            "--enable-unsafe-swiftshader",
            "--ignore-gpu-blocklist",
            "--remote-debugging-port=0",
            "--window-size=1280,800",
        ])
        .arg(format!("--user-data-dir={}", profile_dir.display()))
        .arg("about:blank")
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()?;

    let mut guard = ChromeGuard { child, profile_dir };
    let port_file = guard.profile_dir.join("DevToolsActivePort");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()?;
    let mut ws_url = None;
    for _ in 0..40 {
        if let Some(status) = guard.child.try_wait()? {
            return Err(format!("Chrome exited before capture ({status})").into());
        }
        if let Ok(port_file) = fs::read_to_string(&port_file) {
            if let Some(port) = port_file
                .lines()
                .next()
                .and_then(|line| line.parse::<u16>().ok())
            {
                let response = client
                    .get(format!("http://127.0.0.1:{port}/json/list"))
                    .send()
                    .await?;
                let targets: Vec<Value> = serde_json::from_slice(&response.bytes().await?)?;
                ws_url = targets
                    .iter()
                    .find(|target| target["type"] == "page")
                    .and_then(|target| target["webSocketDebuggerUrl"].as_str())
                    .map(str::to_owned);
                if ws_url.is_some() {
                    break;
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    let ws_url = ws_url.ok_or("Chrome CDP DevTools endpoint did not become ready")?;

    let (ws_stream, _) = connect_async(&ws_url).await?;
    let (mut ws_tx, mut ws_rx) = ws_stream.split();
    let mut next_id: u64 = 1;
    let mut exceptions: Vec<String> = Vec::new();

    async fn cdp_call<S, R>(
        ws_tx: &mut S,
        ws_rx: &mut R,
        next_id: &mut u64,
        exceptions: &mut Vec<String>,
        method: &str,
        params: Value,
    ) -> Result<Value, Box<dyn std::error::Error>>
    where
        S: futures_util::Sink<TMsg, Error = tokio_tungstenite::tungstenite::Error> + Unpin,
        R: futures_util::Stream<Item = Result<TMsg, tokio_tungstenite::tungstenite::Error>> + Unpin,
    {
        let id = *next_id;
        *next_id += 1;
        let payload = json!({ "id": id, "method": method, "params": params });
        ws_tx.send(TMsg::Text(payload.to_string())).await?;
        loop {
            let msg = tokio::time::timeout(Duration::from_secs(15), ws_rx.next())
                .await?
                .ok_or("CDP socket closed")??;
            if let TMsg::Text(txt) = msg {
                let v: Value = serde_json::from_str(&txt)?;
                if v.get("method").and_then(Value::as_str) == Some("Runtime.exceptionThrown") {
                    let text = v["params"]["exceptionDetails"]["exception"]["description"]
                        .as_str()
                        .or_else(|| v["params"]["exceptionDetails"]["text"].as_str())
                        .unwrap_or("Runtime exception")
                        .to_string();
                    exceptions.push(text);
                }
                if v.get("id").and_then(Value::as_u64) == Some(id) {
                    if let Some(err) = v.get("error") {
                        return Err(format!("CDP {method} error: {err}").into());
                    }
                    return Ok(v["result"].clone());
                }
            }
        }
    }

    cdp_call(
        &mut ws_tx,
        &mut ws_rx,
        &mut next_id,
        &mut exceptions,
        "Page.enable",
        json!({}),
    )
    .await?;
    cdp_call(
        &mut ws_tx,
        &mut ws_rx,
        &mut next_id,
        &mut exceptions,
        "Runtime.enable",
        json!({}),
    )
    .await?;
    cdp_call(
        &mut ws_tx,
        &mut ws_rx,
        &mut next_id,
        &mut exceptions,
        "Page.navigate",
        json!({ "url": url }),
    )
    .await?;

    let mut ready_summary = String::new();
    let mut loaded = false;
    for _ in 0..40 {
        let res = cdp_call(
            &mut ws_tx,
            &mut ws_rx,
            &mut next_id,
            &mut exceptions,
            "Runtime.evaluate",
            json!({
                "expression": "(() => { const c = document.getElementById('nautilus-viewport'); return JSON.stringify({ ready: document.readyState, title: document.title, hasCanvas: Boolean(c), w: c?.width || 0, h: c?.height || 0 }); })()",
                "returnByValue": true
            }),
        )
        .await?;
        if let Some(s) = res["result"]["value"].as_str() {
            if let Ok(info) = serde_json::from_str::<Value>(s) {
                if info["ready"] == "complete"
                    && info["hasCanvas"] == Value::Bool(true)
                    && info["w"].as_u64().unwrap_or(0) >= 640
                    && info["h"].as_u64().unwrap_or(0) >= 400
                {
                    ready_summary = s.to_string();
                    loaded = true;
                    break;
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }

    tokio::time::sleep(Duration::from_millis(1800)).await;
    let shot = cdp_call(
        &mut ws_tx,
        &mut ws_rx,
        &mut next_id,
        &mut exceptions,
        "Page.captureScreenshot",
        json!({ "format": "png" }),
    )
    .await?;
    let b64 = shot["data"].as_str().ok_or("Missing screenshot data")?;
    let png = decode_base64(b64)?;
    if let Some(parent) = screenshot_out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(screenshot_out, &png)?;
    if land && loaded && exceptions.is_empty() {
        let document = cdp_call(
            &mut ws_tx,
            &mut ws_rx,
            &mut next_id,
            &mut exceptions,
            "DOM.getDocument",
            json!({}),
        )
        .await?;
        let entry = cdp_call(
            &mut ws_tx,
            &mut ws_rx,
            &mut next_id,
            &mut exceptions,
            "DOM.querySelector",
            json!({ "nodeId": document["root"]["nodeId"], "selector": "#enter-atlantis" }),
        )
        .await?;
        let model = cdp_call(
            &mut ws_tx,
            &mut ws_rx,
            &mut next_id,
            &mut exceptions,
            "DOM.getBoxModel",
            entry,
        )
        .await?;
        let quad = model["model"]["border"]
            .as_array()
            .filter(|points| points.len() == 8)
            .ok_or("Land at Atlantis button is unavailable")?;
        let x = (quad[0].as_f64().ok_or("Missing button x")?
            + quad[4].as_f64().ok_or("Missing button x")?)
            / 2.0;
        let y = (quad[1].as_f64().ok_or("Missing button y")?
            + quad[5].as_f64().ok_or("Missing button y")?)
            / 2.0;
        for event in ["mousePressed", "mouseReleased"] {
            cdp_call(
                &mut ws_tx,
                &mut ws_rx,
                &mut next_id,
                &mut exceptions,
                "Input.dispatchMouseEvent",
                json!({ "type": event, "x": x, "y": y, "button": "left", "clickCount": 1 }),
            )
            .await?;
        }
    }
    let clip_frames =
        if let Some(seconds) = clip_seconds.filter(|_| loaded && exceptions.is_empty()) {
            const FPS: u32 = 8;
            let frame_dir = guard.profile_dir.join("capture-frames");
            fs::create_dir(&frame_dir)?;
            let started = tokio::time::Instant::now();
            for frame in 0..seconds * FPS {
                let at = Duration::from_millis(u64::from(frame) * 1000 / u64::from(FPS));
                tokio::time::sleep_until(started + at).await;
                let shot = cdp_call(
                    &mut ws_tx,
                    &mut ws_rx,
                    &mut next_id,
                    &mut exceptions,
                    "Page.captureScreenshot",
                    json!({ "format": "jpeg", "quality": 82 }),
                )
                .await?;
                let bytes = decode_base64(shot["data"].as_str().ok_or("Missing clip frame data")?)?;
                fs::write(frame_dir.join(format!("frame-{frame:05}.jpg")), bytes)?;
            }
            let elapsed = started
                .elapsed()
                .max(Duration::from_secs(u64::from(seconds)));
            let rate = (f64::from(seconds * FPS) / elapsed.as_secs_f64() * 1000.0).round() as u32;
            Some((frame_dir, rate.max(1)))
        } else {
            None
        };
    if land && loaded && exceptions.is_empty() {
        let document = cdp_call(
            &mut ws_tx,
            &mut ws_rx,
            &mut next_id,
            &mut exceptions,
            "DOM.getDocument",
            json!({}),
        )
        .await?;
        let mut landed = false;
        for _ in 0..120 {
            let result = cdp_call(
                &mut ws_tx, &mut ws_rx, &mut next_id, &mut exceptions, "DOM.querySelector",
                json!({ "nodeId": document["root"]["nodeId"], "selector": "#nautilus-viewport.atlantis-camera" }),
            ).await?;
            if result["nodeId"].as_u64().is_some_and(|id| id != 0) {
                landed = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        if !landed {
            return Err("Atlantis landing did not complete within 30 seconds".into());
        }
        let shot = cdp_call(
            &mut ws_tx,
            &mut ws_rx,
            &mut next_id,
            &mut exceptions,
            "Page.captureScreenshot",
            json!({ "format": "png" }),
        )
        .await?;
        let bytes = decode_base64(shot["data"].as_str().ok_or("Missing landing screenshot")?)?;
        fs::write(screenshot_out.with_file_name("atlantis-ground.png"), bytes)?;
    }
    if let Some((frames, rate)) = clip_frames {
        encode_clip(&frames, rate, &screenshot_out.with_extension("webm"))?;
    }
    let ok = loaded && exceptions.is_empty();
    Ok((
        ok,
        format!(
            "{ready_summary} (png_bytes={}, exceptions={exceptions:?})",
            png.len()
        ),
    ))
}

fn encode_clip(
    frames: &Path,
    rate_millifps: u32,
    output: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let staging = frames.join("capture.webm");
    let status = Command::new("gst-launch-1.0")
        .args(["-q", "multifilesrc"])
        .arg(format!("location={}/frame-%05d.jpg", frames.display()))
        .arg(format!("caps=image/jpeg,framerate={rate_millifps}/1000"))
        .args([
            "!",
            "jpegdec",
            "!",
            "videoconvert",
            "!",
            "vp8enc",
            "deadline=1",
            "!",
            "webmmux",
            "!",
            "filesink",
        ])
        .arg(format!("location={}", staging.display()))
        .status()
        .map_err(|err| format!("Could not start GStreamer (gst-launch-1.0): {err}"))?;
    if !status.success() {
        return Err(format!("GStreamer clip encoding failed ({status})").into());
    }
    fs::copy(staging, output)?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let args: Vec<String> = std::env::args().collect();
    let mut browser = false;
    let mut skip_cargo_test = false;
    let mut output = root.join("docs/art-review/release-preflight.json");
    let mut url = "http://127.0.0.1:8765/?venue=atlantis".to_string();
    let mut explicit_url = false;
    let mut capture_dir = None;
    let mut clip_seconds = None;
    let mut land = false;

    let mut idx = 1;
    while idx < args.len() {
        match args[idx].as_str() {
            "--browser" => browser = true,
            "--land" => land = true,
            "--skip-cargo-test" => skip_cargo_test = true,
            "--output" if idx + 1 < args.len() => {
                idx += 1;
                output = PathBuf::from(&args[idx]);
            }
            "--url" if idx + 1 < args.len() => {
                idx += 1;
                url = args[idx].clone();
                explicit_url = true;
            }
            "--capture-dir" if idx + 1 < args.len() => {
                idx += 1;
                capture_dir = Some(PathBuf::from(&args[idx]));
            }
            "--clip-seconds" if idx + 1 < args.len() => {
                idx += 1;
                let duration = args[idx].parse::<u32>()?;
                if !(1..=30).contains(&duration) {
                    return Err("--clip-seconds must be between 1 and 30".into());
                }
                clip_seconds = Some(duration);
            }
            other => return Err(format!("Unknown argument: {other}").into()),
        }
        idx += 1;
    }

    if let Some(directory) = capture_dir {
        let server = if explicit_url {
            None
        } else {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .map_err(|err| format!("Could not start the local game capture server: {err}"))?;
            url = format!("http://{}/?venue=atlantis", listener.local_addr()?);
            let app = lemuria_server::build_router(lemuria_server::ServerAppState::new(
                root.join("dist"),
            ));
            Some(tokio::spawn(
                async move { axum::serve(listener, app).await },
            ))
        };
        let screenshot = directory.join("heavenlybound.png");
        let capture = run_cdp_capture(&url, &screenshot, clip_seconds, land).await;
        if let Some(server) = server {
            server.abort();
        }
        let (ok, summary) = capture?;
        println!("Screenshot: {}", screenshot.display());
        if !ok {
            return Err(format!("Game page verification failed: {summary}").into());
        }
        if clip_seconds.is_some() {
            println!("Clip: {}", screenshot.with_extension("webm").display());
        }
        if land {
            println!(
                "Ground screenshot: {}",
                directory.join("atlantis-ground.png").display()
            );
        }
        return Ok(());
    }
    if clip_seconds.is_some() || land {
        return Err("--clip-seconds and --land require --capture-dir".into());
    }

    let mut tests_map = serde_json::Map::new();
    let flutter_found = has_flutter_or_dart_artifacts(&root)?;
    tests_map.insert(
        "zero_flutter_invariant".into(),
        json!({ "passed": flutter_found.is_none(), "output": flutter_found.map(|p| p.display().to_string()).unwrap_or_else(|| "Zero Flutter/Dart artifacts".into()) }),
    );

    if !skip_cargo_test {
        let out = Command::new("cargo")
            .args(["test", "--workspace"])
            .current_dir(&root)
            .output()?;
        let combined = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let tail: String = combined
            .chars()
            .rev()
            .take(1200)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        tests_map.insert(
            "cargo_test_workspace".into(),
            json!({ "passed": out.status.success(), "output": tail.trim() }),
        );
    }

    let goose_bin = Path::new("/home/zero/.local/bin/gooselang");
    for script in [
        "goose/heavenlybound_audit.goose",
        "goose/dart_avionics.goose",
    ] {
        let out = Command::new(goose_bin)
            .args(["run", script])
            .current_dir(&root)
            .output()?;
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let passed = out.status.success() && stdout.contains("\"passed\":true");
        tests_map.insert(script.into(), json!({ "passed": passed, "output": stdout }));
    }

    if browser {
        let shot_path = root.join("docs/art-review/atlantis-route-rust-cdp.png");
        let (ok, info) = run_cdp_capture(&url, &shot_path, None, false).await?;
        tests_map.insert(
            "local_browser_route".into(),
            json!({ "passed": ok, "output": info }),
        );
    }

    let avatar_path = root.join("dist/assets/models/originals/owned_humanoid_lod0.glb");
    let client_path = root.join("dist/index.html");
    let wasm_path = root.join("dist/lemuria_leptos_client.wasm");
    let manifest_path = root.join("dist/assets/atlantis-region/manifest.json");
    let avatar_bytes = fs::metadata(&avatar_path)?.len();
    let manifest: Value = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;
    let region_layers = manifest["layers"].as_array().map(|a| a.len()).unwrap_or(0);
    let region_credit = manifest["imagery_credit"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let assets = json!({
        "avatar_bytes": avatar_bytes,
        "avatar_sha256": sha256_file(&avatar_path)?,
        "client_sha256": sha256_file(&client_path)?,
        "simulation_wasm_sha256": sha256_file(&wasm_path)?,
        "region_manifest_sha256": sha256_file(&manifest_path)?,
        "region_layers": region_layers,
        "region_credit": region_credit,
    });
    let checks = json!({
        "avatar_under_10mb": avatar_bytes < 10_000_000,
        "region_has_three_lods": region_layers == 3,
        "region_has_credit": !region_credit.is_empty(),
    });

    let now_s = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let all_checks = checks
        .as_object()
        .unwrap()
        .values()
        .all(|v| v == &Value::Bool(true));
    let all_tests = tests_map.values().all(|v| v["passed"] == Value::Bool(true));
    let report = json!({
        "generated_unix_s": now_s,
        "scope": "pure-rust workspace, goose audits, and optional headless Chrome CDP route",
        "tests": Value::Object(tests_map),
        "assets": assets,
        "checks": checks,
        "pending_acceptance": [
            "Android frame time and memory",
            "Quest 3 frame time and input",
            "real two-account presence/chat",
            "owner Node browser worker and stream",
            "hosted game deployment"
        ]
    });

    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output, serde_json::to_string_pretty(&report)? + "\n")?;
    println!("{}", output.display());
    if all_checks && all_tests {
        println!("Local preflight: passed");
        Ok(())
    } else {
        println!("Local preflight: FAILED");
        std::process::exit(1);
    }
}
