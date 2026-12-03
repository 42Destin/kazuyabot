
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct NpadState { pub sampling: i64, pub buttons: u64, pub lx: i32, pub ly: i32, pub rx: i32, pub ry: i32, pub attr: u32 }

pub static ARMED: AtomicBool = AtomicBool::new(false);

static ENDED_AT: AtomicU64 = AtomicU64::new(0);

static INJ_B: AtomicU64 = AtomicU64::new(0);
static INJ_X: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static INJ_Y: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static USER_N: AtomicU64 = AtomicU64::new(0);

static RESTARTS: AtomicU64 = AtomicU64::new(0);

static R_ON: AtomicU64 = AtomicU64::new(0);
static R_OFF: AtomicU64 = AtomicU64::new(0);
static R_OTHER: AtomicU64 = AtomicU64::new(0);
static RETRIES: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
struct Seq { id: u32, ev: Vec<(u32, u64, i32, i32)> }

static REC: Mutex<Option<Seq>> = Mutex::new(None);
static SEQ: Mutex<Option<Seq>> = Mutex::new(None);
static NOTE: Mutex<Option<String>> = Mutex::new(None);

fn now_us() -> u64 { (unsafe { skyline::nn::os::GetSystemTick() }) / 19 }
fn say(s: String) { if let Ok(mut n) = NOTE.lock() { *n = Some(s); } }

pub fn flush_log() { if let Some(s) = NOTE.lock().ok().and_then(|mut n| n.take()) { crate::log!("[kazuyabot] revanche auto : {}", s); } }

pub fn toggle() -> bool {
    let on = !active();
    ARMED.store(on, Ordering::Relaxed);
    STOPPED.store(!on, Ordering::Relaxed);
    let have = SEQ.lock().map_or(false, |s| s.is_some());
    crate::log!("[kazuyabot] revanche auto {}", if !on { "coupée".to_string() } else if have {
        "ARMÉE : à chaque fin de partie, il refait seul tes menus (ta dernière séquence enregistrée). Touche la manette pendant qu'il rejoue : il s'arrête.".to_string()
    } else {
        "ARMÉE, mais pas encore de séquence : elle s'enregistre toute seule la prochaine fois que tu passes d'un match au suivant".to_string()
    });
    on
}

const FILE: &str = "sd:/ultimate/kazuyabot/rematch.txt";

const BOOT_FILE: &str = "sd:/ultimate/kazuyabot/labo_chemin.txt";
const BOOT_SLACK_MS: u32 = 3000;
static FIRST_LIVE: AtomicBool = AtomicBool::new(false);
static BOOT_T0: AtomicU64 = AtomicU64::new(0);
static BOOT_PLAY: AtomicBool = AtomicBool::new(false);
static BOOT_REC: Mutex<Option<Seq>> = Mutex::new(None);
static BOOT_SEQ: Mutex<Option<Seq>> = Mutex::new(None);

fn parse_seq(txt: &str) -> Option<Seq> {
    let mut lines = txt.lines();
    let id = lines.next().and_then(|l| u32::from_str_radix(l.trim().trim_start_matches("0x"), 16).ok())?;
    let ev: Vec<(u32, u64, i32, i32)> = lines.filter_map(|l| {
        let v: Vec<&str> = l.split_whitespace().collect();
        if v.len() != 4 { return None; }
        Some((v[0].parse().ok()?, u64::from_str_radix(v[1], 16).ok()?, v[2].parse().ok()?, v[3].parse().ok()?))
    }).collect();
    if ev.is_empty() { None } else { Some(Seq { id, ev }) }
}
fn seq_text(s: &Seq) -> String {
    let mut t = format!("{:x}\n", s.id);
    for e in &s.ev { t.push_str(&format!("{} {:x} {} {}\n", e.0, e.1, e.2, e.3)); }
    t
}

fn stretch(s: &Seq) -> Seq {
    let mut out = Vec::with_capacity(s.ev.len());
    let (mut t_new, mut t_prev) = (0u32, 0u32);
    let mut last_press: u64 = 0;
    for (k, e) in s.ev.iter().enumerate() {
        if k == 0 { t_new = e.0; } else {
            let dt = e.0.saturating_sub(t_prev);
            let p = &s.ev[k - 1];
            let idle = p.1 == 0 && p.2 == 0 && p.3 == 0;
            t_new += if idle { dt + dt / 4 + if last_press & 0x3 != 0 { 1200 } else { 0 } } else { dt };
        }
        if e.1 != 0 { last_press = e.1; }
        t_prev = e.0;
        out.push((t_new, e.1, e.2, e.3));
    }
    Seq { id: s.id, ev: out }
}

