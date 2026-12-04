//! Voice: the Voicebox studio (text to speech, voice cloning). Its engine is Python
//! (PyTorch models), so it runs as its own server on 127.0.0.1:17493 and the Toolbox
//! starts it, checks on it and shows its page. Code: `voice/` in this repo.

use crate::tools::command;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const PORT: u16 = 17493;
pub const RELEASES: &str = "https://github.com/jamiepine/voicebox/releases/latest";

/// Plain HTTP/1.0 to the voice server; None when nothing answers.
fn get(method: &str, path: &str) -> Option<(u16, String)> {
    let mut s = TcpStream::connect_timeout(&([127, 0, 0, 1], PORT).into(), Duration::from_millis(400)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(4))).ok()?;
    write!(s, "{method} {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n").ok()?;
    let mut resp = String::new();
    s.read_to_string(&mut resp).ok()?;
    let code = resp.split_whitespace().nth(1)?.parse().ok()?;
    Some((code, resp.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default()))
}

/// How Voicebox gets started on this computer.
enum Launcher {
    /// A source checkout with its Python venv (Linux; see voice/LOCAL-LINUX.md).
    Script(PathBuf),
    /// The installed desktop app (Windows / macOS installers from upstream).
    App(PathBuf),
}

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.canonicalize().ok()?.parent().map(Path::to_path_buf)
}

fn find_launcher() -> Option<Launcher> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("KELITOOLS_VOICE_DIR").map(PathBuf::from).into_iter().collect();
    if let Some(d) = exe_dir() {
        // next to the binary, or `voice/` of this repo when run from target/release
        dirs.extend([d.join("voice"), d.join("../voice"), d.join("../../voice"), d.join("../share/kelitools/voice")]);
    }
    for d in dirs {
        let script = d.join(if cfg!(windows) { "run-local.ps1" } else { "run-local.sh" });
        if script.is_file() && d.join("backend/venv").is_dir() {
            return Some(Launcher::Script(script));
        }
    }
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default();
    let apps: Vec<PathBuf> = if cfg!(target_os = "macos") {
        vec!["/Applications/Voicebox.app".into(), home.join("Applications/Voicebox.app")]
    } else if cfg!(windows) {
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
        let pf = std::env::var_os("ProgramFiles").map(PathBuf::from).unwrap_or_default();
        vec![local.join("Voicebox/Voicebox.exe"), local.join("Programs/Voicebox/Voicebox.exe"), pf.join("Voicebox/Voicebox.exe")]
    } else {
        vec![]
    };
    apps.into_iter().find(|p| p.exists()).map(Launcher::App)
}

pub fn status() -> Value {
    let health = get("GET", "/health");
    let running = matches!(health, Some((200, _)));
    // The local web build serves its page at /; the desktop app shows it in its own window.
    let web_ui = running && matches!(get("GET", "/"), Some((200, ref b)) if b.to_ascii_lowercase().contains("<html"));
    let launcher = find_launcher();
    json!({
        "running": running,
        "webUi": web_ui,
        "url": format!("http://127.0.0.1:{PORT}"),
        "installed": launcher.is_some(),
        "kind": match launcher { Some(Launcher::Script(_)) => "local", Some(Launcher::App(_)) => "app", None => "none" },
        "releases": RELEASES,
    })
}

pub fn start() -> Result<(), String> {
    if matches!(get("GET", "/health"), Some((200, _))) {
        return Ok(());
    }
    match find_launcher() {
        Some(Launcher::Script(script)) => {
            let log = std::env::temp_dir().join("kelitools-voice.log");
            let out = std::fs::File::create(&log).map_err(|e| format!("Couldn't write {}: {e}", log.display()))?;
            let err = out.try_clone().map_err(|e| e.to_string())?;
            let mut c = if cfg!(windows) {
                let mut c = command("powershell.exe");
                c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(&script);
                c
            } else {
                command(&script)
            };
            c.env("VOICEBOX_NO_BROWSER", "1").stdout(out).stderr(err).stdin(std::process::Stdio::null());
            // its own process group, so Ctrl+C on the Toolbox doesn't take the voice server down mid-job
            #[cfg(unix)]
            std::os::unix::process::CommandExt::process_group(&mut c, 0);
            c.spawn().map_err(|e| format!("Couldn't start Voicebox ({}): {e}", script.display()))?;
            Ok(())
        }
        Some(Launcher::App(app)) => {
            let r = if cfg!(target_os = "macos") { command("open").arg("-a").arg(&app).spawn() } else { command(&app).spawn() };
            r.map(|_| ()).map_err(|e| format!("Couldn't open Voicebox: {e}"))
        }
        None => Err(format!("Voicebox isn't installed on this computer. Get it from {RELEASES}")),
    }
}

/// Ask the voice server to shut down (it finishes nothing half-written; jobs in flight are lost).
pub fn stop() -> Result<(), String> {
    match get("POST", "/shutdown") {
        Some((c, _)) if c < 300 => Ok(()),
        Some((c, _)) => Err(format!("Voicebox refused to stop (HTTP {c}).")),
        None => Ok(()), // already stopped
    }
}

/// `kelitools voice`: start the server and wait for it, printing where it is.
pub fn cli() -> i32 {
    if let Err(e) = start() {
        eprintln!("  {e}");
        return 1;
    }
    for _ in 0..180 {
        if matches!(get("GET", "/health"), Some((200, _))) {
            println!("  Voicebox is running: http://127.0.0.1:{PORT}");
            return 0;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    eprintln!("  Voicebox didn't answer within 3 minutes. Log: {}", std::env::temp_dir().join("kelitools-voice.log").display());
    1
}
