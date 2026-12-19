mod app;
mod audio;
mod config;
mod db;
mod font_index;
mod library;
mod locale;
mod paths;
mod stats;
mod ui;

use std::ffi::OsString;
use std::net::UdpSocket;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const UDP_CONTROL_ADDR: &str = "127.0.0.1:18888";

fn main() -> iced::Result {
    if std::env::var_os("RUST_LOG").is_some() {
        let _ = env_logger::try_init();
    }
    if std::env::var_os("WGPU_BACKEND").is_none() {
        std::env::set_var("WGPU_BACKEND", "gl,vulkan");
    }

    let initial_files = parse_cli_files(std::env::args_os().skip(1));
    if !initial_files.is_empty() && forward_to_running_instance(&initial_files) {
        return Ok(());
    }

    config::load();   // first: define music_dir, language, ui_direction, volume…
    db::init();       // initialize local database
    stats::init();    // initialize listening statistics
    locale::load();
    ui::theme::load_system_theme();
    let res = app::run(initial_files);
    // Best-effort synchronous flush on normal exit (covers close via window X, SIGTERM, etc.).
    // Does not cover SIGKILL (kill -9) — for that, high-value writes now flush() immediately (see db.rs).
    // Liked pending writes: db.json already has liked state (crash-safe), file tag is eventual mirror
    // flush_sync drains any pending liked tag writes for the currently playing track (fd now closed)
    crate::library::pending::flush_sync();
    db::flush_sync();
    stats::flush_sync();
    res
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn resolve_arg_to_path(arg: OsString) -> Option<PathBuf> {
    let s = arg.to_string_lossy();
    let raw = if let Some(rest) = s.strip_prefix("file://") {
        // Strip optional `localhost` host prefix (RFC 8089).
        let path_part = rest.strip_prefix("localhost").unwrap_or(rest);
        PathBuf::from(percent_decode(path_part))
    } else {
        PathBuf::from(arg)
    };

    let abs = if raw.is_absolute() {
        raw
    } else {
        std::env::current_dir().ok()?.join(raw)
    };

    let canon = abs.canonicalize().unwrap_or(abs);
    if library::scanner::is_audio_file(&canon) {
        Some(canon)
    } else {
        None
    }
}

fn parse_cli_files(args: impl IntoIterator<Item = OsString>) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for arg in args {
        if arg == "--" {
            continue;
        }
        if let Some(p) = resolve_arg_to_path(arg) {
            files.push(p);
        }
    }
    files
}

/// If another omatunes instance is already listening on `UDP_CONTROL_ADDR`,
/// hand it the file list and wait briefly for an `"ok"` ACK.
fn forward_to_running_instance(files: &[PathBuf]) -> bool {
    // Fast path: if we can bind the control port ourselves, no instance is running.
    if let Ok(sock) = UdpSocket::bind(UDP_CONTROL_ADDR) {
        drop(sock);
        return false;
    }

    let Ok(payload) = serde_json::to_vec(files) else {
        return false;
    };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_path = std::env::temp_dir().join(format!(
        "omatunes_open_{}_{}.json",
        std::process::id(),
        nanos
    ));
    if std::fs::write(&tmp_path, payload).is_err() {
        return false;
    }

    let forwarded = (|| -> bool {
        let client = match UdpSocket::bind("127.0.0.1:0") {
            Ok(s) => s,
            Err(_) => return false,
        };
        let _ = client.set_read_timeout(Some(Duration::from_millis(300)));
        let cmd = format!("open-list {}", tmp_path.to_string_lossy());
        if client.send_to(cmd.as_bytes(), UDP_CONTROL_ADDR).is_err() {
            return false;
        }
        let mut buf = [0u8; 32];
        match client.recv_from(&mut buf) {
            Ok((len, _)) => buf[..len].starts_with(b"ok"),
            Err(_) => false,
        }
    })();

    if !forwarded {
        let _ = std::fs::remove_file(&tmp_path);
    }
    forwarded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_decode_handles_spaces_and_unicode() {
        assert_eq!(percent_decode("/tmp/my%20song.mp3"), "/tmp/my song.mp3");
        assert_eq!(
            percent_decode("/tmp/%D8%A3%D8%BA%D9%86%D9%8A%D8%A9.mp3"),
            "/tmp/أغنية.mp3"
        );
    }

    #[test]
    fn parse_cli_files_handles_plain_and_file_uri() {
        let dir = std::env::temp_dir().join(format!("omatunes_cli_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let f1 = dir.join("one track.mp3");
        let f2 = dir.join("two.wav");
        let f3 = dir.join("notes.txt");
        std::fs::write(&f1, b"fake").unwrap();
        std::fs::write(&f2, b"fake").unwrap();
        std::fs::write(&f3, b"fake").unwrap();

        let uri = format!("file://{}", f1.to_string_lossy().replace(' ', "%20"));
        let parsed = parse_cli_files(vec![
            OsString::from(uri),
            OsString::from(&f2),
            OsString::from(&f3),
            OsString::from(dir.join("missing.mp3")),
        ]);

        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(parsed.len(), 2);
        assert!(parsed[0].ends_with("one track.mp3"));
        assert!(parsed[1].ends_with("two.wav"));
    }
}