unsafe fn boot_read(out: *mut NpadState, n: i32, id: u32) {
    let now = now_us();
    let mut t0 = BOOT_T0.load(Ordering::Relaxed);
    if t0 == 0 { BOOT_T0.store(now, Ordering::Relaxed); t0 = now; }
    let st = &mut *out;
    if st.attr & 1 == 0 { return; }
    let el = (now.saturating_sub(t0) / 1000) as u32;
    if BOOT_PLAY.load(Ordering::Relaxed) {
        let Ok(seq) = BOOT_SEQ.try_lock() else { return };
        let Some(s) = seq.clone() else { return };
        drop(seq);
        if s.id != id { return; }

        if st.buttons & 0xFFFF != 0 || st.lx.abs() > 12000 || st.ly.abs() > 12000 {
            BOOT_PLAY.store(false, Ordering::Relaxed);
            say("chemin automatique : tu as touché la manette, la main te revient".into());
            return;
        }
        let el = el.saturating_sub(BOOT_SLACK_MS);
        let last = s.ev.last().map_or(0, |e| e.0);
        let (b, lx, ly) = if el <= last + 200 {
            s.ev.iter().rev().find(|e| e.0 <= el).map_or((0, 0, 0), |e| (e.1, e.2, e.3))
        } else if el > last + 6000 && el < last + 90_000 {

            let lb = s.ev.iter().rev().find(|e| e.1 != 0).map_or(0, |e| e.1);
            if (el - last - 6000) % 3000 < 100 { (lb, 0, 0) } else { (0, 0, 0) }
        } else { (0, 0, 0) };
        for i in 0..n as usize {
            let e = &mut *out.add(i);
            e.buttons = b; e.lx = lx; e.ly = ly;
        }
        return;
    }

    let Ok(mut rec) = BOOT_REC.try_lock() else { return };
    let active = st.buttons != 0 || st.lx.abs() > 6000 || st.ly.abs() > 6000;

    if rec.is_none() && active { *rec = Some(Seq { id, ev: Vec::new() }); }
    if let Some(r) = rec.as_mut() {
        if r.id != id { return; }
        let (lx, ly) = (if st.lx.abs() > 2500 { st.lx } else { 0 }, if st.ly.abs() > 2500 { st.ly } else { 0 });
        let changed = r.ev.last().map_or(true, |e| e.1 != st.buttons || (e.2 - lx).abs() > 1200 || (e.3 - ly).abs() > 1200);
        if changed && r.ev.len() < 20000 { r.ev.push((el, st.buttons, lx, ly)); }
    }
}

fn boot_first_live() {
    if FIRST_LIVE.swap(true, Ordering::Relaxed) { return; }
    let training = unsafe { smash::app::smashball::is_training_mode() };
    let el = (now_us().saturating_sub(BOOT_T0.load(Ordering::Relaxed)) / 1000) as u32;
    if BOOT_PLAY.swap(false, Ordering::Relaxed) {
        if training {
            crate::input::LAB_ON.store(true, Ordering::Relaxed);

            let kept = crate::input::LAB_MODE.load(Ordering::Relaxed);
            if kept != 4 && kept != 5 { crate::input::LAB_MODE.store(2, Ordering::Relaxed); }
            crate::log!("[kazuyabot] chemin : arrivé en entraînement tout seul ({:.0} s après le lancement) : LABO ACTIVÉ (comme ZR) : {}", el as f32 / 1000.0,
                        crate::input::lab_mode_name(crate::input::LAB_MODE.load(Ordering::Relaxed)));
        } else {
            crate::log!("[kazuyabot] chemin : arrivé en match tout seul ({:.0} s après le lancement) : la revanche auto enchaîne les parties", el as f32 / 1000.0);
        }
        return;
    }
    let rec = BOOT_REC.lock().ok().and_then(|mut r| r.take());
    if let Some(r) = rec {

        if !training && !r.ev.is_empty() && el < 240_000 && BOOT_SEQ.lock().map_or(true, |s| s.is_none()) {
            crate::log!("[kazuyabot] chemin : tes menus du lancement jusqu'au match enregistrés ({} changements, {:.1} s) : au prochain lancement, il y va tout seul, puis la revanche auto enchaîne",
                        r.ev.len(), el as f32 / 1000.0);
            crate::log::write_async(BOOT_FILE.to_string(), seq_text(&r));
        }
    }
}

