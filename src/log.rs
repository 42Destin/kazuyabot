
use std::io::Write;
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;

const DIR: &str = "sd:/ultimate/kazuyabot/logs";
const KEEP: u32 = 10;

const PART_BYTES: usize = 80_000;

enum Job { Line(String), File(String, String), Trace(String), Data(String) }

const TRACE_DIR: &str = "sd:/ultimate/kazuyabot/trace";
const TRACE_PART: usize = 70_000;

const TRACE_MAX_PARTS: u32 = 120;
pub static TRACE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

const DATA_DIR: &str = "sd:/ultimate/kazuyabot/donnees";
const DATA_PART: usize = 100_000;

const DATA_MAX_PARTS: u32 = 300;
const DATA_KEEP_SESSIONS: u32 = 40;
pub fn data(s: String) {
    if !TRACE_ON.load(std::sync::atomic::Ordering::Relaxed) { return; }
    if let Ok(g) = TX.lock() { if let Some(tx) = g.as_ref() { let _ = tx.send(Job::Data(s)); } }
}

pub fn trace(s: String) {
    if !TRACE_ON.load(std::sync::atomic::Ordering::Relaxed) { return; }
    if let Ok(g) = TX.lock() { if let Some(tx) = g.as_ref() { let _ = tx.send(Job::Trace(s)); } }
}

static TX: Mutex<Option<Sender<Job>>> = Mutex::new(None);

pub static SESSION_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static VERSION_NAME: Mutex<&'static str> = Mutex::new("?");

pub fn set_version(v: &'static str) { if let Ok(mut g) = VERSION_NAME.lock() { *g = v; } }
pub fn version() -> &'static str { VERSION_NAME.lock().map(|g| *g).unwrap_or("?") }

fn migrate() {
    let old = "sd:/ultimate/icie_bot";
    let new = "sd:/ultimate/kazuyabot";
    for sub in ["learned", "stages", "matchups"] {
        let (o, n) = (format!("{old}/{sub}"), format!("{new}/{sub}"));
        let Ok(rd) = std::fs::read_dir(&o) else { continue };
        let _ = std::fs::create_dir_all(&n);
        for e in rd.flatten() {
            let dst = format!("{n}/{}", e.file_name().to_string_lossy());
            if std::fs::metadata(&dst).is_err() { let _ = std::fs::copy(e.path(), &dst); }
        }
    }
    let auto = format!("{new}/auto.txt");
    if std::fs::metadata(&auto).is_err() { let _ = std::fs::copy(format!("{old}/auto.txt"), &auto); }
}

pub fn init() {
    let _ = std::fs::create_dir_all(DIR);
    migrate();
    let mut last = 0u32;
    if let Ok(rd) = std::fs::read_dir(DIR) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if let Some(k) = n.strip_prefix("session_").and_then(|s| s.strip_suffix(".txt")).and_then(|s| s.parse::<u32>().ok()) {
                last = last.max(k);
            }
        }
    }
    let id = last + 1;
    SESSION_ID.store(id, std::sync::atomic::Ordering::Relaxed);
    if id > KEEP {
        let old = id - KEEP;
        let _ = std::fs::remove_file(format!("{DIR}/session_{old}.txt"));
        for k in 2..200 { if std::fs::remove_file(format!("{DIR}/session_{old}_{k}.txt")).is_err() { break; } }
    }
    let path = format!("{DIR}/session_{id}.txt");
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&path).ok();

    let _ = std::fs::create_dir_all(TRACE_DIR);
    if let Ok(rd) = std::fs::read_dir(TRACE_DIR) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let sess = n.strip_prefix('t').and_then(|s| s.split('_').next()).and_then(|s| s.parse::<u32>().ok());
            if sess.map_or(true, |k| k + 1 < id) { let _ = std::fs::remove_file(e.path()); }
        }
    }
    let _ = std::fs::create_dir_all(DATA_DIR);
    if let Ok(rd) = std::fs::read_dir(DATA_DIR) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let sess = n.strip_prefix('d').and_then(|s| s.split('_').next()).and_then(|s| s.parse::<u32>().ok());
            if sess.map_or(true, |k| k + DATA_KEEP_SESSIONS < id) { let _ = std::fs::remove_file(e.path()); }
        }
    }
    TRACE_ON.store(true, std::sync::atomic::Ordering::Relaxed);
    let (tx, rx) = channel::<Job>();
    std::thread::spawn(move || {
        let (mut written, mut part) = (0usize, 1u32);
        let (mut tfile, mut twritten, mut tpart): (Option<std::fs::File>, usize, u32) = (None, 0, 0);

        let mut tbuf = String::new();
        let (mut dfile, mut dwritten, mut dpart, mut dbuf): (Option<std::fs::File>, usize, u32, String) = (None, 0, 0, String::new());
        for job in rx {
            match job {
                Job::Trace(s) => {
                    let event = s.starts_with('#');
                    tbuf.push_str(&s);
                    tbuf.push('\n');
                    if tbuf.len() < 2000 && !event { continue; }
                    if tfile.is_none() || twritten > TRACE_PART {
                        tpart += 1; twritten = 0;
                        if tpart > TRACE_MAX_PARTS { let _ = std::fs::remove_file(format!("{TRACE_DIR}/t{id}_{:03}.txt", tpart - TRACE_MAX_PARTS)); }
                        tfile = std::fs::OpenOptions::new().create(true).append(true).open(format!("{TRACE_DIR}/t{id}_{tpart:03}.txt")).ok();
                    }
                    if let Some(f) = tfile.as_mut() { let _ = f.write_all(tbuf.as_bytes()); let _ = f.flush(); twritten += tbuf.len(); }
                    tbuf.clear();
                }
                Job::Data(s) => {
                    let event = s.starts_with('#');
                    dbuf.push_str(&s);
                    dbuf.push('\n');
                    if dbuf.len() < 4000 && !event { continue; }
                    if dfile.is_none() || dwritten > DATA_PART {
                        if dpart >= DATA_MAX_PARTS { dbuf.clear(); continue; }
                        dpart += 1; dwritten = 0;
                        dfile = std::fs::OpenOptions::new().create(true).append(true).open(format!("{DATA_DIR}/d{id}_{dpart:03}.txt")).ok();
                    }
                    if let Some(f) = dfile.as_mut() { let _ = f.write_all(dbuf.as_bytes()); let _ = f.flush(); dwritten += dbuf.len(); }
                    dbuf.clear();
                }
                Job::Line(s) => {

                    if let Ok(mut cl) = CLIENTS.lock() {
                        if !cl.is_empty() { let b = format!("{s}\n"); cl.retain_mut(|c| c.write_all(b.as_bytes()).is_ok()); }
                    }

                    if let Ok(mut bl) = BACKLOG.lock() { if bl.len() >= 400 { bl.pop_front(); } bl.push_back(s.clone()); }
                    if written > PART_BYTES {
                        part += 1; written = 0;
                        file = std::fs::OpenOptions::new().create(true).append(true).open(format!("{DIR}/session_{id}_{part}.txt")).ok();
                    }
                    if let Some(f) = file.as_mut() { let _ = writeln!(f, "{s}"); let _ = f.flush(); written += s.len() + 1; }
                }
                Job::File(p, c) => {
                    if let Some(dir) = std::path::Path::new(&p).parent() { let _ = std::fs::create_dir_all(dir); }
                    let _ = std::fs::write(&p, c);
                }
            }
        }
    });
    if let Ok(mut g) = TX.lock() { *g = Some(tx); }

    let (stx, srx) = channel::<Box<dyn FnOnce() + Send>>();
    if std::thread::Builder::new().stack_size(1 << 20).spawn(move || { for job in srx { job(); } }).is_ok() {
        if let Ok(mut g) = SAVER.lock() { *g = Some(stx); }
    }

    std::thread::spawn(|| {
        let Ok(l) = std::net::TcpListener::bind("0.0.0.0:6970") else { return };
        for st in l.incoming() {
            let Ok(st) = st else { continue };
            let _ = st.set_nodelay(true);
            let mut st = st;
            if let Ok(bl) = BACKLOG.lock() {
                let mut t = String::from("[kazuyabot] --- journal en direct : les dernières lignes d'abord ---\n");
                for l in bl.iter() { t.push_str(l); t.push('\n'); }
                t.push_str("[kazuyabot] --- en direct ---\n");
                let _ = st.write_all(t.as_bytes());
            }
            let _ = st.set_nonblocking(true);
            if let Ok(mut c) = CLIENTS.lock() { if c.len() >= 4 { c.remove(0); } c.push(st); }
        }
    });

    std::panic::set_hook(Box::new(|info| {
        let msg = format!("[kazuyabot] PANIQUE : {info}");
        println!("{msg}");
        let _ = std::fs::OpenOptions::new().create(true).append(true)
            .open(format!("{DIR}/crash.txt")).and_then(|mut f| writeln!(f, "{msg}"));
    }));
    line(format!("[kazuyabot] session {id} ouverte"));
}

