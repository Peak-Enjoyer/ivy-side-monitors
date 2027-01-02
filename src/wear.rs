//! IVY AI: Claude wears the theme and the liquid glass of this window while it lies in it.
//!
//! Claude Code lets small add-ons ("mods") set its colors and what is drawn behind it. Ours is in `assets/claude-mod`, and is
//! only put into the user's folder for such add-ons when they switch it on. We write two files for it into `data/claude`:
//! `look.json`, what Claude shall wear (made by `ui/aiglass.js`), and `now.json`, whether it lies in our window right now.
//! A chat that opens takes them from there. After that it waits on a line (`serve`, this PC only) and is told at once when
//! something changes, so nobody has to look again and again. Nothing comes back.
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, AtomicUsize, Ordering::Relaxed};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const FILES: [(&str, &str); 4] = [
    (".claude-plugin/plugin.json", include_str!("../assets/claude-mod/.claude-plugin/plugin.json")),
    ("hooks/hooks.json", include_str!("../assets/claude-mod/hooks/hooks.json")),
    ("hooks/register.tsx", include_str!("../assets/claude-mod/hooks/register.tsx")),
    ("hooks/water.ts", include_str!("../assets/claude-mod/hooks/water.ts")),
];
/// Ours as well, from version 1.1 of the add-on. Today the page works the colors out.
const OLD: [&str; 2] = ["hooks/make-colors.js", "hooks/make-colors.d.ts"];
const WHERE: &str = "where.json";

/// Claude lies in our window, the switch is on, and which look it is.
static NOW: Mutex<(bool, bool, u64)> = Mutex::new((false, false, 0));
/// Rung at every change of it.
static BELL: Condvar = Condvar::new();
static LOOK: Mutex<String> = Mutex::new(String::new());
static PORT: AtomicU16 = AtomicU16::new(0);

fn folder() -> PathBuf {
    crate::config::dir().join("claude")
}

/// Where Claude Code looks for the user's own add-ons. Only this one folder in there is ours.
fn home() -> Option<PathBuf> {
    let claude = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("USERPROFILE")?).join(".claude")))?;
    Some(claude.join("skills").join("ivy-look"))
}

fn millis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Never half a file: written beside it first.
fn put(to: &Path, text: &str) -> std::io::Result<()> {
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d)?;
    }
    let new = to.with_extension("new");
    std::fs::write(&new, text)?;
    std::fs::rename(new, to)
}

fn tell(at: &Path, inside: bool, rev: u64) {
    let _ = put(&at.join("now.json"), &json!({ "inside": inside, "rev": rev.to_string(), "beat": millis(), "port": PORT.load(Relaxed) }).to_string());
}

/// Claude came into our window or left it; also every few seconds while it is there, so a crash here is noticed there.
pub fn inside(v: bool) {
    let mut n = NOW.lock().unwrap();
    let was = n.0 && n.1;
    n.0 = v;
    BELL.notify_all();
    if n.0 && n.1 || was {
        tell(&folder(), n.0 && n.1 && n.2 != 0, n.2);
    }
}

/// What Claude shall wear.
pub fn look(v: &Value) {
    let mut n = NOW.lock().unwrap();
    if v.is_object() {
        // First to those who wait on the line, then into the file for those who come later.
        let text = v.to_string();
        *LOOK.lock().unwrap() = text.clone();
        n.2 = millis().max(n.2 + 1);
        BELL.notify_all();
        if put(&folder().join("look.json"), &text).is_err() {
            return;
        }
        tell(&folder(), n.0 && n.1, n.2);
    }
}

/// The switch. On: our add-on is laid into its folder, or brought up to date. Off: Claude undresses, but the add-on stays, so
/// that on again works at once in every open chat; a chat only takes on an add-on when it starts.
pub fn switch(v: bool) -> std::io::Result<()> {
    let to = home().ok_or(std::io::ErrorKind::NotFound)?;
    let done = if v { lay(&to, &folder()) } else { Ok(()) };
    if v {
        serve();
    }
    let mut n = NOW.lock().unwrap();
    n.1 = v && done.is_ok();
    BELL.notify_all();
    tell(&folder(), n.0 && n.1 && n.2 != 0, n.2);
    done
}

/// At the start of the program. With the switch on, our add-on is brought up to date; what was said before a crash is taken back.
pub fn begin(on: bool) {
    if on {
        let _ = switch(true);
    } else {
        if installed() {
            serve();
            let _ = lay(&home().unwrap_or_default(), &folder());
        }
        if folder().join("now.json").is_file() {
            tell(&folder(), false, 0);
        }
    }
}