pub fn load() {
    if let Some(b) = std::fs::read_to_string(BOOT_FILE).ok().and_then(|t| parse_seq(&t)) {
        crate::log!("[kazuyabot] chemin vers le labo relu ({} changements, {:.1} s) : je vais tout seul en entraînement (tiens un bouton 1,5 s pour reprendre la main)",
                    b.ev.len(), b.ev.last().map_or(0, |e| e.0) as f32 / 1000.0);
        let st = stretch(&b);
        crate::log!("[kazuyabot] chemin vers le labo : rejoué plus lentement entre les appuis ({:.1} s au lieu de {:.1} s)",
                    st.ev.last().map_or(0, |e| e.0) as f32 / 1000.0, b.ev.last().map_or(0, |e| e.0) as f32 / 1000.0);
        if let Ok(mut s) = BOOT_SEQ.lock() { *s = Some(st); }
        BOOT_PLAY.store(true, Ordering::Relaxed);
    } else {
        crate::log!("[kazuyabot] chemin : pas encore enregistré : va toi-même jusqu'à un match Versus (7 min, 3 vies, Terry CPU) au lancement, je l'enregistre");
    }
    let Ok(txt) = std::fs::read_to_string(FILE) else { return };
    let mut lines = txt.lines();
    let Some(id) = lines.next().and_then(|l| u32::from_str_radix(l.trim().trim_start_matches("0x"), 16).ok()) else { return };
    let ev: Vec<(u32, u64, i32, i32)> = lines.filter_map(|l| {
        let v: Vec<&str> = l.split_whitespace().collect();
        if v.len() != 4 { return None; }
        Some((v[0].parse().ok()?, u64::from_str_radix(v[1], 16).ok()?, v[2].parse().ok()?, v[3].parse().ok()?))
    }).collect();
    if ev.is_empty() { return; }
    crate::log!("[kazuyabot] revanche auto : séquence des menus relue ({} changements, {:.1} s)", ev.len(), ev.last().map_or(0, |e| e.0) as f32 / 1000.0);
    if let Ok(mut s) = SEQ.lock() { *s = Some(Seq { id, ev }); }
}
fn save(s: &Seq) {
    let mut t = format!("{:x}\n", s.id);
    for e in &s.ev { t.push_str(&format!("{} {:x} {} {}\n", e.0, e.1, e.2, e.3)); }
    crate::log::write_async(FILE.to_string(), t);
}

static STOPPED: AtomicBool = AtomicBool::new(false);
fn active() -> bool {
    !STOPPED.load(Ordering::Relaxed) && (ARMED.load(Ordering::Relaxed)
        || (crate::input::OPP_IS_CPU.load(Ordering::Relaxed) == 1 && crate::input::AUTO_MODE.load(Ordering::Relaxed)))
}
fn replaying() -> bool { active() && SEQ.lock().map_or(false, |s| s.is_some()) }
static REPLAYED: AtomicBool = AtomicBool::new(false);
static HOLD_SINCE: AtomicU64 = AtomicU64::new(0);

pub fn note_results() {
    if ENDED_AT.load(Ordering::Relaxed) == 0 {
        ENDED_AT.store(now_us(), Ordering::Relaxed);
        if let Ok(mut r) = REC.lock() { *r = None; }
        let rep = replaying();
        REPLAYED.store(rep, Ordering::Relaxed);
        if active() {
            crate::log!("[kazuyabot] revanche auto : partie finie, {}", if rep { "je relance la partie (ta séquence)" } else { "fais les menus jusqu'au prochain match, j'enregistre" });
        }
    }
}