static CLIENTS: std::sync::Mutex<Vec<std::net::TcpStream>> = std::sync::Mutex::new(Vec::new());
static BACKLOG: std::sync::Mutex<std::collections::VecDeque<String>> = std::sync::Mutex::new(std::collections::VecDeque::new());

pub fn line(s: String) {
    println!("{s}");
    if let Ok(g) = TX.lock() {
        if let Some(tx) = g.as_ref() {

            if TRACE_ON.load(std::sync::atomic::Ordering::Relaxed) { let _ = tx.send(Job::Trace(format!("# {s}"))); }

            if TRACE_ON.load(std::sync::atomic::Ordering::Relaxed) && (s.contains("] adversaire") || s.contains("nouvelle partie") || s.contains("trace : stage") || s.contains("] session ")) {
                let _ = tx.send(Job::Data(format!("# {s}")));
            }
            let _ = tx.send(Job::Line(s));
        }
    }
}

static SAVER: Mutex<Option<Sender<Box<dyn FnOnce() + Send>>>> = Mutex::new(None);
pub fn run_async(job: Box<dyn FnOnce() + Send>) {
    if let Ok(g) = SAVER.lock() {
        if let Some(tx) = g.as_ref() { if let Err(e) = tx.send(job) { (e.0)(); } return; }
    }
    job();
}

pub static SAVED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub static LIVE_MATCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn live_match() -> bool { LIVE_MATCH.load(std::sync::atomic::Ordering::Relaxed) }

pub fn write_async(path: String, content: String) {
    if let Ok(g) = TX.lock() {
        if let Some(tx) = g.as_ref() { let _ = tx.send(Job::File(path, content)); return; }
    }
    if let Some(dir) = std::path::Path::new(&path).parent() { let _ = std::fs::create_dir_all(dir); }
    let _ = std::fs::write(path, content);
}

#[macro_export]
macro_rules! log {
    ($($t:tt)*) => { $crate::log::line(format!($($t)*)) };
}
