//! Finding a running TurboSpice app (live agent attach).
//!
//! The desktop app serves the same JSON-RPC protocol as `tspice serve` on a
//! local socket and advertises it in a discovery file, `app.json`, in
//! `$TURBOSPICE_DISCOVERY_DIR` or `~/.turbospice`:
//!
//! ```json
//! {"pid": 1234, "socket": "/…/agent.sock", "token": "…", "version": "0.1.0"}
//! ```
//!
//! (`port` instead of `socket` where Unix sockets are unavailable: a
//! `127.0.0.1` TCP port.) The file is private to the user (mode 0600), and
//! every connection must present the token (`session.auth`) before anything
//! else. The app removes the file on exit; a file whose process is gone, or
//! whose socket refuses connections, is stale and ignored.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Environment variable overriding the discovery directory (tests, a second
/// app instance that must not be found by default).
pub const DIR_ENV: &str = "TURBOSPICE_DISCOVERY_DIR";
pub const FILE_NAME: &str = "app.json";

/// Contents of the discovery file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppInfo {
    pub pid: u32,
    /// Unix socket path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub socket: Option<PathBuf>,
    /// TCP port on 127.0.0.1 (platforms without Unix sockets).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    pub token: String,
    pub version: String,
}

/// The discovery directory: `$TURBOSPICE_DISCOVERY_DIR`, else `~/.turbospice`.
pub fn dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os(DIR_ENV).filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| PathBuf::from(h).join(".turbospice"))
}

/// Whether the discovery directory was set explicitly (an isolated instance).
pub fn dir_overridden() -> bool {
    std::env::var_os(DIR_ENV).is_some_and(|d| !d.is_empty())
}

pub fn file_in(dir: &Path) -> PathBuf {
    dir.join(FILE_NAME)
}

/// Create a directory only the user can enter.
pub fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Write the discovery file atomically, readable only by the user.
pub fn write(dir: &Path, info: &AppInfo) -> std::io::Result<PathBuf> {
    create_private_dir(dir)?;
    let path = file_in(dir);
    let tmp = dir.join(format!(".{FILE_NAME}.{}", std::process::id()));
    {
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        let mut f = o.open(&tmp)?;
        f.write_all(serde_json::to_string_pretty(info)?.as_bytes())?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, &path)?;
    Ok(path)
}

/// Read the discovery file without checking that the app is alive.
pub fn read(dir: &Path) -> Option<AppInfo> {
    let text = std::fs::read_to_string(file_in(dir)).ok()?;
    serde_json::from_str(&text).ok()
}

/// Remove the discovery file if it still belongs to process `pid`.
pub fn remove_if_owner(dir: &Path, pid: u32) -> bool {
    match read(dir) {
        Some(i) if i.pid == pid => std::fs::remove_file(file_in(dir)).is_ok(),
        _ => false,
    }
}

/// Whether process `pid` exists.
pub fn pid_alive(pid: u32) -> bool {
    if pid == std::process::id() {
        return true;
    }
    #[cfg(unix)]
    {
        // `kill -0` checks existence (and permission) without signalling.
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(true)
    }
    #[cfg(not(unix))]
    {
        // No cheap check without extra dependencies: the connection attempt decides.
        true
    }
}

/// The running app advertised in `dir`, if its process is alive. Stale files
/// (the process is gone) are removed.
pub fn find_live(dir: &Path) -> Option<AppInfo> {
    let info = read(dir)?;
    if !pid_alive(info.pid) {
        let _ = std::fs::remove_file(file_in(dir));
        return None;
    }
    Some(info)
}

/// A random token (128 bits, hex).
pub fn new_token() -> String {
    let mut bytes = [0u8; 16];
    #[cfg(unix)]
    let filled =
        std::fs::File::open("/dev/urandom").is_ok_and(|mut f| f.read_exact(&mut bytes).is_ok());
    #[cfg(not(unix))]
    let filled = false;
    if !filled {
        // Fallback: std's randomly seeded SipHash keys.
        use std::hash::{BuildHasher, Hasher};
        for chunk in bytes.chunks_mut(8) {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u128(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0),
            );
            h.write_u32(std::process::id());
            chunk.copy_from_slice(&h.finish().to_le_bytes()[..chunk.len()]);
        }
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Compare tokens without an early exit on the first differing byte.
pub fn token_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// A connection to the app (or a `tspice serve` daemon).
pub enum Stream {
    #[cfg(unix)]
    Unix(std::os::unix::net::UnixStream),
    Tcp(std::net::TcpStream),
}

impl Stream {
    pub fn try_clone(&self) -> std::io::Result<Stream> {
        Ok(match self {
            #[cfg(unix)]
            Stream::Unix(s) => Stream::Unix(s.try_clone()?),
            Stream::Tcp(s) => Stream::Tcp(s.try_clone()?),
        })
    }

    pub fn shutdown_write(&self) {
        let _ = match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.shutdown(std::net::Shutdown::Write),
            Stream::Tcp(s) => s.shutdown(std::net::Shutdown::Write),
        };
    }

    fn set_read_timeout(&self, t: Option<Duration>) -> std::io::Result<()> {
        match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.set_read_timeout(t),
            Stream::Tcp(s) => s.set_read_timeout(t),
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.read(buf),
            Stream::Tcp(s) => s.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.write(buf),
            Stream::Tcp(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.flush(),
            Stream::Tcp(s) => s.flush(),
        }
    }
}