pub fn note_live() {
    boot_first_live();
    let t0 = ENDED_AT.swap(0, Ordering::Relaxed);
    if t0 == 0 { return; }
    if REPLAYED.swap(false, Ordering::Relaxed) {
        let n = RESTARTS.fetch_add(1, Ordering::Relaxed) + 1;
        let (on, off, tries) = (R_ON.swap(0, Ordering::Relaxed), R_OFF.swap(0, Ordering::Relaxed), RETRIES.swap(0, Ordering::Relaxed));
        R_OTHER.store(0, Ordering::Relaxed);
        crate::log!("[kazuyabot] revanche auto : partie n°{} relancée par le bot{}{}", n,
                    if off > 0 { format!(" (manette endormie : lue pas branchée {} fois sur {}, rejeu forcé)", off, on + off) } else { String::new() },
                    if tries > 0 { format!(" (séquence rejouée {} fois de plus)", tries) } else { String::new() });
        return;
    }

    let rec = REC.lock().ok().and_then(|mut r| r.take());
    let dur = (now_us().saturating_sub(t0) / 1000) as u32;
    match rec {
        Some(r) if !r.ev.is_empty() && dur < 60_000 => {
            crate::log!("[kazuyabot] revanche auto : tes menus d'un match au suivant enregistrés tout seuls ({} changements, {:.1} s, manette {:#x}) : c'est ce qu'il refera en boucle",
                        r.ev.len(), r.ev.last().map_or(0, |e| e.0) as f32 / 1000.0, r.id);
            save(&r);
            if let Ok(mut s) = SEQ.lock() { *s = Some(r); }
        }
        _ => {}
    }
}

unsafe fn after_read(out: *mut NpadState, n: i32, id: *const u32) {
    if out.is_null() || id.is_null() || n <= 0 { return; }
    if !FIRST_LIVE.load(Ordering::Relaxed) { boot_read(out, n, *id); return; }
    let t0 = ENDED_AT.load(Ordering::Relaxed);
    if t0 == 0 { return; }
    let id = *id;
    let st = &mut *out;
    let el = ((now_us().saturating_sub(t0)) / 1000) as u32;

    let seq_id = if REPLAYED.load(Ordering::Relaxed) { SEQ.try_lock().ok().and_then(|s| s.as_ref().map(|q| q.id)) } else { None };
    let mine = seq_id == Some(id);
    if mine { if st.attr & 1 == 0 { R_OFF.fetch_add(1, Ordering::Relaxed); } else { R_ON.fetch_add(1, Ordering::Relaxed); } }
    else if seq_id.is_some() && st.attr & 1 != 0 { R_OTHER.store(id as u64 + 1, Ordering::Relaxed); }
    if st.attr & 1 == 0 {
        if !mine { return; }
        for i in 0..n as usize { (*out.add(i)).attr |= 1; }
    }
    let seq = match SEQ.try_lock() { Ok(s) => s, Err(_) => return };
    let cur = if REPLAYED.load(Ordering::Relaxed) { seq.clone() } else { None };
    drop(seq);
    match cur.as_ref() {
        None => {

            let Ok(mut rec) = REC.try_lock() else { return };
            let active = st.buttons != 0 || st.lx.abs() > 6000 || st.ly.abs() > 6000;
            if rec.is_none() && active { *rec = Some(Seq { id, ev: Vec::new() }); }
            if let Some(r) = rec.as_mut() {
                if r.id != id { return; }
                let (lx, ly) = (if st.lx.abs() > 6000 { st.lx } else { 0 }, if st.ly.abs() > 6000 { st.ly } else { 0 });
                let changed = r.ev.last().map_or(true, |e| e.1 != st.buttons || (e.2 - lx).abs() > 4000 || (e.3 - ly).abs() > 4000);
                if changed && r.ev.len() < 4000 { r.ev.push((el, st.buttons, lx, ly)); }
            }
        }
        Some(s) => {
            if s.id != id { return; }

            let inj = (INJ_B.load(Ordering::Relaxed), INJ_X.load(Ordering::Relaxed) as i32, INJ_Y.load(Ordering::Relaxed) as i32);
            let is_inj = st.buttons == inj.0 && (st.lx - inj.1).abs() < 2000 && (st.ly - inj.2).abs() < 2000;
            let user = !is_inj && (st.buttons & 0xFFFF & !inj.0 != 0 || ((st.lx.abs() > 12000 || st.ly.abs() > 12000) && inj.1 == 0 && inj.2 == 0));
            let streak = if user { USER_N.fetch_add(1, Ordering::Relaxed) + 1 } else { USER_N.store(0, Ordering::Relaxed); 0 };

            if streak >= 40 {
                USER_N.store(0, Ordering::Relaxed);
                REPLAYED.store(false, Ordering::Relaxed);
                ENDED_AT.store(0, Ordering::Relaxed);
                say(format!("tu tiens la manette (boutons {:#x}, stick {} / {}) : la main te revient (la revanche automatique reprendra à la prochaine fin de partie)", st.buttons & 0xFFFF, st.lx, st.ly));
                return;
            }
            let last = s.ev.last().map_or(0, |e| e.0);

            if el > last + 20_000 {
                ENDED_AT.store(now_us(), Ordering::Relaxed);
                let k = RETRIES.fetch_add(1, Ordering::Relaxed) + 1;
                say(format!("pas relancée 20 s après la fin de la séquence : je la rejoue du début (essai n°{}) | manette de la séquence {:#x} lue branchée {} fois, pas branchée {} fois{}",
                            k + 1, s.id, R_ON.swap(0, Ordering::Relaxed), R_OFF.swap(0, Ordering::Relaxed),
                            match R_OTHER.swap(0, Ordering::Relaxed) { 0 => String::new(), x => format!(" ; autre manette branchée : {:#x}", x - 1) }));
                return;
            }
            let (b, lx, ly) = if el <= last + 200 {
                s.ev.iter().rev().find(|e| e.0 <= el).map_or((0, 0, 0), |e| (e.1, e.2, e.3))
            } else if el > last + 8000 {

                let lb = s.ev.iter().rev().find(|e| e.1 != 0).map_or(0, |e| e.1);
                if (el - last - 8000) % 3000 < 100 { (lb, 0, 0) } else { (0, 0, 0) }
            } else { (0, 0, 0) };
            INJ_B.store(b, Ordering::Relaxed); INJ_X.store(lx as i64, Ordering::Relaxed); INJ_Y.store(ly as i64, Ordering::Relaxed);
            for i in 0..n as usize {
                let e = &mut *out.add(i);
                e.buttons = b; e.lx = lx; e.ly = ly;
            }
        }
    }
}