/// What a chat knows when it is up to date.
fn token(n: &(bool, bool, u64)) -> String {
    if n.0 && n.1 && n.2 != 0 { n.2.to_string() } else { "off".into() }
}

/// Opens the line, once. Only programs on this PC reach it, and all it ever says is what the theme looks like.
fn serve() {
    static ONE: std::sync::Once = std::sync::Once::new();
    ONE.call_once(|| {
        let Ok(l) = TcpListener::bind(("127.0.0.1", 0)) else { return };
        PORT.store(l.local_addr().map_or(0, |a| a.port()), Relaxed);
        let _ = std::thread::Builder::new().name("claude line".into()).spawn(move || {
            static BUSY: AtomicUsize = AtomicUsize::new(0);
            for s in l.incoming().flatten() {
                if BUSY.load(Relaxed) >= 64 {
                    continue;
                }
                BUSY.fetch_add(1, Relaxed);
                let done = std::thread::Builder::new().name("claude chat".into()).stack_size(128 * 1024).spawn(move || {
                    let _ = answer(s);
                    BUSY.fetch_sub(1, Relaxed);
                });
                if done.is_err() {
                    BUSY.fetch_sub(1, Relaxed);
                }
            }
        });
    });
}

/// `GET /wait/<what the chat knows>`: answered as soon as that is not true any more, or after 25 seconds.
fn answer(mut s: TcpStream) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(3)))?;
    s.set_write_timeout(Some(Duration::from_secs(5)))?;
    s.set_nodelay(true)?;
    let (mut b, mut n) = ([0u8; 4096], 0);
    while n < b.len() && !b[..n].windows(4).any(|w| w == b"\r\n\r\n") {
        match s.read(&mut b[n..])? {
            0 => return Ok(()),
            k => n += k,
        }
    }
    let ask = String::from_utf8_lossy(&b[..n]).to_string();
    // A page in a browser that was sent here under another name gets nothing.
    let host = ask.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("host:").map(|h| h.trim().to_string()));
    let Some(have) = ask.strip_prefix("GET /wait/").and_then(|r| r.split(' ').next()).filter(|_| host == Some(format!("127.0.0.1:{}", s.local_addr().map_or(0, |a| a.port())))) else {
        return s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    };
    let now = {
        let n = NOW.lock().unwrap();
        *BELL.wait_timeout_while(n, Duration::from_secs(25), |n| token(n) == have).unwrap().0
    };
    let (is, known) = (token(&now), have == token(&now));
    let look = if is == "off" || known { String::new() } else { LOOK.lock().unwrap().clone() };
    let body = format!("{{\"inside\":{},\"rev\":\"{}\"{}}}", is != "off", now.2, if look.is_empty() { String::new() } else { format!(",\"look\":{look}") });
    s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes())
}

/// Is our add-on in its folder?
pub fn installed() -> bool {
    home().is_some_and(|h| h.join("hooks/register.tsx").is_file())
}

/// Takes our add-on out again.
pub fn remove() -> std::io::Result<()> {
    switch(false)?;
    clear(&home().ok_or(std::io::ErrorKind::NotFound)?)
}

fn lay(to: &Path, look: &Path) -> std::io::Result<()> {
    let at = json!({ "folder": look.to_string_lossy().replace('\\', "/") }).to_string();
    for (name, text) in FILES.iter().map(|(n, t)| (*n, *t)).chain([(WHERE, at.as_str())]) {
        let f = to.join(name);
        // Untouched if it is the same already: Claude loads an add-on again when one of its files is written.
        if std::fs::read_to_string(&f).ok().as_deref() != Some(text) {
            put(&f, text)?;
        }
    }
    for name in OLD {
        let _ = std::fs::remove_file(to.join(name));
    }
    Ok(())
}