/// Connect to a Unix socket path.
pub fn connect_socket(path: &Path) -> std::io::Result<Stream> {
    #[cfg(unix)]
    {
        Ok(Stream::Unix(std::os::unix::net::UnixStream::connect(path)?))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Unix sockets are not available on this platform",
        ))
    }
}

/// Connect to an advertised app.
pub fn connect(info: &AppInfo) -> std::io::Result<Stream> {
    if let Some(s) = &info.socket {
        return connect_socket(s);
    }
    if let Some(p) = info.port {
        return Ok(Stream::Tcp(std::net::TcpStream::connect((
            std::net::Ipv4Addr::LOCALHOST,
            p,
        ))?));
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "discovery file names no socket or port",
    ))
}

/// Present `token` on a fresh connection (`session.auth`) and wait for the
/// answer. Lines that arrive before it (none are expected) are dropped.
pub fn authenticate(stream: &mut Stream, token: &str) -> std::io::Result<()> {
    let req = json!({"jsonrpc": "2.0", "id": "tspice-auth", "method": "session.auth", "params": {"token": token}});
    writeln!(stream, "{req}")?;
    stream.flush()?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let res = loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break Err(std::io::Error::new(
                std::io::ErrorKind::ConnectionAborted,
                "the server closed the connection",
            ));
        }
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if v["id"] != "tspice-auth" {
            continue;
        }
        break match v.get("error") {
            None => Ok(()),
            Some(e) => Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                e["message"].as_str().unwrap_or("unauthorized").to_string(),
            )),
        };
    };
    stream.set_read_timeout(None)?;
    // The BufReader may only have read up to the end of the auth reply: the
    // server sends nothing else until the client speaks, so nothing is lost.
    res
}

/// Find a live app in `dir` and connect to it (authenticated). Advertised
/// apps that refuse connections are treated as stale.
pub fn connect_live(dir: &Path) -> Option<(AppInfo, Stream)> {
    let info = find_live(dir)?;
    let mut s = connect(&info).ok()?;
    authenticate(&mut s, &info.token).ok()?;
    Some((info, s))
}

/// Token for a socket path given on the command line: the discovery file's,
/// when it advertises that socket.
pub fn token_for_socket(dir: &Path, socket: &Path) -> Option<String> {
    let info = read(dir)?;
    let same = info.socket.as_deref().is_some_and(|s| {
        s == socket
            || matches!(
                (std::fs::canonicalize(s), std::fs::canonicalize(socket)),
                (Ok(a), Ok(b)) if a == b
            )
    });
    same.then_some(info.token)
}

/// Copy newline-delimited JSON-RPC between stdin/stdout and `stream` until
/// either side closes (`tspice mcp` attached to the app or a daemon).
pub fn proxy<R: BufRead, W: Write + Send + 'static>(
    stream: Stream,
    input: R,
    mut output: W,
) -> std::io::Result<()> {
    let reader = stream.try_clone()?;
    let t = std::thread::spawn(move || {
        for line in BufReader::new(reader).lines() {
            let Ok(l) = line else { break };
            if writeln!(output, "{l}")
                .and_then(|_| output.flush())
                .is_err()
            {
                break;
            }
        }
    });
    let mut w = stream;
    for line in input.lines() {
        let l = line?;
        if writeln!(w, "{l}").and_then(|_| w.flush()).is_err() {
            break;
        }
    }
    w.shutdown_write();
    let _ = t.join();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tspice-disc-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn write_read_remove() {
        let d = tmp("wrr");
        let info = AppInfo {
            pid: std::process::id(),
            socket: Some(d.join("a.sock")),
            port: None,
            token: new_token(),
            version: "1".into(),
        };
        let f = write(&d, &info).unwrap();
        assert!(f.exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&f).unwrap().permissions().mode() & 0o777,
                0o600
            );
            assert_eq!(
                std::fs::metadata(&d).unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
        assert_eq!(read(&d), Some(info.clone()));
        assert_eq!(find_live(&d), Some(info.clone()));
        assert_eq!(
            token_for_socket(&d, &d.join("a.sock")).as_deref(),
            Some(info.token.as_str())
        );
        assert!(token_for_socket(&d, &d.join("b.sock")).is_none());
        assert!(!remove_if_owner(&d, info.pid + 1));
        assert!(remove_if_owner(&d, info.pid));
        assert!(read(&d).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn stale_pid_is_ignored_and_removed() {
        let d = tmp("stale");
        // A process that has exited: its pid is free (or reused, rarely).
        let mut c = std::process::Command::new("true").spawn().unwrap();
        let pid = c.id();
        c.wait().unwrap();
        write(
            &d,
            &AppInfo {
                pid,
                socket: Some(d.join("x.sock")),
                port: None,
                token: "t".into(),
                version: "1".into(),
            },
        )
        .unwrap();
        if !pid_alive(pid) {
            assert!(find_live(&d).is_none());
            assert!(!file_in(&d).exists());
        }
        // Alive pid but nothing listening: connect_live treats it as stale.
        write(
            &d,
            &AppInfo {
                pid: std::process::id(),
                socket: Some(d.join("nobody.sock")),
                port: None,
                token: "t".into(),
                version: "1".into(),
            },
        )
        .unwrap();
        assert!(connect_live(&d).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn tokens() {
        let a = new_token();
        let b = new_token();
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
        assert!(token_eq(&a, &a.clone()));
        assert!(!token_eq(&a, &b));
        assert!(!token_eq(&a, "short"));
    }
}