macro_rules! hid_hooks {
    ($( $hook:ident, $next:ident, $sym:literal, $plural:expr ; )*) => {
        $(
            static $next: AtomicUsize = AtomicUsize::new(0);
            unsafe extern "C" fn $hook(a: *mut NpadState, b: usize, c: usize) -> i32 {
                let next = $next.load(Ordering::Relaxed);
                if $plural {
                    let f: unsafe extern "C" fn(*mut NpadState, i32, *const u32) -> i32 = std::mem::transmute(next);
                    let r = f(a, b as i32, c as *const u32);
                    after_read(a, r.min(b as i32), c as *const u32);
                    r
                } else {
                    let f: unsafe extern "C" fn(*mut NpadState, *const u32) = std::mem::transmute(next);
                    f(a, b as *const u32);
                    after_read(a, 1, b as *const u32);
                    0
                }
            }
        )*
        pub fn install() {
            let mut done = Vec::new();
            $(
                unsafe {
                    let mut addr: usize = 0;
                    skyline::nn::ro::LookupSymbol(&mut addr, concat!($sym, "\0").as_ptr());
                    if addr != 0 {
                        skyline::hooks::A64HookFunction(addr as *const skyline::libc::c_void, $hook as *const skyline::libc::c_void,
                                                        $next.as_ptr() as *mut *mut skyline::libc::c_void);
                        if $next.load(Ordering::Relaxed) != 0 { done.push(stringify!($hook)); }
                    }
                }
            )*
            crate::log!("[kazuyabot] revanche auto : lecture de la manette dans les menus détournée ({}) : {}", done.len(), done.join(", "));
        }
    };
}

hid_hooks! {
    full_n, NEXT_FULL_N, "_ZN2nn3hid13GetNpadStatesEPNS0_16NpadFullKeyStateEiRKj", true;
    hand_n, NEXT_HAND_N, "_ZN2nn3hid13GetNpadStatesEPNS0_17NpadHandheldStateEiRKj", true;
    dual_n, NEXT_DUAL_N, "_ZN2nn3hid13GetNpadStatesEPNS0_16NpadJoyDualStateEiRKj", true;
    full_1, NEXT_FULL_1, "_ZN2nn3hid12GetNpadStateEPNS0_16NpadFullKeyStateERKj", false;
    hand_1, NEXT_HAND_1, "_ZN2nn3hid12GetNpadStateEPNS0_17NpadHandheldStateERKj", false;
    dual_1, NEXT_DUAL_1, "_ZN2nn3hid12GetNpadStateEPNS0_16NpadJoyDualStateERKj", false;
}