/// Takes away what `lay` put there and nothing else. A folder with something else in it stays.
fn clear(to: &Path) -> std::io::Result<()> {
    for name in FILES.iter().map(|f| f.0).chain([WHERE]).chain(OLD) {
        match std::fs::remove_file(to.join(name)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    for d in ["hooks", ".claude-plugin", ""] {
        let _ = std::fs::remove_dir(to.join(d));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_and_goes_without_a_trace() {
        let base = std::env::temp_dir().join(format!("ivy-wear-{}", std::process::id()));
        let to = base.join("ivy-look");
        lay(&to, Path::new(r"C:\a b\data\claude")).unwrap();
        let at: Value = serde_json::from_str(&std::fs::read_to_string(to.join(WHERE)).unwrap()).unwrap();
        assert_eq!(at["folder"], "C:/a b/data/claude");
        assert!(FILES.iter().all(|(n, t)| std::fs::read_to_string(to.join(n)).unwrap() == *t));
        // Once more: nothing is written anew.
        let when = || std::fs::metadata(to.join("hooks/water.ts")).unwrap().modified().unwrap();
        let was = when();
        std::thread::sleep(std::time::Duration::from_millis(30));
        lay(&to, Path::new(r"C:\a b\data\claude")).unwrap();
        assert_eq!(when(), was);
        // Something of the user's own in there is left alone.
        std::fs::write(to.join("mine.txt"), "x").unwrap();
        clear(&to).unwrap();
        assert!(to.join("mine.txt").is_file() && !to.join("hooks").exists());
        std::fs::remove_file(to.join("mine.txt")).unwrap();
        clear(&to).unwrap();
        assert!(!to.exists());
        let _ = std::fs::remove_dir(&base);
    }

    fn ask(port: u16, have: &str, host: &str) -> (u128, String) {
        let t = std::time::Instant::now();
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(format!("GET /wait/{have} HTTP/1.1\r\nHost: {host}\r\n\r\n").as_bytes()).unwrap();
        let mut all = String::new();
        s.read_to_string(&mut all).unwrap();
        (t.elapsed().as_millis(), all)
    }

    #[test]
    fn the_line_says_it_at_once() {
        serve();
        let port = PORT.load(Relaxed);
        let host = format!("127.0.0.1:{port}");
        *NOW.lock().unwrap() = (true, true, 5);
        *LOOK.lock().unwrap() = "{\"a\":1}".into();
        // A chat that knows nothing yet is answered right away.
        let (_, r) = ask(port, "off", &host);
        assert!(r.starts_with("HTTP/1.1 200") && r.ends_with("{\"inside\":true,\"rev\":\"5\",\"look\":{\"a\":1}}"), "{r}");
        // Others wait, many at a time, and hear of a change at the same moment. On a busy PC some start to wait late.
        let chats: Vec<_> = (0..20).map(|_| { let h = host.clone(); std::thread::spawn(move || { let r = ask(port, "5", &h); (std::time::Instant::now(), r) }) }).collect();
        std::thread::sleep(Duration::from_millis(300));
        let t = std::time::Instant::now();
        *LOOK.lock().unwrap() = "{\"a\":2}".into();
        NOW.lock().unwrap().2 = 6;
        BELL.notify_all();
        for c in chats {
            let (at, (waited, r)) = c.join().unwrap();
            assert!(waited >= 50 && r.ends_with("\"look\":{\"a\":2}}") && at.duration_since(t) < Duration::from_millis(150), "{waited} {r}");
        }
        // Claude leaves the window.
        NOW.lock().unwrap().0 = false;
        BELL.notify_all();
        assert!(ask(port, "6", &host).1.ends_with("{\"inside\":false,\"rev\":\"6\"}"));
        // Nothing for anybody else.
        assert!(ask(port, "6", "somewhere.example").1.starts_with("HTTP/1.1 404"));
        *NOW.lock().unwrap() = (false, false, 0);
    }

    /// Not a check: plays IVY Toolbox for a real chat, with two looks in turn, and says when each was given out.
    /// `IVY_LINE=folder with a.json and b.json cargo test --lib -- --ignored --nocapture plays_the_line`
    #[test]
    #[ignore]
    fn plays_the_line() {
        let at = PathBuf::from(std::env::var("IVY_LINE").expect("IVY_LINE"));
        let looks = ["a.json", "b.json"].map(|n| std::fs::read_to_string(at.join(n)).unwrap());
        serve();
        *LOOK.lock().unwrap() = looks[0].clone();
        put(&at.join("look.json"), &looks[0]).unwrap();
        *NOW.lock().unwrap() = (true, true, 1);
        tell(&at, true, 1);
        println!("ready");
        std::thread::sleep(Duration::from_secs(6));
        for i in 2..14u64 {
            let t = millis();
            *LOOK.lock().unwrap() = looks[i as usize % 2].clone();
            NOW.lock().unwrap().2 = i;
            BELL.notify_all();
            println!("given {i} {t}");
            std::thread::sleep(Duration::from_millis(900));
        }
        *NOW.lock().unwrap() = (false, false, 0);
    }

    #[test]
    fn says_how_it_is() {
        let at = std::env::temp_dir().join(format!("ivy-now-{}", std::process::id()));
        tell(&at, true, 7);
        let v: Value = serde_json::from_str(&std::fs::read_to_string(at.join("now.json")).unwrap()).unwrap();
        assert!(v["inside"] == true && v["rev"] == "7" && v["beat"].as_u64().unwrap() > 1_700_000_000_000);
        std::fs::remove_dir_all(&at).unwrap();
    }
}
