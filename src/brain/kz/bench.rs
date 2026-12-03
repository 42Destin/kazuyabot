
use crate::brain::kz::cmd::{self, Cmd, Ctx as ICtx};
use crate::brain::kz::data::{self, K};
use crate::brain::kz::plan::{self, Ap, KCand};
use crate::brain::kz::{play, EarlyKind, KzBrain};
use crate::brain::phases::{self, Ctx, Plan};
use crate::game_state::FighterSnapshot;
use crate::input::BotInput;
use smash::lib::lua_const::*;

pub const ROUTES: &[(&[K], &[u32])] = &[

    (&[K::Ewgf, K::Nair], &[0, 20, 40, 60]),
    (&[K::Ewgf, K::Nair, K::Ewgf], &[0, 20, 40, 60]),
    (&[K::CrouchJab, K::Ewgf], &[0, 30, 60, 90]),
    (&[K::CrouchJab, K::CrouchJab, K::Ewgf], &[0, 30, 60]),

    (&[K::CrouchJab, K::CrouchJab, K::DFtilt1, K::Ewgf], &[0, 20, 40, 60]),
    (&[K::Jab12, K::Ewgf], &[0, 30, 60]),
    (&[K::DFtilt1, K::Ewgf], &[0, 40, 80]),
    (&[K::Utilt1, K::Ewgf], &[0, 40, 80]),
    (&[K::Grab, K::Ewgf], &[0, 30, 60, 90]),
    (&[K::Ewgf, K::CrouchJab, K::CrouchJab, K::Ewgf], &[0, 15, 30]),
    (&[K::Nair, K::Ewgf], &[0, 30, 60]),
    (&[K::Ewgf, K::Nair, K::Dgf], &[20, 40, 60]),
    (&[K::Dgf, K::Nair], &[0, 30, 60]),
    (&[K::Dgf, K::Ewgf], &[0, 40, 80]),
    (&[K::DevilFist, K::Nair], &[0, 30, 60]),
    (&[K::Wgf, K::Ewgf], &[0, 40, 80]),
    (&[K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::Ewgf], &[0, 20]),

    (&[K::Ewgf, K::Usmash], &[80, 100, 120]),
    (&[K::Ewgf, K::WingsAir], &[80, 100, 120]),
    (&[K::CrouchJab, K::Ewgf, K::Usmash], &[80, 100, 120]),
    (&[K::CrouchJab, K::CrouchJab, K::Ewgf, K::Usmash], &[70, 90]),
    (&[K::Grab, K::Ewgf, K::Usmash], &[80, 100]),
    (&[K::Ewgf, K::Nair, K::Ewgf, K::Usmash], &[40, 60, 80]),
    (&[K::Dgf, K::Fsmash], &[60, 80, 100]),

    (&[K::CrouchJab, K::CrouchJab, K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::Dgf, K::Ewgf, K::Usmash], &[0, 20, 40]),
    (&[K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::Ewgf, K::Usmash], &[0, 20, 40]),
    (&[K::Grab, K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::Ewgf, K::Usmash], &[0, 20]),
];

pub const NAIR_ROUTES: &[(&[K], &[u32])] = &[

    (&[K::Ewgf, K::Nair, K::Ewgf], &[20, 30, 10, 40, 0, 50]),

    (&[K::CrouchJab, K::Ewgf, K::Nair, K::DevilFist, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[50, 45, 55, 40, 60, 35, 65, 70]),
    (&[K::CrouchJab, K::Ewgf, K::Usmash], &[100, 95, 105, 90, 110, 85, 115, 120, 80, 125]),

    (&[K::Ewgf, K::Nair, K::DevilFist, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[60, 55, 65, 50, 70, 45, 75]),
    (&[K::CrouchJab, K::CrouchJab, K::Ewgf, K::Nair, K::DevilFist, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[50, 55, 45, 60, 40]),
    (&[K::Dgf, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[70, 80, 90, 60]),

    (&[K::Grab, K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::DevilFist, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[0, 10]),
    (&[K::Ewgf, K::CrouchJab, K::CrouchJab, K::Ewgf, K::Nair, K::DevilFist, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[0, 10, 20]),

    (&[K::Ewgf, K::Nair, K::DevilFist], &[60, 55, 65, 50, 70, 45, 75, 40, 35, 30]),
    (&[K::Ewgf, K::Nair, K::Utilt1], &[0, 15, 30, 45]),
    (&[K::Ewgf, K::Nair, K::CrouchJab], &[0, 15, 30]),
    (&[K::Dgf, K::Nair], &[0, 20, 40, 60]),
    (&[K::DevilFist, K::Nair], &[0, 30, 60]),
    (&[K::Utilt1, K::Nair], &[0, 20, 40]),
    (&[K::Nair, K::Ewgf], &[0, 20, 40, 60]),
    (&[K::Nair, K::Utilt1], &[0, 20, 40]),
    (&[K::Nair, K::DevilFist], &[20, 40, 60]),
    (&[K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::Ewgf], &[0, 10, 20]),
    (&[K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::DevilFist], &[0, 10, 20]),

    (&[K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::Ewgf, K::Usmash], &[0, 20, 40]),
    (&[K::CrouchJab, K::CrouchJab, K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::DevilFist, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[0, 20, 40]),
    (&[K::Grab, K::Ewgf, K::Nair, K::Ewgf, K::Nair, K::Ewgf, K::Usmash], &[0, 20]),
    (&[K::Ewgf, K::Nair, K::Ewgf, K::Usmash], &[40, 60, 80]),
];

pub fn route_name(seq: &[K]) -> String {
    seq.iter().map(|k| if *k == K::Grab { "grab, dthrow".to_string() } else { data::get(*k).name.to_string() }).collect::<Vec<_>>().join(" > ")
}

fn start_gap(k: K) -> f32 {
    match k {
        K::CrouchJab => 11.0, K::Jab12 | K::Utilt1 | K::Grab => 9.0, K::DFtilt1 | K::Dgf => 12.0,
        K::Ewgf => 10.0, K::Nair => 14.0, K::DevilFist => 16.0, K::Wgf => 18.0, _ => 11.0,
    }
}

pub fn is_jab(k: K) -> bool { matches!(k, K::Jab1 | K::Jab12 | K::FlashPunch) || data::get(k).name.starts_with("jab") }

fn demo_routes(kz: &KzBrain) -> Vec<Mission> {
    static CACHE: std::sync::Mutex<Vec<&'static [K]>> = std::sync::Mutex::new(Vec::new());
    let mut out: Vec<Mission> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for d in kz.combo_demos.iter().rev() {

        let seq: Vec<K> = d.moves.iter().filter_map(|m| data::MOVES.iter().find(|x| x.name == m.0).map(|x| if x.id == K::Wgf { K::Ewgf } else { x.id })).collect();
        if seq.len() != d.moves.len() || seq.len() < 3 { continue; }

        let jab_at = seq.iter().position(|k| is_jab(*k)).unwrap_or(seq.len());
        let seq: Vec<K> = seq[..jab_at].to_vec();
        if seq.len() < 3 { continue; }
        let mut ok_len = 1;
        for j in 1..seq.len() {
            let crumple = seq[..j].iter().any(|k| matches!(k, K::Dgf | K::DevilFist)) && d.moves[j].1 <= 75;
            if d.moves[j].3 || crumple { ok_len = j + 1; } else { break; }
        }
        if ok_len < 3 { continue; }
        let seq = seq[..ok_len].to_vec();

        if seq.iter().skip(1).any(|k| *k == K::Grab) { continue; }

        if seq.windows(2).any(|w| w[0] == K::Nair && w[1] == K::Du) { continue; }

        let seq: Vec<K> = { let mut v = seq.clone(); for k in 1..v.len() { if v[k - 1] == K::Nair && v[k] == K::Dgf { v[k] = K::DevilFist; } } v };
        if seq.windows(2).any(|w| matches!(w[0], K::Dgf | K::DevilFist) && !matches!(w[1], K::DBtilt | K::DFtilt1 | K::Ewgf | K::Du)) { continue; }
        let pct = ((d.moves[0].4 / 5.0).round() * 5.0).max(0.0) as u32;
        let Ok(mut cache) = CACHE.lock() else { continue };
        let st: &'static [K] = match cache.iter().find(|c| ***c == seq[..]) { Some(c) => *c, None => { let l: &'static [K] = Box::leak(seq.into_boxed_slice()); cache.push(l); l } };
        let m = Mission::Route { seq: st, pct, tries: 0, streak: 0, okc: 0, best: 0, nostart: 0, prior: false };
        let name = m.name();
        if seen.contains(&name) || kz.demo_bad.contains(&name) { continue; }
        seen.push(name);
        out.push(m);
        if out.len() >= 16 { break; }
    }
    out
}

pub const FERPS_OFFS: [f32; 5] = [-30.0, -15.0, 0.0, 15.0, 30.0];
fn ferps_parts(code: u32) -> (usize, u32) { (((code / 1000) % 10) as usize, code % 1000) }

pub const DI_ROUTES: &[(&[K], &[u32])] = &[

    (&[K::Ewgf, K::Nair, K::DevilFist, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[45, 50, 55, 60, 65, 70, 75]),
    (&[K::CrouchJab, K::Ewgf, K::Nair, K::DevilFist, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[35, 40, 45, 50, 55, 60]),
    (&[K::Grab, K::Ewgf, K::Nair, K::DevilFist, K::DBtilt, K::DFtilt1, K::Ewgf, K::Usmash], &[20, 30, 40]),
    (&[K::Ewgf, K::Nair, K::Ewgf], &[20, 30, 40, 50]),
];
pub const DI_TRIES: u32 = 6;

pub static DI_TAB: std::sync::Mutex<Vec<(String, u32, u8, u32, u32, u32)>> = std::sync::Mutex::new(Vec::new());
fn di_missions() -> Vec<Mission> {
    let mut v = Vec::new();
    for (seq, pcts) in DI_ROUTES { for p in pcts.iter() { v.push(Mission::Route { seq, pct: *p, tries: 0, streak: 0, okc: 0, best: 0, nostart: 0, prior: false }); } }
    v
}

pub fn di_tab_note(route: &str, pct: u32, di: u8, nair_ok: bool, full: bool) -> String {
    let Ok(mut t) = DI_TAB.lock() else { return String::new() };
    match t.iter_mut().find(|r| r.0 == route && r.1 == pct && r.2 == di) {
        Some(r) => { r.3 += 1; r.4 += nair_ok as u32; r.5 += full as u32; }
        None => t.push((route.to_string(), pct, di, 1, nair_ok as u32, full as u32)),
    }
    di_tab_line(&t, route, pct)
}
fn di_tab_line(t: &[(String, u32, u8, u32, u32, u32)], route: &str, pct: u32) -> String {
    let mut cells: Vec<String> = Vec::new();
    for di in [1u8, 2, 3, 4, 0] {
        if let Some(r) = t.iter().find(|r| r.0 == route && r.1 == pct && r.2 == di) {
            cells.push(format!("DI {} : nair {}/{}, entier {}/{}", if di == 0 { "pas lue" } else { crate::brain::kz::di_name(di) }, r.4, r.3, r.5, r.3));
        }
    }
    cells.join(" ; ")
}

pub fn di_dead(route: &str, pct: u32) -> bool {
    let Ok(t) = DI_TAB.lock() else { return false };
    let (n, full) = t.iter().filter(|r| r.0 == route && r.1 == pct).fold((0, 0), |a, r| (a.0 + r.3, a.1 + r.5));
    n >= 18 && full == 0
}

pub fn di_tab_good() -> Vec<String> {
    let Ok(t) = DI_TAB.lock() else { return Vec::new() };
    t.iter().filter(|r| r.3 >= 6 && r.5 * 10 >= r.3 * 7)
        .map(|r| format!("{} à {} % DI {} : {}/{}", r.0, r.1, if r.2 == 0 { "pas lue" } else { crate::brain::kz::di_name(r.2) }, r.5, r.3)).collect()
}

pub fn di_tab_all() -> Vec<String> {
    let Ok(t) = DI_TAB.lock() else { return Vec::new() };
    let mut keys: Vec<(String, u32)> = Vec::new();
    for r in t.iter() { if !keys.contains(&(r.0.clone(), r.1)) { keys.push((r.0.clone(), r.1)); } }
    keys.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    keys.iter().map(|(n, p)| format!("{} à {} % | {}", n, p, di_tab_line(&t, n, *p))).collect()
}

fn nair_missions() -> Vec<Mission> {
    let mut v = Vec::new();
    for (seq, pcts) in NAIR_ROUTES { for p in pcts.iter() { v.push(Mission::Route { seq, pct: *p, tries: 0, streak: 0, okc: 0, best: 0, nostart: 0, prior: false }); } }
    v
}

pub const NIGHT_ROUTES: &[(&[K], &[u32])] = &[
    (&[K::Grab, K::Ewgf, K::Nair], &[0, 10, 20, 30]),
    (&[K::Ewgf, K::Nair, K::Nair], &[0, 10, 20]),
    (&[K::Dgf, K::Fsmash], &[65, 70, 75]),
    (&[K::Ewgf, K::CrouchJab, K::CrouchJab, K::CrouchJab, K::CrouchJab], &[0, 20, 40]),
    (&[K::DBtilt, K::DFtilt1, K::Ewgf], &[0, 30, 60, 90]),
    (&[K::DFtilt1, K::Ewgf, K::Usmash], &[80, 100]),
    (&[K::Grab, K::Ewgf, K::WingsAir], &[90, 110]),
];

pub static NIGHT_EXTRA: std::sync::Mutex<Vec<(&'static [K], u32)>> = std::sync::Mutex::new(Vec::new());

pub fn set_night_extra(kz: &KzBrain) {
    let mut v: Vec<(&'static [K], u32)> = Vec::new();
    for r in kz.links.rows.iter().filter(|r| r.0 == kz.opp_name && r.3 >= 3 && r.4 * 10 < r.3 * 8) {
        let a = data::MOVES.iter().find(|m| m.name == r.1).map(|m| m.id);
        let b = data::MOVES.iter().find(|m| m.name == r.2).map(|m| m.id);
        if let (Some(a), Some(b)) = (a, b) {
            if matches!(a, K::Jab1 | K::Jab12 | K::FlashPunch | K::Ftilt | K::SpinDemon | K::Csk | K::HeavensDoor) { continue; }
            let seq: &'static [K] = Box::leak(vec![a, b].into_boxed_slice());
            for p in [0u32, 30, 60] { v.push((seq, p)); }
        }
        if v.len() >= 60 { break; }
    }
    crate::log!("[kazuyabot] labo NUIT : {} enchaînements vus en match qui ratent encore sur {} ajoutés au travail", v.len() / 3, kz.opp_name);
    if let Ok(mut n) = NIGHT_EXTRA.lock() { *n = v; }

    const STARTS: [K; 8] = [K::Ewgf, K::CrouchJab, K::Utilt1, K::Grab, K::Nair, K::Dgf, K::DevilFist, K::Dtilt];
    const NEXTS: [K; 12] = [K::Ewgf, K::Nair, K::Fair, K::Bair, K::Uair, K::Utilt1, K::CrouchJab, K::Usmash, K::Dsmash, K::Fsmash, K::Dgf, K::WingsAir];
    let known = |a: K, b: K| kz.links.rows.iter().any(|r| r.0 == kz.opp_name && r.1 == data::get(a).name && r.2 == data::get(b).name);
    let mut ex: Vec<(&'static [K], u32)> = Vec::new();
    let h = (kz.opp_name.len() as u64).wrapping_mul(2654435761);
    'outer: for (i, a) in STARTS.iter().enumerate() {
        for (j, b) in NEXTS.iter().enumerate() {
            if a == b || known(*a, *b) { continue; }
            let seq: &'static [K] = Box::leak(vec![*a, *b].into_boxed_slice());
            let p = [0u32, 30, 60, 90][((h as usize) + i * 7 + j * 3) % 4];
            ex.push((seq, p));
            if ex.len() >= 60 { break 'outer; }
        }
    }
    crate::log!("[kazuyabot] labo NUIT : {} enchaînements jamais essayés sur {} à explorer en fin de tour (~1 h)", ex.len(), kz.opp_name);
    if let Ok(mut n) = NIGHT_EXPLORE.lock() { *n = ex; }
}
pub static NIGHT_EXPLORE: std::sync::Mutex<Vec<(&'static [K], u32)>> = std::sync::Mutex::new(Vec::new());
const REC_CELLS: usize = 100;

pub static SET_ASIDE: std::sync::Mutex<Vec<(String, u32)>> = std::sync::Mutex::new(Vec::new());
fn night_missions() -> Vec<Mission> {
    let mut v = nair_missions();
    let mut names: Vec<String> = v.iter().map(|m| m.name()).collect();
    let mut add = |m: Mission, v: &mut Vec<Mission>, names: &mut Vec<String>| { let nm = m.name(); if !names.contains(&nm) { names.push(nm); v.push(m); } };
    for m in route_missions() { add(m, &mut v, &mut names); }
    for (seq, pcts) in NIGHT_ROUTES { for p in pcts.iter() { add(Mission::Route { seq, pct: *p, tries: 0, streak: 0, okc: 0, best: 0, nostart: 0, prior: false }, &mut v, &mut names); } }

    for p in [50u32, 60, 70] { add(Mission::Footstool { pct: 500 + p, tries: 0, streak: 0, okc: 0, nostart: 0, prior: false }, &mut v, &mut names); }

    for p in [40u32, 50, 60] { add(Mission::Footstool { pct: 700 + p, tries: 0, streak: 0, okc: 0, nostart: 0, prior: false }, &mut v, &mut names); }

    for p in [50u32, 60, 70, 80] { add(Mission::Footstool { pct: 600 + p, tries: 0, streak: 0, okc: 0, nostart: 0, prior: false }, &mut v, &mut names); }
    if let Ok(x) = NIGHT_EXTRA.lock() {
        for (seq, p) in x.iter() { add(Mission::Route { seq, pct: *p, tries: 0, streak: 0, okc: 0, best: 0, nostart: 0, prior: false }, &mut v, &mut names); }
    }

    if let Ok(x) = NIGHT_EXPLORE.lock() {
        for (seq, p) in x.iter() { add(Mission::Route { seq, pct: *p, tries: 0, streak: 0, okc: 0, best: 0, nostart: 0, prior: false }, &mut v, &mut names); }
    }
    v
}

fn route_missions() -> Vec<Mission> {
    let mut v = Vec::new();
    for (seq, pcts) in ROUTES { for p in pcts.iter() { v.push(Mission::Route { seq, pct: *p, tries: 0, streak: 0, okc: 0, best: 0, nostart: 0, prior: false }); } }

    for p in [60u32, 100, 130] { v.push(Mission::Footstool { pct: p, tries: 0, streak: 0, okc: 0, nostart: 0, prior: false }); }

    for pos in 0..FERPS_OFFS.len() as u32 { for p in [40u32, 60, 80, 100] { v.push(Mission::Footstool { pct: 10000 + pos * 1000 + p, tries: 0, streak: 0, okc: 0, nostart: 0, prior: false }); } }
    v
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Prep { Stand, Crouch, Near(f32), NearPrecise(f32) }

#[derive(Clone, Debug)]
#[allow(dead_code)]
enum Mission {

    Input { cm: Cmd, k: K, ctx: ICtx, need: u32, tries: u32, streak: u32 },
    Cdc { kind: EarlyKind, cands: Vec<(usize, usize)>, ci: usize, fails: u32, tries: u32, streak: u32 },

    Dthrow { faf: u32, tested: Vec<(u32, i32)>, chosen: Option<u32>, confirm: u32, tries: u32, misses: u32 },

    Infinite { from: u32, wait: u32, stage: u8, tries: u32, streak: u32, best: u32, whiffs: u32 },
    Reach { mv: K, d: f32, hit: Option<f32>, miss: Option<f32>, tries: u32 },

    EwgfNair { next: K, tries: u32, streak: u32, misses: u32, skipped: u32 },

    Route { seq: &'static [K], pct: u32, tries: u32, streak: u32, okc: u32, best: u32, nostart: u32, prior: bool },

    Footstool { pct: u32, tries: u32, streak: u32, okc: u32, nostart: u32, prior: bool },

    Combos { until: u64 },
}

fn kz_from0() -> u32 { 0 }

const INF_RANGES: (u32, u32, u8, u32, u8) = (0, 11, 7, 5, 3);
const INF_MIN_WAIT: u32 = 6;
const INF_MIN_ANGLE: u8 = 3;

const INF_PCTS: [f32; 8] = [0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 90.0, 130.0];

const INF_MAX_CDC: u32 = 8;
const INF_MAX_LINKS: u32 = 15;
fn inf_cell(f: u32, w: u32, s: u8, d: u32, p: u8) -> u32 { f.min(15) | (w.min(15) << 4) | ((s.min(7) as u32) << 8) | (d.min(7) << 11) | ((p.min(3) as u32) << 14) }
fn inf_parts(c: u32) -> (u32, u32, u8, u32, u8) { (c & 15, (c >> 4) & 15, ((c >> 8) & 7) as u8, (c >> 11) & 7, ((c >> 14) & 3) as u8) }
fn inf_all() -> Vec<u32> {
    let r = INF_RANGES;
    let mut v = Vec::new();

    for p in 0..=r.4 { for d in 0..=r.3 { for s in INF_MIN_ANGLE..=r.2 { for w in INF_MIN_WAIT..=r.1 { for f in 0..=r.0 { v.push(inf_cell(f, w, s, d, p)); } } } } }
    v
}

fn inf_mark(tested: &mut Vec<u32>, pred: impl Fn((u32, u32, u8, u32, u8)) -> bool) {
    let mut seen = vec![false; 1 << 16];
    for t in tested.iter() { if (*t as usize) < seen.len() { seen[*t as usize] = true; } }
    for c in inf_all() { if !seen[c as usize] && pred(inf_parts(c)) { tested.push(c); } }
}

fn inf_next(center: u32, tested: &[u32]) -> Option<u32> {
    let (cf, cw, cs, cd, cp) = inf_parts(center);
    let mut seen = vec![false; 1 << 16];
    for t in tested { if (*t as usize) < seen.len() { seen[*t as usize] = true; } }
    inf_all().into_iter().filter(|c| !seen[*c as usize]).min_by_key(|c| {
        let (f, w, s, d, p) = inf_parts(*c);
        f.abs_diff(cf) + w.abs_diff(cw) + (s as u32).abs_diff(cs as u32) + d.abs_diff(cd) + (p as u32).abs_diff(cp as u32)
    })
}

fn inf_start() -> u32 { inf_cell(0, 7, 3, 0, 1) }

impl Mission {
    fn name(&self) -> String {
        match self {
            Mission::Input { cm, ctx, .. } => format!("{} {}", cm.name(), ctx.name()),
            Mission::Cdc { kind, .. } => format!("crouch dash cancel {}", kind_name(*kind)),
            Mission::Dthrow { .. } => "dthrow > EWGF à la frame près".into(),
            Mission::Infinite { .. } => "infini 2 crouch jabs > CDC > 2 crouch jabs".into(),
            Mission::Reach { mv, .. } => format!("portée réelle : {}", data::get(*mv).name),
            Mission::Combos { .. } => "entraînement aux combos (vrais combos sur le CPU)".into(),
            Mission::EwgfNair { next: K::CrouchJab, .. } => "EWGF > crouch jab (electric loop, à bas %)".into(),
            Mission::EwgfNair { .. } => "EWGF > nair (dash, saut complet, nair, fastfall)".into(),
            Mission::Route { seq, pct, .. } => format!("{} à {} %", route_name(seq), pct),
            Mission::Footstool { pct, .. } if *pct >= 1000 => { let (pi, p0) = ferps_parts(*pct); format!("EWGF > Ferps tech à {} % (départ {:+.0})", p0, FERPS_OFFS[pi.min(4)]) }
            Mission::Footstool { pct, .. } if (700..800).contains(pct) => format!("Wind God Step : sature > crouch dash hors de la plateforme > nair > DGF / EWGF (lui {} %)", pct - 700),
            Mission::Footstool { pct, .. } if (600..700).contains(pct) => format!("EWGF > footstool > nair > dsmash au rebord (lui {} %)", pct - 600),
            Mission::Footstool { pct, .. } if (500..600).contains(pct) => format!("EWGF > footstool > nair > fastfall > rage drive (Rage, lui {} %)", pct - 500),
            Mission::Footstool { pct, .. } => format!("EWGF > footstool à {} %", pct),
        }
    }
    fn prep(&self) -> Prep {
        match self {
            Mission::Input { ctx: ICtx::Crouch, .. } => Prep::Crouch,
            Mission::Input { .. } | Mission::Cdc { .. } => Prep::Stand,
            Mission::Dthrow { .. } => Prep::Near(10.0),
            Mission::Infinite { whiffs, .. } => Prep::Near(if *whiffs > 0 { 9.0 } else { 11.0 }),
            Mission::Reach { d, .. } => Prep::NearPrecise(*d),
            Mission::Combos { .. } => Prep::Stand,
            Mission::EwgfNair { .. } => Prep::Near(10.0),
            Mission::Route { seq, .. } => Prep::Near(start_gap(seq[0])),
            Mission::Footstool { pct, .. } if (700..800).contains(pct) => Prep::Near(13.0),
            Mission::Footstool { .. } => Prep::Near(10.0),
        }
    }
}

fn kind_name(k: EarlyKind) -> &'static str {
    match k { EarlyKind::Crouch => "accroupi", EarlyKind::Dash => "en dash (wavedash)", EarlyKind::Back => "en backdash", EarlyKind::Stand => "debout (arrêt net)" }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum St { Prep, Run, Pause, Done }

#[derive(Clone, Default, Debug)]
struct Obs {
    t0: u64,
    statuses: Vec<(u32, i32)>,

    hits: Vec<(u32, bool)>,
    last: i32,
    prev_pct: f32,
    prev_hs: bool,
    grabbed: bool,
    pct0: f32,
}
impl Obs {
    fn new(t0: u64, me: &FighterSnapshot, o: &FighterSnapshot) -> Self {
        Self { t0, statuses: vec![(0, me.status)], last: me.status, prev_pct: o.percent, prev_hs: o.in_hitstun() || o.frozen || !o.can_act, pct0: o.percent, ..Default::default() }
    }
    fn tick(&mut self, frame: u64, me: &FighterSnapshot, o: &FighterSnapshot) {
        let t = frame.saturating_sub(self.t0) as u32;
        if me.status != self.last { self.statuses.push((t, me.status)); self.last = me.status; }
        if o.percent > self.prev_pct + 0.3 { self.hits.push((t, self.prev_hs)); }
        if [*FIGHTER_STATUS_KIND_CATCH_PULL, *FIGHTER_STATUS_KIND_CATCH_WAIT].contains(&me.status) { self.grabbed = true; }
        self.prev_pct = o.percent;

        self.prev_hs = o.in_hitstun() || o.in_hitlag || o.frozen || !o.can_act;
    }
    fn first(&self, s: i32, after: u32) -> Option<u32> { self.statuses.iter().find(|(t, x)| *x == s && *t >= after).map(|(t, _)| *t) }
    fn names(&self) -> String {
        let v: Vec<String> = self.statuses.iter().take(14).map(|(t, s)| format!("{}@{}", cmd::status_name(*s), t)).collect();
        v.join(" > ")
    }
}

#[derive(Clone, Copy, Default, Debug)]
struct Att { phase: u8, t: u64, m: usize, fi: usize, before: [u32; 8], d: f32, links: u32, throw_t0: u64, crouch: u32, cj_seen: u32,

             hit_at: u64, geo: Option<(f32, f32, f32)>, prev_oy: f32,

             prev_mf: f32, in_pair: u32, rep_sent: u32,

             want: u32, cdcs: u32,

             nl: u32, lt: [u32; 12], lp: [f32; 12], quiet: u32, seek: u32,

             geo_link: u32,

             arm: Option<(u8, usize)> }

pub struct Bench {
    missions: Vec<Mission>,
    mi: usize,
    st: St,
    since: u64,
    ready: u32,
    stuck: u32,
    fwd: f32,
    plan: Plan,
    obs: Obs,
    att: Att,
    started: bool,
    pub notes: Vec<String>,
    pub save_wanted: bool,
    summary: Vec<String>,
    edge_noted: bool,

    human: crate::brain::lab::Hints,

    round: u32,

    validated: Vec<String>,

    pub play_normal: bool,

    rec_i: usize, rec_t0: u64, rec_phase: u8,

    reset_until: u64,

    opp: String,
    all_done: bool,
    check_done: bool,

    mode: u32,

    di_first: u8,
}

fn human_method(kind: EarlyKind, nn: u32, d: u8, at: u32) -> Option<(usize, usize)> {
    use crate::brain::kz::{EARLY_AT, EARLY_DEFS, EARLY_FRAMES};
    let (dx, dy): (i32, i32) = match d { 1 => (-1, -1), 2 => (0, -1), 3 => (1, -1), 4 => (-1, 0), 6 => (1, 0), 7 => (-1, 1), 8 => (0, 1), 9 => (1, 1), _ => return None };
    let sg = |v: f32| if v > 0.3 { 1 } else if v < -0.3 { -1 } else { 0 };
    let m = EARLY_DEFS.iter().enumerate()
        .filter(|(_, e)| sg(e.x) == dx && sg(e.y) == dy && !e.shield)
        .min_by_key(|(_, e)| ((e.neutral as i32 - nn as i32).abs(), if e.kind == kind { 0 } else { 1 }))
        .map(|(i, _)| i)?;
    let fi = (0..EARLY_FRAMES).min_by_key(|i| (EARLY_AT[*i] as i32 - at as i32).abs())?;
    crate::brain::kz::early_valid(m, EARLY_AT[fi]).then_some((m, fi))
}

impl Default for Bench { fn default() -> Self { Self::new() } }

fn n() -> BotInput { BotInput::neutral() }

impl Bench {
    pub fn new() -> Self { Self::with_hints(&crate::brain::lab::Hints::default()) }

    pub fn with_hints(h: &crate::brain::lab::Hints) -> Self {
        let mut b = Self::base();
        for m in b.missions.iter_mut() {
            match m {
                Mission::Dthrow { faf, .. } => { if let Some(f) = h.dthrow_faf { *faf = f.clamp(30, 70); } }
                Mission::Cdc { kind, cands, .. } => {
                    if let Some(&(_, nn, d, at)) = h.cdc.iter().find(|x| x.0 == *kind) {
                        if let Some(c) = human_method(*kind, nn, d, at) { *cands = vec![c]; }
                    }
                }
                _ => {}
            }
        }
        b.human = h.clone();
        b
    }

    fn base() -> Self {
        let missions = vec![
            Mission::Input { cm: Cmd::Ewgf, k: K::Ewgf, ctx: ICtx::Stand, need: 5, tries: 0, streak: 0 },

            Mission::Cdc { kind: EarlyKind::Dash, cands: Vec::new(), ci: 0, fails: 0, tries: 0, streak: 0 },
            Mission::Dthrow { faf: data::throw(data::KThrow::D).faf, tested: Vec::new(), chosen: None, confirm: 0, tries: 0, misses: 0 },
            Mission::Reach { mv: K::Ewgf, d: 0.0, hit: None, miss: None, tries: 0 },
            Mission::Reach { mv: K::CrouchJab, d: 0.0, hit: None, miss: None, tries: 0 },
            Mission::Reach { mv: K::Grab, d: 0.0, hit: None, miss: None, tries: 0 },
        ];

        let mut missions = missions;

        missions.insert(2, Mission::Infinite { from: kz_from0(), wait: 1, stage: 0, tries: 0, streak: 0, best: 0, whiffs: 0 });
        missions.insert(3, Mission::EwgfNair { next: K::CrouchJab, tries: 0, streak: 0, misses: 0, skipped: 0 });
        missions.insert(4, Mission::EwgfNair { next: K::Nair, tries: 0, streak: 0, misses: 0, skipped: 0 });
        missions.push(Mission::Combos { until: 0 });

        let mode = if cfg!(test) { 3 } else { crate::input::LAB_MODE.load(std::sync::atomic::Ordering::Relaxed) };
        match mode {
            1 => missions.retain(|m| matches!(m, Mission::Infinite { .. })),

            2 => {

                missions = nair_missions();
                let names: Vec<String> = missions.iter().map(|m| m.name()).collect();
                missions.extend(route_missions().into_iter().filter(|m| !names.contains(&m.name())));
            }

            3 => {
                let inf: Vec<Mission> = missions.iter().filter(|m| matches!(m, Mission::Infinite { .. })).cloned().collect();
                missions = night_missions();

                let n0 = missions.len();
                missions.retain(|m| match m {
                    Mission::Route { seq, pct, .. } => {
                        let bad_ts = seq.iter().enumerate().any(|(i, k)| matches!(k, K::DFtilt1 | K::DFtilt12) && (i == 0 || seq[i - 1] != K::DBtilt));
                        !(seq.contains(&K::Wgf) || bad_ts || (seq.contains(&K::Gates) && *pct < 80) || seq.contains(&K::HeavensDoor))
                    }
                    _ => true,
                });
                if missions.len() < n0 { crate::log!("[kazuyabot] labo NUIT : {} routes retirées (interdites en match : WGF, tsunami hors sature, GoH < 80 %)", n0 - missions.len()); }
                if let Ok(v) = SET_ASIDE.lock() { missions.retain(|m| !v.iter().any(|x| x.0 == m.name() && x.1 >= 3)); }

                missions.extend(inf);
            }

            4 => { missions = di_missions(); }

            5 => { missions = [30u32, 40, 50, 60, 70].iter().map(|p| Mission::Footstool { pct: 700 + p, tries: 0, streak: 0, okc: 0, nostart: 0, prior: false }).collect(); }
            0 => {

                let extra: Vec<Mission> = missions.into_iter().filter(|m| matches!(m, Mission::Dthrow { .. } | Mission::Reach { .. })).collect();
                missions = route_missions();
                missions.extend(extra);
            }
            _ => { let at = missions.len().saturating_sub(1); missions.insert(at, Mission::Route { seq: ROUTES[0].0, pct: 0, tries: 0, streak: 0, okc: 0, best: 0, nostart: 0, prior: false }); }
        }
        Self { missions, mi: 0, st: St::Prep, since: 0, ready: 0, stuck: 0, fwd: 1.0, plan: Plan::Idle, obs: Obs::default(), att: Att::default(),
               started: false, notes: Vec::new(), save_wanted: false, summary: Vec::new(), edge_noted: false, human: crate::brain::lab::Hints::default(), round: 1,
               validated: Vec::new(), play_normal: false, rec_i: 0, rec_t0: 0, rec_phase: 0, reset_until: 0, opp: String::new(), all_done: false, check_done: false, mode, di_first: 0 }
    }

    fn prepare_for(&mut self, kz: &mut KzBrain, body: &crate::brain::physics::Body, frame: u64) {
            self.opp = kz.opp_name.clone();
            let opp = self.opp.clone();
            kz.book.note_body(&opp, body.weight, body.gravity, body.fall_speed);
            let before = self.missions.len();
            let book = &kz.book;

            let nair = self.mode >= 2;

            self.missions.retain(|m| nair || !(matches!(m, Mission::Route { .. } | Mission::Footstool { .. }) && book.is_done(&opp, &m.name())));
            let skipped = before - self.missions.len();
            let mut known = 0;
            let mut kept = 0;
            for m in self.missions.iter_mut() {
                let name = m.name();
                if let Mission::Route { prior, .. } | Mission::Footstool { prior, .. } = m {
                    if book.is_mastered(&opp, &name) { *prior = true; kept += 1; }
                    else if book.mastered_by_similar(&opp, &name) >= 0.5 { *prior = true; known += 1; }
                }
            }
            if kept > 0 { self.say(frame, format!("labo NAIR : {} routes déjà maîtrisées sur {} gardées pour l'entretien (après les autres)", kept, opp)); }

            let mut v = std::mem::take(&mut self.missions);
            if self.mode != 4 && self.mode != 5 { v.sort_by_key(|m| {
                if nair { if let Mission::Route { .. } = m { if book.is_mastered(&opp, &m.name()) { return 3; } } }
                match m { Mission::Route { prior: true, .. } | Mission::Footstool { prior: true, .. } => 0, Mission::Route { .. } | Mission::Footstool { .. } => 1, _ => 2 }
            }); }
            self.missions = v;

            if self.mode >= 2 && self.mode != 4 && self.mode != 5 {
                let mine = demo_routes(kz);
                if !mine.is_empty() {
                    let names: Vec<String> = mine.iter().map(|m| m.name()).collect();
                    self.say(frame, format!("labo NAIR : {} de tes combos (démos) d'abord : {}", mine.len(), names.join(" ; ")));
                    self.missions.retain(|m| !names.contains(&m.name()));
                    let rest = std::mem::take(&mut self.missions);
                    self.missions = mine;
                    self.missions.extend(rest);
                }
            }

            if self.mode >= 2 {
                let (f, rest): (Vec<Mission>, Vec<Mission>) = std::mem::take(&mut self.missions).into_iter().partition(|m| matches!(m, Mission::Footstool { pct, .. } if *pct >= 10000));
                self.missions = f;
                self.missions.extend(rest);
            }

            if play::confirm_macro_on(kz) && self.mode != 4 {
                let n0 = self.missions.len();
                self.missions.retain(|m| !matches!(m, Mission::Route { seq, .. } if matches!(seq[0], K::Dgf | K::DevilFist)
                    && seq.iter().all(|k| matches!(k, K::Dgf | K::DevilFist | K::DBtilt | K::DFtilt1 | K::Ewgf | K::Usmash | K::Du))));
                if self.missions.len() < n0 { self.say(frame, format!("labo NAIR : ton confirm DGF > sature > tsunami > EWGF > usmash est maîtrisé : joué en macro (tes délais), {} routes du confirm retirées du labo", n0 - self.missions.len())); }
                if self.missions.is_empty() { self.missions.push(Mission::Infinite { from: kz_from0(), wait: 1, stage: 0, tries: 0, streak: 0, best: 0, whiffs: 0 }); }
            }
            self.mi = 0;
            self.say(frame, format!("CPU : {} ; déjà fait sur lui : {} ; déjà maîtrisé sur un perso proche (à confirmer) : {} ; reste {} missions", opp, skipped, known, self.missions.len()));
            let prog: Vec<String> = kz.book.progress().iter().map(|(p, m, f)| format!("{} ({} maîtrisés, {} impossibles / pas constants)", p, m, f)).collect();
            self.say(frame, format!("persos déjà labés : {}", if prog.is_empty() { "aucun".to_string() } else { prog.join(", ") }));
    }

    pub fn done(&self) -> bool { self.st == St::Done }

    pub fn measures_inputs(&self) -> bool {
        !self.play_normal && matches!(self.missions.get(self.mi), Some(Mission::Input { .. } | Mission::Cdc { .. } | Mission::Dthrow { .. }))
    }
    pub fn missions_count(&self) -> usize { self.missions.len() }

    fn say(&mut self, frame: u64, s: String) {
        crate::log!("[kazuyabot] f{} banc : {}", frame, s);
        self.notes.push(s);
    }

    fn rec_step(&mut self, c: &Ctx, kz: &mut KzBrain) -> (BotInput, bool) {
        const OUTS: [f32; 5] = [25.0, 45.0, 65.0, 85.0, 105.0];
        const YS: [f32; 4] = [-55.0, -30.0, 0.0, 30.0];
        let me = &c.now.me;
        let frame = c.now.frame_count;
        let i = self.rec_i;
        let (out, y, m) = (OUTS[i % 5], YS[(i / 5) % 4], (i / 20) as u8);
        let s = c.stage;
        match self.rec_phase {
            0 => {
                if i == 0 { self.say(frame, format!("labo NUIT : RECOVERY d'abord ({} essais : 5 distances × 4 hauteurs × 5 façons)", REC_CELLS)); }

                let normal = [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_WALK, *FIGHTER_STATUS_KIND_SQUAT_WAIT].contains(&me.status);
                if me.status == *FIGHTER_STATUS_KIND_REBIRTH || me.status == *FIGHTER_STATUS_KIND_DEAD || me.status == *FIGHTER_STATUS_KIND_ENTRY {
                    self.rec_t0 = frame;
                }
                if !me.grounded || !normal || c.stage.offstage(me.pos_x, me.pos_y) || frame < self.rec_t0 + 60 {
                    self.play_normal = true; return (n(), false);
                }
                self.play_normal = false;
                kz.lab_offstage = Some((s.edge_right + out, y));
                kz.rec_force = Some(m);
                self.rec_phase = 1;
                self.rec_t0 = frame;
                (n(), false)
            }
            _ => {
                self.play_normal = true;
                let el = frame.saturating_sub(self.rec_t0);
                if el < 4 { return (n(), false); }
                let off = s.offstage(me.pos_x, me.pos_y);
                let dead = me.status == *FIGHTER_STATUS_KIND_DEAD || me.pos_y < -140.0;

                let landed = me.grounded && !off;
                let ok = me.at_ledge;
                let dead = dead || landed;
                if ok || dead || el > 420 {
                    kz.rec_note(out, y, m, ok);
                    let (bo, by) = crate::brain::kz::rec_bins(out, y);
                    let r = kz.rec_table.iter().find(|r| r.0 == bo && r.1 == by && r.2 == m).map_or((0, 0), |r| (r.4, r.3));
                    self.say(frame, format!("recovery à {:.0} du bord, hauteur {:+.0}, « {} » : {} ({}/{} d'ici)", out, y, crate::brain::kz::REC_METHODS[m as usize],
                                            if ok { "REVENU" } else { "raté" }, r.0, r.1));
                    kz.rec_force = None;
                    self.rec_phase = 0;
                    self.rec_i += 1;
                    self.save_wanted = true;
                    if self.rec_i == REC_CELLS { self.say(frame, format!("recovery : distances max -> {}", kz.rec_max_report())); }
                    self.play_normal = false;
                }
                (n(), false)
            }
        }
    }

    fn run_wgs(&mut self, c: &Ctx, kz: &mut KzBrain) -> BotInput {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;
        let el = frame.saturating_sub(self.att.t) as u32;
        let rel = frame.saturating_sub(self.obs.t0) as u32;
        if c.world().n_plats == 0 { self.eval(c, kz); return n(); }
        if self.att.nl == 0 {
            self.play_normal = false;
            if let Some(i) = phases::run_plan(&mut self.plan, c.f) { return i; }

            let on_plat = me.grounded && me.pos_y > 8.0 && o.grounded && (o.pos_y - me.pos_y).abs() < 2.0;
            if !on_plat { if el > 300 { self.eval(c, kz); } return n(); }
            let dir = (o.pos_x - me.pos_x).signum();
            if me.facing * dir < 0.0 { return BotInput::stick(dir * 0.35, 0.0); }
            if let Some(i) = play::bench_try(c, kz, &mut self.plan, &[K::DBtilt], "labo : sature (Wind God Step)") { self.mark(0, rel, o.percent); return i; }
            if el > 300 { self.eval(c, kz); }
            return n();
        }

        if kz.last_hit_mv == Some(K::DBtilt) && kz.last_hit_at >= self.att.t { self.att.phase = 1; }
        if self.att.phase == 0 {
            self.play_normal = false;
            if let Some(i) = phases::run_plan(&mut self.plan, c.f) { return i; }

            if rel.saturating_sub(self.att.lt[0]) > 45 { self.eval(c, kz); }
            return n();
        }
        self.play_normal = true;
        let free_o = !o.in_hitstun() && !o.frozen && !o.in_hitlag && (o.can_act || o.in_shield) && kz.slip.is_none();
        let free_me = me.grounded && play::busy(me) == 0 && kz.slip.is_none();
        if free_o && free_me && el > 40 { self.att.quiet += 1; } else { self.att.quiet = 0; }
        if self.att.quiet >= 10 || el >= 360 { self.play_normal = false; self.eval(c, kz); }
        n()
    }

    fn finish(&mut self, frame: u64, verdict: String) {
        let name = self.missions[self.mi].name();

        if self.mode == 3 {
            let none = verdict.starts_with("PAS ENCORE") && (verdict.contains(" 0 réussis") || verdict.contains("ne touche pas"));
            if let Ok(mut v) = SET_ASIDE.lock() {
                match v.iter_mut().find(|x| x.0 == name) {
                    Some(x) => { if none { x.1 += 1; } else { x.1 = 0; } }
                    None => if none { v.push((name.clone(), 1)); },
                }
                if v.iter().any(|x| x.0 == name && x.1 == 3) {
                    crate::log!("[kazuyabot] f{} banc NUIT : « {} » bloque (3 tours sans réussite) : MISE DE CÔTÉ pour la nuit", frame, name);
                }
            }
        }
        self.play_normal = false;
        if (verdict.starts_with("MAÎTRISÉ") || verdict.starts_with("TROUVÉ") || verdict.starts_with("touche jusqu'à"))
            && !self.validated.contains(&name) { self.validated.push(name.clone()); }
        self.say(frame, format!("MISSION « {} » : {}", name, verdict));
        self.summary.push(format!("{} : {}", name, verdict));
        self.save_wanted = true;
        self.mi += 1;

        if self.mode == 4 && self.round % 5 != 4 {
            let mut skipped: Vec<String> = Vec::new();
            while self.mi < self.missions.len() {
                let dead = match &self.missions[self.mi] { Mission::Route { seq, pct, .. } => di_dead(&route_name(seq), *pct), _ => false };
                if !dead { break; }
                skipped.push(self.missions[self.mi].name());
                self.mi += 1;
            }
            if !skipped.is_empty() { crate::log!("[kazuyabot] LABO DI : mises de côté (0 entier en 18 essais ou plus, retentées un tour sur cinq) : {}", skipped.join(" ; ")); }
        }
        self.st = St::Pause;
        self.since = frame;
        if self.mi >= self.missions.len() {
            for s in self.summary.clone() { self.notes.push(format!("bilan du tour {} : {}", self.round, s)); }

            if self.round == 1 { crate::input::bench_flash(); }
            self.say(frame, format!("TOUR {} FINI : tout est sauvegardé ; il recommence (coupe le labo quand tu veux : bouclier + saut + croix droite)", self.round));
            let human = self.human.clone();
            let round = self.round + 1;
            let notes = std::mem::take(&mut self.notes);
            let validated = std::mem::take(&mut self.validated);
            *self = Self::with_hints(&human);
            self.notes = notes;
            self.save_wanted = true;
            self.round = round;

            let recheck = round % 4 == 0;

            let nair_mode = self.mode >= 2;
            self.missions.retain(|m| matches!(m, Mission::Combos { .. }) || nair_mode || !validated.contains(&m.name())
                || (recheck && matches!(m, Mission::Input { cm: Cmd::Ewgf, ctx: ICtx::Stand, .. } | Mission::Cdc { .. }))

                || (round % 3 == 0 && matches!(m, Mission::Route { .. } | Mission::Footstool { .. })));

            if self.missions.is_empty() {
                self.missions.push(Mission::Infinite { from: kz_from0(), wait: 1, stage: 0, tries: 0, streak: 0, best: 0, whiffs: 0 });
            }
            self.validated = validated;
            self.check_done = true;
            self.started = true;
            self.since = frame;
            self.st = St::Pause;
        }
    }

    pub fn step(&mut self, c: &Ctx, kz: &mut KzBrain) -> (BotInput, bool) {
        let r = self.step_inner(c, kz);

        let o = &c.now.opponent;
        if self.st == St::Pause || (!o.in_hitstun() && !o.frozen && !matches!(self.plan, Plan::Running { .. })) {
            plan::start_budget();
            play::phys_links_step(c, kz);
        }
        r
    }
    fn step_inner(&mut self, c: &Ctx, kz: &mut KzBrain) -> (BotInput, bool) {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;

        kz.bench_route = matches!(self.missions.get(self.mi), Some(Mission::Route { .. })) && !self.play_normal;

        crate::brain::kz::FERPS_J_SHIFT.store(kz.ferps_shift_for(c.stage.id, true), std::sync::atomic::Ordering::Relaxed);

        if self.mode == 3 && self.rec_i < REC_CELLS && c.world().n_plats == 0 { return self.rec_step(c, kz); }
        if self.mode == 3 && self.rec_i < REC_CELLS && c.world().n_plats > 0 {
            if self.rec_i > 0 || self.rec_phase != 0 { kz.rec_force = None; kz.lab_offstage = None; self.play_normal = false; }
            self.rec_i = REC_CELLS;
            self.rec_phase = 0;
            self.say(frame, "plateformes sur cette scène : pas de labo des recovery, les Ferps d'abord".into());
        }
        if !self.started {
            self.started = true;
            self.since = frame;
            let list: Vec<String> = self.missions.iter().map(|m| m.name()).collect();
            self.say(frame, format!("BANC D'ESSAI ADAPTATIF : il essaie jusqu'à ce que ça marche : {}. CPU immobile, scène sans plateformes (Destination Finale / Omega).", list.join(", ")));
            if self.mode == 4 {
                self.say(frame, format!("LABO DI : les routes du nair à leurs % (EWGF > nair > side B > sature > tsunami > EWGF > up smash de 45 à 75 ; la même depuis le crouch jab de 35 à 60 et depuis le down throw de 20 à 40 ; EWGF > nair > EWGF de 20 à 50 en dernier), {} essais par %, puis le % suivant, en boucle. Le bot joue EXACTEMENT son geste du match. Tiens la DI que tu veux sur la manette de Terry (aucune, vers Kazuya, vers l'extérieur) : chaque essai est rangé sous la DI vue. Le tableau sort dans le journal (« LABO DI »).", DI_TRIES));
            } else if self.mode >= 2 {
                self.say(frame, format!("labo NAIR : chaque route du nair à tous ses % ; 4 vrais combos de suite pour la maîtriser. Chaque nair en combo apprend où le spike (pointe du pied) sort vraiment : recouvrement visé {:.1} (mesuré : {}). Pour qu'il apprenne à suivre la DI : dans le menu du Training Modpack, DI du CPU au hasard.",
                    kz.spike.margin(), kz.spike.summary()));
            }
            if self.human.dthrow_faf.is_some() || !self.human.cdc.is_empty() {
                let h = self.human.clone();
                self.say(frame, format!("il part de ce que TU as fait au labo : dthrow > EWGF {} ; CDC : {}",
                    h.dthrow_faf.map_or("pas enregistré".to_string(), |f| format!("FAF {}", f)),
                    if h.cdc.is_empty() { "aucun".to_string() } else { h.cdc.iter().map(|(k, nn, d, at)| format!("{} : neutre {} f puis {} à la frame {}", kind_name(*k), nn, d, at)).collect::<Vec<_>>().join(", ") }));
            }
        }

        let combos = self.missions.iter().any(|m| matches!(m, Mission::Route { .. } | Mission::Footstool { .. }));
        if combos && !kz.opp_name.is_empty() && kz.opp_name != self.opp {
            if !self.opp.is_empty() {
                let human = self.human.clone();
                let notes = std::mem::take(&mut self.notes);
                *self = Self::with_hints(&human);
                self.notes = notes;
                self.started = true;
            }
            self.prepare_for(kz, &c.body, frame);

            if c.world().n_plats == 0 {
                let n0 = self.missions.len();
                self.missions.retain(|m| !matches!(m, Mission::Footstool { pct, .. } if *pct >= 10000 || (700..800).contains(pct)));
                if self.missions.len() < n0 { self.say(frame, format!("pas de plateforme sur cette scène : {} missions Ferps / Wind God Step retirées", n0 - self.missions.len())); }
            } else if self.mode >= 2 {
                let nf = self.missions.iter().filter(|m| matches!(m, Mission::Footstool { pct, .. } if *pct >= 10000)).count();
                if nf > 0 { self.say(frame, format!("plateformes sur cette scène : les {} missions Ferps d'abord (timing appris pour CETTE map)", nf)); }
            }

            if self.missions.is_empty() {
                self.missions.push(Mission::Infinite { from: kz_from0(), wait: 1, stage: 0, tries: 0, streak: 0, best: 0, whiffs: 0 });
            }
            self.save_wanted = true;
            self.check_done = true;
        }
        if self.check_done {
            self.check_done = false;
            let opp = self.opp.clone();
            let left = self.missions.iter().filter(|m| matches!(m, Mission::Route { .. } | Mission::Footstool { .. }) && !kz.book.is_done(&opp, &m.name())).count();

            if combos && !opp.is_empty() && left == 0 && !self.all_done && self.mode < 2 {
                self.all_done = true;
                self.say(frame, format!("TOUT EST MAÎTRISÉ sur {} : change de perso (le CPU). Le bot s'accroupit et se relève en boucle pour te le montrer.", opp));
            }
            if !combos && !opp.is_empty() && kz.book.mastered.iter().any(|m| m.0 == opp) && !self.all_done && self.mode < 2 {

                self.all_done = true;
                self.say(frame, format!("TOUT EST DÉJÀ MAÎTRISÉ sur {} : change de perso (le CPU).", opp));
            }
        }
        if self.all_done {

            return (if (frame / 15) % 2 == 0 { BotInput::stick(0.0, -1.0) } else { n() }, false);
        }
        if self.st == St::Done { return (n(), false); }

        if self.mi >= self.missions.len() { self.mi = 0; }
        if self.missions.is_empty() { self.st = St::Done; return (n(), false); }

        if let Mission::Combos { until } = self.missions[self.mi] {
            let until = if until == 0 {
                let u = frame + 90 * 60;
                self.missions[self.mi] = Mission::Combos { until: u };
                self.say(frame, "entraînement aux combos : 90 s de vrai jeu sur le CPU ; chaque suite de combo est notée touchée / ratée EN VRAI (les fausses sont abandonnées)".into());
                u
            } else { until };
            if frame >= until {
                let s = format!("fini ; enchaînements réels sur {} : {}", if kz.opp_name.is_empty() { "?" } else { &kz.opp_name }, kz.links.summary(&kz.opp_name));
                self.finish(frame, s);
                return (n(), false);
            }
            self.play_normal = true;
            return (n(), true);
        }

        if let Mission::EwgfNair { next, .. } = self.missions[self.mi] {
          if self.st != St::Run {

            let top = if next == K::CrouchJab { 30.0 } else { 50.0 };
            if self.reset_until == 0 && o.percent > top && !o.on_rebirth() && o.status != *FIGHTER_STATUS_KIND_DEAD {
                self.reset_until = frame + 60 * 60;
                self.say(frame, format!("il est à {:.0} % : trop haut pour l'EWGF > {} ; le bot le tue d'abord (jeu normal), puis reprend", o.percent, data::get(next).name));
            }
            if self.reset_until > 0 {
                if o.percent < 20.0 || frame >= self.reset_until {
                    self.reset_until = 0;
                    self.st = St::Pause;
                    self.since = frame;
                } else {
                    self.play_normal = true;
                    return (n(), true);
                }
            }
          }
        }
        self.play_normal = false;
        if self.st == St::Run { self.obs.tick(frame, me, o); }
        if self.st == St::Run && self.mode == 4 && self.di_first == 0 && kz.di_seen > 0 { self.di_first = if kz.di_seen == 3 && kz.di_strong { 4 } else { kz.di_seen.min(3) }; }

        if me.in_hitstun() || me.is_held() || me.status == *FIGHTER_STATUS_KIND_DEAD || me.on_rebirth() {
            if self.st == St::Run { self.say(frame, "essai interrompu (touché ou mort) : refait".into()); self.st = St::Pause; self.since = frame; kz.cmd.cancel(); }
            return (if me.on_rebirth() { BotInput::stick(0.0, -1.0) } else { n() }, false);
        }
        match self.st {
            St::Pause => {
                self.plan = Plan::Idle;
                if frame >= self.since + 24 { self.st = St::Prep; self.since = frame; self.ready = 0; self.stuck = 0; }
                (n(), false)
            }
            St::Prep => self.prep(c, kz),
            St::Run => {
                let i = self.run(c, kz);
                (self.edge_guard(c, i), true)
            }
            St::Done => (n(), false),
        }
    }

    fn edge_guard(&mut self, c: &Ctx, i: BotInput) -> BotInput {
        let me = &c.now.me;
        let mut out = i;
        let (l, r) = (me.pos_x - c.stage.edge_left, c.stage.edge_right - me.pos_x);
        if (l < 14.0 && out.stick_x < -30) || (r < 14.0 && out.stick_x > 30) {
            out.stick_x = 0;
            if !self.edge_noted { self.edge_noted = true; self.notes.push("stick coupé : trop près du bord".into()); }
        }
        out
    }

    fn tp_spec(&self) -> (f32, f32) {
        match self.missions.get(self.mi) {

            Some(Mission::Route { seq, pct, .. }) => (start_gap(seq[0]), *pct as f32 + if seq[0] == K::Grab && *pct <= 20 && seq.contains(&K::Nair) { 6.0 } else { 0.0 }),
            Some(Mission::Footstool { pct, .. }) if (700..800).contains(pct) => (14.0, (*pct - 700) as f32),
            Some(Mission::Footstool { pct, .. }) if (600..700).contains(pct) => (10.0, (*pct - 600) as f32),
            Some(Mission::Footstool { pct, .. }) if (500..600).contains(pct) => (10.0, (*pct - 500) as f32),
            Some(Mission::Footstool { pct, .. }) => (10.0, (*pct % 1000) as f32),
            _ => (11.0, 0.0),
        }
    }

    fn self_pct(&self) -> f32 {
        match self.missions.get(self.mi) { Some(Mission::Footstool { pct, .. }) if (500..600).contains(pct) => 110.0, _ => 0.0 }
    }

    fn foot_finisher(&self) -> Option<K> {
        match self.missions.get(self.mi) {
            Some(Mission::Footstool { pct, .. }) if (500..600).contains(pct) => Some(K::RageDrive),
            Some(Mission::Footstool { pct, .. }) if (600..700).contains(pct) => Some(K::Dsmash),
            _ => None,
        }
    }

    fn prep(&mut self, c: &Ctx, kz: &mut KzBrain) -> (BotInput, bool) {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;
        self.stuck += 1;

        if let Some(Mission::Reach { mv, d, .. }) = self.missions.get_mut(self.mi) {
            if *d < 1.0 { *d = Self::model_reach(kz, *mv).clamp(4.0, 40.0); }
        }

        let inf = matches!(self.missions.get(self.mi), Some(Mission::Infinite { .. }));
        let near_edge = !inf && (c.now.opponent.pos_x - c.stage.edge_left).min(c.stage.edge_right - c.now.opponent.pos_x) < 20.0;
        if inf && self.stuck > 1 && self.stuck % 240 == 0 { self.stuck = 0; }

        let cpu_up = c.now.opponent.pos_y > 6.0 && c.now.opponent.grounded;

        let wgs = matches!(self.missions.get(self.mi), Some(Mission::Footstool { pct, .. }) if (700..800).contains(pct));
        if wgs && self.stuck > 1 && self.stuck % 240 == 0 {
            self.say(frame, "Wind God Step : 4 s sans pouvoir préparer l'essai : les deux reposés sur la plateforme".into());
            kz.lab_plat_spot = None;
            return (n(), false);
        }
        if !inf && !wgs && (self.stuck % 240 == 0 || (self.stuck == 30 && near_edge) || (cpu_up && self.stuck % 60 == 0)) && kz.lab_reset.is_none() {
            let me = &c.now.me;
            let y = if me.grounded && me.pos_y.abs() < 6.0 { me.pos_y } else { 0.0 };
            kz.lab_dir = 1.0;
            let (gap, pct) = self.tp_spec();
            kz.lab_gap = gap;
            kz.lab_pct = pct;
            kz.lab_self_pct = self.self_pct();
            kz.lab_bounds = (c.stage.edge_left, c.stage.edge_right); { let w = c.world(); kz.lab_plats = w.plats[..w.n_plats.min(4)].to_vec(); }
            kz.lab_reset = Some((c.stage.center() - 12.0, y, 0));
            self.say(frame, "remise en place des deux combattants (centre)".into());
        }
        if self.stuck == 900 {
            self.say(frame, "15 s sans pouvoir préparer l'essai : remets le CPU au sol, au milieu (training : réinitialiser les positions)".into());
        }
        if self.stuck > 2400 {
            self.finish(frame, "abandonnée (impossible de préparer l'essai)".into());
            return (n(), false);
        }
        if !me.grounded { return (n(), false); }

        if me.pos_y > 6.0 && !wgs { self.ready = 0; return (if frame % 4 < 2 { BotInput::stick(0.0, -1.0) } else { n() }, false); }

        if wgs && self.stuck % 240 != 1 && (me.pos_y < 6.0 || o.pos_y < 6.0) { self.ready = 0; return (n(), false); }
        let center = c.stage.center();
        let toward = { let d = o.pos_x - me.pos_x; if d.abs() < 1.0 { me.facing } else { d.signum() } };
        let prep = self.missions[self.mi].prep();
        match prep {
            Prep::Stand => {
                let margin = 40.0;
                if me.pos_x - c.stage.edge_left < margin || c.stage.edge_right - me.pos_x < margin {
                    self.ready = 0;
                    return (BotInput::stick(if center > me.pos_x { 0.5 } else { -0.5 }, 0.0), false);
                }
                let fwd = if kz.cmd_lr != 0.0 { kz.cmd_lr.signum() } else { toward };
                if me.facing * fwd < 0.0 && me.status == *FIGHTER_STATUS_KIND_WAIT { self.ready = 0; return (BotInput::stick(0.3 * fwd, 0.0), false); }
                if me.status == *FIGHTER_STATUS_KIND_WAIT && me.speed_x.abs() < 0.05 && kz.ctx == Some(ICtx::Stand) { self.ready += 1; } else { self.ready = 0; }
                if self.ready >= 12 { self.fwd = fwd; return self.begin(c, kz); }
                (n(), false)
            }
            Prep::Crouch => {
                let margin = 40.0;
                if me.pos_x - c.stage.edge_left < margin || c.stage.edge_right - me.pos_x < margin {
                    self.ready = 0;
                    return (BotInput::stick(if center > me.pos_x { 0.5 } else { -0.5 }, 0.0), false);
                }
                let fwd = if kz.cmd_lr != 0.0 { kz.cmd_lr.signum() } else { toward };
                if me.facing * fwd < 0.0 && me.status == *FIGHTER_STATUS_KIND_WAIT { self.ready = 0; return (BotInput::stick(0.3 * fwd, 0.0), false); }
                if me.status == *FIGHTER_STATUS_KIND_SQUAT_WAIT && kz.ctx == Some(ICtx::Crouch) { self.ready += 1; } else { self.ready = 0; }
                if self.ready >= 8 { self.fwd = fwd; return self.begin(c, kz); }
                (BotInput::stick(0.0, -1.0), false)
            }
            Prep::Near(d) | Prep::NearPrecise(d) => {

                if matches!(self.missions[self.mi], Mission::Footstool { pct, .. } if (700..800).contains(&pct)) && self.stuck % 240 == 1 && kz.lab_plat_spot.is_none() {
                    let w = c.world();
                    if let Some(&(py, x0, x1)) = w.plats[..w.n_plats.min(4)].iter().filter(|p| p.2 - p.1 > 30.0).max_by(|a, b| (a.2 - a.1).partial_cmp(&(b.2 - b.1)).unwrap_or(std::cmp::Ordering::Equal)) {

                        kz.lab_pct = self.tp_spec().1;

                        use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
                        static MIRROR: AtomicBool = AtomicBool::new(false);
                        let mirror = MIRROR.fetch_xor(true, Relaxed);
                        kz.lab_plat_spot = Some(if mirror { (x1 - 29.1, x1 - 16.1, py) } else { (x0 + 29.1, x0 + 16.1, py) });
                        self.ready = 0;
                        return (n(), false);
                    }
                }
                if matches!(self.missions[self.mi], Mission::Route { .. } | Mission::Footstool { .. }) && self.stuck == 1 && kz.lab_reset.is_none()
                    && !matches!(self.missions[self.mi], Mission::Footstool { pct, .. } if (700..800).contains(&pct)) {
                    let (gap, pct) = self.tp_spec();
                    kz.lab_dir = 1.0;
                    kz.lab_gap = gap;
                    kz.lab_pct = pct;
                    kz.lab_self_pct = self.self_pct();

                    let start = (center - ((center - c.stage.edge_left) * 0.45).min(40.0)
                        + match &self.missions[self.mi] { Mission::Footstool { pct, .. } if *pct >= 10000 => FERPS_OFFS[ferps_parts(*pct).0.min(4)], _ => 0.0 })
                        .clamp(c.stage.edge_left + 40.0, c.stage.edge_right - 40.0);

                    let start = if matches!(&self.missions[self.mi], Mission::Footstool { pct, .. } if (600..700).contains(pct)) { c.stage.edge_right - 45.0 } else { start };
                    let y = if me.grounded && me.pos_y.abs() < 6.0 { me.pos_y } else { 0.0 };
                    kz.lab_bounds = (c.stage.edge_left, c.stage.edge_right); { let w = c.world(); kz.lab_plats = w.plats[..w.n_plats.min(4)].to_vec(); }
                    kz.lab_reset = Some((start, y, 0));
                    self.ready = 0;
                    return (n(), false);
                }
                if let (Mission::Infinite { tries, whiffs, .. }, 1, None) = (&self.missions[self.mi], self.stuck, kz.lab_reset) {
                    let dir = if me.pos_x <= center { 1.0 } else { -1.0 };
                    kz.lab_dir = dir;
                    kz.lab_gap = 11.0;

                    kz.lab_pct = kz.cdc.found.and_then(|_| kz.cdc.pct_todo(&INF_PCTS))
                        .unwrap_or(INF_PCTS[((*tries + *whiffs) as usize) % INF_PCTS.len()]);
                    let start = if dir > 0.0 { c.stage.edge_left + 8.0 } else { c.stage.edge_right - 8.0 };
                    let y = if me.grounded && me.pos_y.abs() < 6.0 { me.pos_y } else { 0.0 };
                    kz.lab_bounds = (c.stage.edge_left, c.stage.edge_right); { let w = c.world(); kz.lab_plats = w.plats[..w.n_plats.min(4)].to_vec(); }
                    kz.lab_reset = Some((start, y, 0));
                    self.ready = 0;
                    return (n(), false);
                }
                if !o.grounded || o.in_hitstun() || o.on_rebirth() || o.status == *FIGHTER_STATUS_KIND_DEAD || (o.pos_y - me.pos_y).abs() > 4.0 {
                    self.ready = 0;
                    return (n(), false);
                }
                let precise = matches!(prep, Prep::NearPrecise(_));

                let off = o.pos_x - center;
                let throw = matches!(self.missions[self.mi], Mission::Dthrow { .. });
                let mut side = if throw && off.abs() >= 25.0 { off.signum() } else { (me.pos_x - o.pos_x).signum() };
                if side == 0.0 { side = 1.0; }

                if throw && (o.pos_x + side * d > c.stage.edge_right - 6.0 || o.pos_x + side * d < c.stage.edge_left + 6.0) { side = -side; }

                if !throw && (o.pos_x + side * (d + 25.0) < c.stage.edge_left || o.pos_x + side * (d + 25.0) > c.stage.edge_right) { side = -side; }

                if matches!(self.missions[self.mi], Mission::Infinite { .. })
                    && (o.pos_x - side * 40.0 < c.stage.edge_left || o.pos_x - side * 40.0 > c.stage.edge_right) { side = -side; }
                let target = (o.pos_x + side * d).clamp(c.stage.edge_left + 6.0, c.stage.edge_right - 6.0);
                let dx = target - me.pos_x;

                let tol = if wgs { 6.0 } else if precise { 0.6 } else { 2.0 };
                if dx.abs() > tol {
                    self.ready = 0;
                    let speed = if dx.abs() > 30.0 { 0.9 } else if dx.abs() > 6.0 { 0.55 } else if precise { 0.26 } else { 0.4 };
                    return (BotInput::stick(dx.signum() * speed, 0.0), false);
                }
                let face = (o.pos_x - me.pos_x).signum();
                if me.facing * face < 0.0 && me.status == *FIGHTER_STATUS_KIND_WAIT { self.ready = 0; return (BotInput::stick(0.25 * face, 0.0), false); }
                if me.status == *FIGHTER_STATUS_KIND_WAIT && me.speed_x.abs() < 0.03 { self.ready += 1; } else { self.ready = 0; }
                if self.ready >= 8 { self.fwd = face; return self.begin(c, kz); }
                (n(), false)
            }
        }
    }

    fn begin(&mut self, c: &Ctx, kz: &mut KzBrain) -> (BotInput, bool) {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;
        self.st = St::Run;
        self.since = frame;
        self.obs = Obs::new(frame, me, o);
        self.att = Att { t: frame, d: (o.pos_x - me.pos_x).abs(), ..Default::default() };
        if self.mode == 4 { self.di_first = 0; kz.di_seen = 0; }
        kz.slip = None;
        self.edge_noted = false;
        self.plan = Plan::Idle;
        let fwd = self.fwd;

        if let Mission::Cdc { kind, cands, ci, .. } = &mut self.missions[self.mi] {

            if cands.len() <= 1 {
                let mut all = kz.early.candidates(*kind);
                if let Some(h) = cands.first().copied() { all.retain(|c| *c != h); all.insert(0, h); }
                *cands = all;
            }
            if *ci >= cands.len() {
                self.st = St::Pause;
                self.finish(frame, "aucune méthode à essayer".into());
                return (n(), false);
            }
        }
        let mut m = self.missions[self.mi].clone();
        let r = match &mut m {
            Mission::Input { cm, k, ctx, .. } => {

                if kz.rage && *cm == Cmd::Du { self.st = St::Pause; self.finish(frame, "sauté (Rage active)".into()); return (n(), false); }
                let v = kz.cmd.variant(*cm, *ctx);
                let (steps, press) = cmd::steps_for(*k, v, *ctx, kz.crouch_frames, 4);
                kz.cmd.expect(*k, frame + press as u64, me.status, *ctx);
                self.plan = Plan::seq(steps, fwd, false);
                self.notes.push(format!("essai {} {} (variante {})", cm.name(), ctx.name(), v));
                (phases::run_plan(&mut self.plan, c.f).unwrap_or_default(), true)
            }
            Mission::Cdc { kind, cands, ci, .. } => {
                let (mm, fi) = cands[*ci];
                self.att.m = mm;
                self.att.fi = fi;
                let o0 = kz.early.outcomes(mm, fi);
                for (i, v) in o0.iter().enumerate().take(8) { self.att.before[i] = *v; }
                self.notes.push(format!("essai : {} à la frame {} du crouch dash", crate::brain::kz::early_name(mm), crate::brain::kz::EARLY_AT[fi]));
                match play::cd_feint_with(c, kz, &mut self.plan, mm, fi, *kind, "banc d'essai : annulation du crouch dash") {
                    Some(i) => (i, true),
                    None => {

                        self.notes.push("le crouch dash ne peut pas partir d'ici".into());
                        self.eval(c, kz);
                        return (n(), false);
                    }
                }
            }
            Mission::Dthrow { faf, tries, tested, .. } => {

                if self.round > 1 && *tries == 0 && tested.is_empty() { *faf = kz.throw_faf_for(data::KThrow::D); }
                self.att.phase = 0;
                self.notes.push(format!("essai dthrow > EWGF : FAF supposée {} (lui {:.0} %)", faf, o.percent));
                (BotInput { grab: true, ..n() }, true)
            }
            Mission::Infinite { from, wait, tries, whiffs, .. } => {
                self.att.phase = 0;

                if *tries == 0 && *whiffs == 0 {
                    if kz.cdc.center.is_none() {

                        let c0 = inf_start();
                        kz.cdc.center = Some(c0);
                        let (f0, w0, s0, d0, p0) = inf_parts(c0);
                        kz.cdc.from_cj = f0; kz.cdc.wait = w0; kz.cdc.soft = s0; kz.cdc.dash = d0; kz.cdc.pat = p0;
                    }
                    *from = kz.cdc.from_cj; *wait = kz.cdc.wait;
                }

                if let Some(cf) = kz.cdc.found {
                    let (f0, w0, s0, d0, p0) = inf_parts(cf);
                    kz.cdc.from_cj = f0; kz.cdc.wait = w0; kz.cdc.soft = s0; kz.cdc.dash = d0; kz.cdc.pat = p0;
                    *from = f0; *wait = w0;
                }
                self.notes.push(format!("essai infini : crouch dash {} f après l'ouverture de la fenêtre du crouch jab, {} f accroupi, bas {}, dash +{} (lui {:.0} %)", from, wait, kz.cdc.soft, kz.cdc.dash, o.percent));
                (BotInput::stick(0.0, -1.0), true)
            }
            Mission::Combos { .. } => (n(), false),
            Mission::Route { seq, pct, tries, .. } => {

                kz.arm_override = None;
                if let Some(i) = (1..seq.len()).find(|i| seq[*i - 1] == K::Ewgf && seq[*i] == K::Nair) {
                    let a = kz.nair_arms.explore(&kz.opp_name, *pct as f32, *tries as u64);
                    kz.arm_override = Some(a);
                    self.att.arm = Some((a, i));
                    self.notes.push(format!("essai {} (lui {:.0} %, visé {} %) : réglage EWGF > nair « {} »", route_name(seq), o.percent, pct, crate::brain::kz::NairArms::name(a)));
                } else {
                    self.notes.push(format!("essai {} (lui {:.0} %, visé {} %)", route_name(seq), o.percent, pct));
                }
                (n(), true)
            }
            Mission::Footstool { pct, .. } if *pct >= 1000 => {
                self.att.phase = 0; self.att.d = 0.0;
                self.notes.push(format!("essai EWGF > Ferps tech (lui {:.0} %, visé {} %)", o.percent, *pct % 1000));
                (n(), true)
            }
            Mission::Footstool { pct, .. } => {
                self.att.before[0] = kz.foot.ok;
                self.notes.push(format!("essai EWGF > footstool (lui {:.0} %, visé {} %, hauteur visée {:+.1})", o.percent, pct, kz.foot.dy()));
                (n(), true)
            }
            Mission::EwgfNair { next, tries, .. } => {
                let next = *next;

                if *tries == 0 { let opp = kz.opp_name.clone(); kz.links.forget(&opp, K::Ewgf, next); }
                self.att.phase = 0;
                let v = kz.cmd.variant(Cmd::Ewgf, ICtx::Stand);
                let (steps, press) = cmd::steps_for(K::Ewgf, v, ICtx::Stand, 0, 4);
                kz.cmd.expect(K::Ewgf, frame + press as u64, me.status, ICtx::Stand);
                self.plan = Plan::seq(steps, fwd, false);
                self.notes.push(format!("essai EWGF > {} (lui {:.0} %, décalage de la paralysie {:+})", data::get(next).name, o.percent, kz.para_shift));
                (phases::run_plan(&mut self.plan, c.f).unwrap_or_default(), true)
            }
            Mission::Reach { mv, d, .. } => {
                self.att.phase = 0;
                self.notes.push(format!("essai portée {} : distance {:.1} (visée {:.1})", data::get(*mv).name, self.att.d, d));
                match mv {
                    K::Ewgf => {
                        let v = kz.cmd.variant(Cmd::Ewgf, ICtx::Stand);
                        let (steps, press) = cmd::steps_for(K::Ewgf, v, ICtx::Stand, 0, 4);
                        kz.cmd.expect(K::Ewgf, frame + press as u64, me.status, ICtx::Stand);
                        self.plan = Plan::seq(steps, fwd, false);
                        (phases::run_plan(&mut self.plan, c.f).unwrap_or_default(), true)
                    }
                    K::Grab => (BotInput { grab: true, ..n() }, true),
                    _ => (BotInput::stick(0.0, -1.0), true),
                }
            }
        };
        if self.st == St::Run { self.missions[self.mi] = m; }
        r
    }

    fn run(&mut self, c: &Ctx, kz: &mut KzBrain) -> BotInput {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;
        let el = frame.saturating_sub(self.att.t) as u32;
        let m = self.missions[self.mi].clone();
        match m {
            Mission::Input { ctx, .. } => {
                let i = phases::run_plan(&mut self.plan, c.f);
                if i.is_none() && el >= 34 { self.eval(c, kz); }

                i.unwrap_or_else(|| if ctx == ICtx::Crouch { BotInput::stick(0.0, -1.0) } else { n() })
            }
            Mission::Cdc { kind, .. } => {
                let i = phases::run_plan(&mut self.plan, c.f);
                let resolved = kz.early_watch.is_none();
                if (i.is_none() && resolved && el >= 22) || el >= 80 { self.eval(c, kz); }

                i.unwrap_or_else(|| crate::brain::kz::early_after_for(kind))
            }
            Mission::Dthrow { faf, .. } => self.run_throw(c, kz, faf),
            Mission::Infinite { from, wait, .. } => self.run_infinite(c, kz, from, wait),
            Mission::Combos { .. } => n(),
            Mission::EwgfNair { next, .. } => self.run_ewgf_nair(c, kz, next),
            Mission::Route { seq, .. } => self.run_route(c, kz, seq),
            Mission::Footstool { pct, .. } if pct >= 1000 => self.run_ferps(c, kz),
            Mission::Footstool { pct, .. } if (700..800).contains(&pct) => self.run_wgs(c, kz),
            Mission::Footstool { .. } => self.run_foot(c, kz),
            Mission::Reach { mv, .. } => {
                match mv {
                    K::Ewgf => {
                        let i = phases::run_plan(&mut self.plan, c.f);
                        if i.is_none() && el >= 30 { self.eval(c, kz); }
                        i.unwrap_or_default()
                    }
                    K::Grab => {

                        if me.status == *FIGHTER_STATUS_KIND_CATCH_WAIT { return BotInput::stick(self.fwd, 0.0); }
                        if el >= 45 && !self.obs.grabbed || el >= 110 { self.eval(c, kz); }
                        n()
                    }
                    _ => {

                        if self.att.phase == 0 {
                            if me.status == *FIGHTER_STATUS_KIND_SQUAT_WAIT { self.att.crouch += 1; }
                            if self.att.crouch >= 6 { self.att.phase = 1; self.att.t = frame; return BotInput { attack: true, ..BotInput::stick(0.0, -1.0) }; }
                            if el > 40 { self.st = St::Pause; self.since = frame; }
                            return BotInput::stick(0.0, -1.0);
                        }
                        if el < 2 { return BotInput { attack: true, ..BotInput::stick(0.0, -1.0) }; }
                        if el >= 34 { self.eval(c, kz); }
                        let _ = o;
                        BotInput::stick(0.0, -1.0)
                    }
                }
            }
        }
    }

    fn run_route(&mut self, c: &Ctx, kz: &mut KzBrain, seq: &'static [K]) -> BotInput {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;
        let el = frame.saturating_sub(self.att.t) as u32;
        let rel = frame.saturating_sub(self.obs.t0) as u32;
        let fwd = self.fwd;

        if self.att.hit_at > 0 {
            if frame + 1 == self.att.hit_at { self.att.prev_oy = o.pos_y; }
            if frame == self.att.hit_at { self.att.geo = Some(((o.pos_x - me.pos_x) * me.facing, o.pos_y - me.pos_y, o.pos_y - self.att.prev_oy)); }
        }

        if [*FIGHTER_STATUS_KIND_CATCH_PULL, *FIGHTER_STATUS_KIND_CATCH_WAIT].contains(&me.status) {
            return if me.status == *FIGHTER_STATUS_KIND_CATCH_WAIT { BotInput::stick(0.0, -1.0) } else { n() };
        }

        if seq[0] == K::Grab && me.status == *FIGHTER_STATUS_KIND_THROW && self.att.nl == 1 && seq.get(1) == Some(&K::Ewgf) {
            let faf = kz.throw_faf_for(data::KThrow::D);
            kz.throw_faf = Some(faf);
            let b = play::kbot(c, kz);
            let lead = play::lead_of(kz, K::Ewgf, ICtx::Stand);
            let wait = b.busy.saturating_sub(lead);
            let cand = KCand { ap: Ap::Wait, dir: fwd, mv: K::Ewgf, facing: fwd, wait, press: wait + lead,
                               hit_frame: wait + lead + data::get(K::Ewgf).startup - 1, value: 1.0, kills: false, ctx: ICtx::Stand,
                               aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
            let (steps, _) = play::steps_of(&cand, &b, kz);
            kz.cmd.cancel();
            self.plan = Plan::absolute(steps, true);
            self.mark(1, rel, o.percent);
            return phases::run_plan(&mut self.plan, c.f).unwrap_or_default();
        }

        if kz.macro_pending.is_some() && kz.macro_next.map_or(true, |(p, _, at)| kz.last_hit_mv != Some(p) || kz.last_hit_at < at) {
            if let Some(i) = play::confirm_pending_step(c, kz, &mut self.plan) { return i; }
        }
        if let Some(i) = phases::run_plan(&mut self.plan, c.f) { return i; }

        if let Some(i) = play::macro_step(c, kz, &mut self.plan) {

            let nl = self.att.nl as usize;
            if nl >= 1 && nl < seq.len() && kz.commit.map_or(false, |cm| cm.mv == seq[nl] && cm.started == c.now.frame_count) {
                let rel = c.now.frame_count.saturating_sub(self.obs.t0) as u32;
                self.mark(nl, rel, c.now.opponent.percent);
            }
            return i;
        }
        let nl = self.att.nl as usize;
        if nl == 0 {

            self.att.seek += 1;
            if self.att.seek > 180 {
                self.notes.push(format!("départ pas trouvé ({}) : on se replace", data::get(seq[0]).name));
                self.eval(c, kz);
                return n();
            }
            match seq[0] {
                K::Ewgf => {
                    let v = kz.cmd.variant(Cmd::Ewgf, ICtx::Stand);
                    let (steps, press) = cmd::steps_for(K::Ewgf, v, ICtx::Stand, 0, 4);
                    kz.cmd.expect(K::Ewgf, frame + press as u64, me.status, ICtx::Stand);
                    self.plan = Plan::seq(steps, fwd, false);
                    self.mark(0, rel, o.percent);
                    return phases::run_plan(&mut self.plan, c.f).unwrap_or_default();
                }
                K::CrouchJab => {

                    if me.status == *FIGHTER_STATUS_KIND_SQUAT_WAIT { self.att.crouch += 1; }
                    if self.att.crouch >= 6 {
                        let down = BotInput::stick(0.0, -1.0);
                        self.plan = Plan::seq(vec![phases::Step::Hold(2, BotInput { attack: true, ..down }), phases::Step::Hold(4, down)], fwd, false);
                        self.mark(0, rel, o.percent);
                        return phases::run_plan(&mut self.plan, c.f).unwrap_or_default();
                    }
                    return BotInput::stick(0.0, -1.0);
                }
                K::Grab => { self.mark(0, rel, o.percent); return BotInput { grab: true, ..n() }; }
                mv => {
                    if let Some(i) = play::lab_start(c, kz, &mut self.plan, mv) { self.mark(0, rel, o.percent); return i; }

                    if self.att.seek > 20 && me.grounded && !me.in_hitstun() && Cmd::of(mv).is_some() {
                        let m = data::get(mv);
                        let dx = (o.pos_x - me.pos_x) * fwd;
                        if dx > m.reach.x1 + 2.0 { return BotInput::stick(fwd * 0.6, 0.0); }
                        if dx >= m.reach.x0 - 4.0 {
                            let cm = Cmd::of(mv).unwrap();
                            let v = kz.cmd.variant(cm, ICtx::Stand);
                            let (steps, press) = cmd::steps_for(mv, v, ICtx::Stand, 0, 4);
                            kz.cmd.expect(mv, frame + press as u64, me.status, ICtx::Stand);
                            self.plan = Plan::seq(steps, fwd, false);
                            self.mark(0, rel, o.percent);
                            crate::log!("[kazuyabot] f{} banc : départ forcé {} (le planificateur ne le voyait pas, distance {:.0})", frame, m.name, dx);
                            return phases::run_plan(&mut self.plan, c.f).unwrap_or_default();
                        }
                    }
                    return n();
                }
            }
        }
        if nl < seq.len() {
            let next = seq[nl];
            let after = seq.get(nl + 1).copied();

            if kz.para_watch.map_or(false, |w| !w.planned && w.release.is_none()) && kz.paralysis_elapsed(frame).is_some() {
                let only: Vec<K> = match after { Some(a) if a != next => vec![next, a], _ => vec![next] };
                if let Some(i) = play::para_followup_only(c, kz, &mut self.plan, Some(&only[..])) {
                    self.mark(nl, rel, o.percent);
                    if next == K::Nair && seq[nl - 1] == K::Ewgf && self.att.geo_link == 0 {
                        self.att.geo_link = nl as u32;
                        self.att.hit_at = kz.watch.map_or(frame + 20, |w| w.hit_at);
                    }
                    return i;
                }

                if next == K::Nair { if let Some(i) = play::dash_option_select(c, kz) { return i; } }
                return n();
            }

            if seq[nl - 1] == K::Nair && matches!(next, K::Dgf | K::DevilFist) {
                if let Some((i, launched)) = play::finisher_try_with(c, kz, &mut self.plan, &[next]) { if launched { self.mark(nl, rel, o.percent); } return i; }
                if kz.combo_hist.last() == Some(&K::Nair) && c.now.frame_count <= kz.nair_hit_at + 50 { return n(); }
            }

            if seq[nl - 1] == K::Nair && next == K::Ewgf {
                if let Some((i, launched)) = play::finisher_try(c, kz, &mut self.plan, self.obs.t0) { if launched { self.mark(nl, rel, o.percent); } return i; }
            }

            if next == K::Ewgf && seq[nl - 1] == K::Nair {
                if let Some(i) = play::ewgf_landing_buffer(c, kz, &mut self.plan) { if kz.watch.is_some() { self.mark(nl, rel, o.percent); } return i; }
            }

            let only_land: Vec<K> = match after { Some(a) if a != next => vec![next, a], _ => vec![next] };
            if data::get(next).kind != data::Kind::Air {
                if let Some(i) = play::landing_followup(c, kz, &mut self.plan, Some(&only_land[..])) { self.mark(nl, rel, o.percent); return i; }
            }

            if play::confirm_macro_on(kz) && matches!(seq[nl - 1], K::Dgf | K::DevilFist | K::DBtilt | K::DFtilt1) {
                if let Some((i, launched)) = play::demo_forced_followup(c, kz, &mut self.plan, seq[nl - 1], next, self.obs.t0) {
                    if launched { self.mark(nl, rel, o.percent); }
                    return i;
                }
            }
            if let Some(i) = play::lab_followup(c, kz, &mut self.plan, next, after) { self.mark(nl, rel, o.percent); return i; }

            if let Some((i, launched)) = play::usmash_chase(c, kz, &mut self.plan, seq[nl - 1], next) {
                if launched { self.mark(nl, rel, o.percent); }
                return i;
            }
            if let Some((i, launched)) = play::demo_forced_followup(c, kz, &mut self.plan, seq[nl - 1], next, self.obs.t0) {
                if launched { self.mark(nl, rel, o.percent); }
                return i;
            }

        } else if let Some(i) = play::lab_continue(c, kz, &mut self.plan) {

            return i;
        }

        let free_o = !o.in_hitstun() && !o.frozen && !o.in_hitlag && (o.can_act || o.in_shield || o.lag_left > 0 || o.is_lying()) && kz.paralysis_elapsed(frame).is_none();
        let free_me = me.grounded && play::busy(me) == 0;
        if nl >= 1 && free_o && free_me { self.att.quiet += 1; } else { self.att.quiet = 0; }
        if self.att.quiet >= 10 || el >= 900 { self.eval(c, kz); }

        if nl >= 1 && seq[nl - 1] == K::CrouchJab { BotInput::stick(0.0, -1.0) } else { n() }
    }

    fn run_foot(&mut self, c: &Ctx, kz: &mut KzBrain) -> BotInput {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;
        let el = frame.saturating_sub(self.att.t) as u32;
        let rel = frame.saturating_sub(self.obs.t0) as u32;
        if let Some(i) = phases::run_plan(&mut self.plan, c.f) { return i; }
        if self.att.nl == 0 {

            self.att.d = 0.0;
            if me.pos_y > 4.0 { return if frame % 4 < 2 { BotInput::stick(0.0, -1.0) } else { n() }; }
            let v = kz.cmd.variant(Cmd::Ewgf, ICtx::Stand);
            let (steps, press) = cmd::steps_for(K::Ewgf, v, ICtx::Stand, 0, 4);
            kz.cmd.expect(K::Ewgf, frame + press as u64, me.status, ICtx::Stand);
            self.plan = Plan::seq(steps, self.fwd, false);
            self.mark(0, rel, o.percent);
            return phases::run_plan(&mut self.plan, c.f).unwrap_or_default();
        }
        if self.att.nl == 1 && o.in_hitstun() && !o.in_hitlag && kz.paralysis_elapsed(frame).is_none() {
            if let Some(i) = play::footstool(c, kz, &mut self.plan, true) { self.mark(1, rel, o.percent); return i; }
        }

        if let Some(fin) = self.foot_finisher() {
            let stuck_o = o.in_hitstun() || o.is_lying() || o.lag_left > 0;
            if self.att.nl == 2 && stuck_o && kz.foot_watch.is_none() {
                if let Some(i) = play::bench_try(c, kz, &mut self.plan, &[K::Nair], "labo : footstool > nair") { self.mark(2, rel, o.percent); return i; }
            }
            if self.att.nl == 3 && stuck_o && me.grounded {
                if let Some(i) = play::bench_try(c, kz, &mut self.plan, &[fin], "labo : nair > finisher") { self.mark(3, rel, o.percent); return i; }
            }
        }

        let free_o = !o.in_hitstun() && !o.frozen && !o.in_hitlag && (o.can_act || o.in_shield || o.lag_left > 0 || o.is_lying()) && kz.paralysis_elapsed(frame).is_none();
        let free_me = me.grounded && play::busy(me) == 0 && kz.foot_watch.is_none();
        if free_o && free_me { self.att.quiet += 1; } else { self.att.quiet = 0; }
        if self.att.quiet >= 10 || el >= 420 { self.eval(c, kz); }
        n()
    }

    fn run_ferps(&mut self, c: &Ctx, kz: &mut KzBrain) -> BotInput {
        kz.stage_id = c.stage.id;
        if kz.ferps_full(c.stage.id, match &self.missions[self.mi] { Mission::Footstool { pct, .. } => *pct, _ => 0 }) { self.eval(c, kz); return n(); }
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;
        let el = frame.saturating_sub(self.att.t) as u32;
        let rel = frame.saturating_sub(self.obs.t0) as u32;
        if self.att.nl >= 1 && me.grounded && me.pos_y > 8.0 {
            if self.att.phase == 0 { crate::log!("[kazuyabot] f{} banc : Ferps tech : Kazuya sur la plateforme (y{:.0}), lui à {:+.0},{:+.0}", frame, me.pos_y, o.pos_x - me.pos_x, o.pos_y - me.pos_y); }
            self.att.phase = 1;
            if (o.pos_y - me.pos_y).abs() < 12.0 && (o.pos_x - me.pos_x).abs() < 40.0 { self.att.d = 1.0; }
        }

        if self.att.phase == 1 { if let Some(i) = play::confirm_step(c, kz, &mut self.plan) { return i; } }
        if self.att.phase == 1 && !matches!(self.plan, Plan::Running { .. }) {
            if o.status != self.att.cj_seen as i32 {
                self.att.cj_seen = o.status as u32;
                crate::log!("[kazuyabot] f{} banc : après la Ferps : lui {} ({:+.0},{:+.0}){}", frame, cmd::status_name(o.status), o.pos_x - me.pos_x, o.pos_y - me.pos_y, if o.invuln { ", intangible" } else { "" });
            }
            if let Some(i) = play::ewgf_landing_buffer(c, kz, &mut self.plan) { return i; }
            if let Some(i) = play::jab_reset_followup(c, kz, &mut self.plan) { return i; }
            if let Some(i) = play::tech_cover(c, kz, &mut self.plan) { return i; }
        }
        if c.world().n_plats == 0 { self.eval(c, kz); return n(); }

        play::ferps_di_check(c, kz, &mut self.plan);
        if let Some(i) = phases::run_plan(&mut self.plan, c.f) { return i; }
        if self.att.nl == 0 {

            self.att.d = 0.0;
            if me.pos_y > 4.0 { return if frame % 4 < 2 { BotInput::stick(0.0, -1.0) } else { n() }; }
            let v = kz.cmd.variant(Cmd::Ewgf, ICtx::Stand);
            let (steps, press) = cmd::steps_for(K::Ewgf, v, ICtx::Stand, 0, 4);
            kz.cmd.expect(K::Ewgf, frame + press as u64, me.status, ICtx::Stand);
            self.plan = Plan::seq(steps, self.fwd, false);
            self.mark(0, rel, o.percent);
            return phases::run_plan(&mut self.plan, c.f).unwrap_or_default();
        }

        if self.att.nl == 1 {
            if kz.last_hit_mv == Some(K::Ewgf) && kz.last_hit_at >= self.att.t {
                if let Some((p, j)) = play::ferps_demo_plan(c, kz.last_hit_at, self.fwd) {
                    crate::log!("[kazuyabot] f{} banc : Ferps tech de ta démo : RAR, double saut {} f après le décollage, nair 3 f après", frame, j);
                    self.plan = p;
                    kz.ferps_run = Some((kz.last_hit_at, j)); kz.ferps_hold = 0; kz.ferps_early = false;
                    kz.ferps_land = Some(kz.last_hit_at);
                    self.mark(1, rel, o.percent);
                    return phases::run_plan(&mut self.plan, c.f).unwrap_or_default();
                }
                self.mark(1, rel, o.percent);
            } else if el < 90 { return n(); }
        }
        if let Some(i) = play::lab_continue(c, kz, &mut self.plan) { if self.att.nl < 2 { self.mark(1, rel, o.percent); } return i; }
        let free_o = !o.in_hitstun() && !o.frozen && !o.in_hitlag && (o.can_act || o.in_shield || o.lag_left > 0 || o.is_lying()) && kz.paralysis_elapsed(frame).is_none();

        let free_o = free_o && !(self.att.phase == 1 && (o.is_lying() || o.lag_left > 0 || !o.can_act || o.invuln));
        let free_me = me.grounded && play::busy(me) == 0;
        if free_o && free_me { self.att.quiet += 1; } else { self.att.quiet = 0; }
        if self.att.quiet >= 20 || el >= 420 { self.eval(c, kz); }
        n()
    }

    fn mark(&mut self, i: usize, rel: u32, pct: f32) {
        if i < 12 { self.att.lt[i] = rel; self.att.lp[i] = pct; }
        self.att.nl = self.att.nl.max(i as u32 + 1);
    }

    fn run_throw(&mut self, c: &Ctx, kz: &mut KzBrain, faf: u32) -> BotInput {
        let me = &c.now.me;
        let frame = c.now.frame_count;
        let el = frame.saturating_sub(self.att.t) as u32;
        match self.att.phase {
            0 => {
                if [*FIGHTER_STATUS_KIND_CATCH_PULL, *FIGHTER_STATUS_KIND_CATCH_WAIT].contains(&me.status) { self.att.phase = 1; }
                else if el > 40 {
                    self.notes.push("grab raté : on se replace".into());
                    self.st = St::Pause; self.since = frame;
                }
                n()
            }
            1 => {
                if me.status == *FIGHTER_STATUS_KIND_THROW {
                    self.att.phase = 2;
                    self.att.throw_t0 = frame;

                    kz.throw_faf = Some(faf);
                    let b = play::kbot(c, kz);
                    let lead = play::lead_of(kz, K::Ewgf, ICtx::Stand);
                    let wait = b.busy.saturating_sub(lead);
                    let fwd = self.fwd;
                    let cand = KCand { ap: Ap::Wait, dir: fwd, mv: K::Ewgf, facing: fwd, wait, press: wait + lead,
                                       hit_frame: wait + lead + data::get(K::Ewgf).startup - 1, value: 1.0, kills: false, ctx: ICtx::Stand,
                                       aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };

                    let (steps, _) = play::steps_of(&cand, &b, kz);
                    kz.cmd.cancel();
                    self.plan = Plan::absolute(steps, true);
                    return phases::run_plan(&mut self.plan, c.f).unwrap_or_default();
                }
                if el > 80 { self.notes.push("le lancer n'est pas parti".into()); self.st = St::Pause; self.since = frame; }
                BotInput::stick(0.0, -1.0)
            }
            _ => {
                let i = phases::run_plan(&mut self.plan, c.f);
                let since_throw = frame.saturating_sub(self.att.throw_t0) as u32;
                let t_throw = self.att.throw_t0.saturating_sub(self.obs.t0) as u32;
                let ewgf = self.obs.first(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F, t_throw + 1);
                let done = ewgf.map_or(false, |e| frame.saturating_sub(self.obs.t0) as u32 >= e + 26) || since_throw >= faf + 45;
                if done { self.eval(c, kz); }
                i.unwrap_or_default()
            }
        }
    }

    fn run_infinite(&mut self, c: &Ctx, kz: &mut KzBrain, from: u32, wait: u32) -> BotInput {
        let me = &c.now.me;
        let frame = c.now.frame_count;
        let el = frame.saturating_sub(self.att.t) as u32;
        let cj = *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2;

        let in_cj = me.status == cj;
        let new_cj = in_cj && (self.att.prev_mf < 0.0 || me.motion_frame + 0.5 < self.att.prev_mf);
        self.att.prev_mf = if in_cj { me.motion_frame } else { -1.0 };
        if self.att.phase == 0 {
            if me.status == *FIGHTER_STATUS_KIND_SQUAT_WAIT { self.att.crouch += 1; }
            if self.att.crouch >= 6 { self.att.phase = 1; self.att.t = frame; self.att.prev_mf = -1.0; return BotInput { attack: true, ..BotInput::stick(0.0, -1.0) }; }
            if el > 40 { self.st = St::Pause; self.since = frame; }
            return BotInput::stick(0.0, -1.0);
        }
        if new_cj {
            self.att.cj_seen += 1;
            self.att.in_pair += 1;
            self.att.rep_sent = 0;
            if self.att.in_pair == 1 {

                let d = (c.now.opponent.pos_x - me.pos_x).abs();
                self.att.want = match kz.cdc.pat { 0 => 1, 1 => 2, 2 => if self.att.cdcs % 2 == 0 { 1 } else { 2 }, _ => if d < 13.0 { 2 } else { 1 } };
            }
            if self.att.in_pair >= self.att.want.max(1) {
                self.att.cdcs += 1;

                self.att.in_pair = 0;
                let combo_hits = self.obs.hits.iter().filter(|h| h.1).count() as u32;
                if self.att.cj_seen <= INF_MAX_LINKS + 1 && combo_hits + 1 >= self.att.cj_seen.saturating_sub(1) {
                    self.att.phase = 2;
                    return self.launch_cdc(c, kz, from, wait);
                }
            } else {
                self.plan = Plan::Idle;
            }
        }

        if in_cj && self.att.in_pair == 1 && self.att.want >= 2 {
            if me.motion_frame >= 16.0 && self.att.rep_sent < 2 {
                self.att.rep_sent += 1;
                return BotInput { attack: true, ..BotInput::stick(0.0, -1.0) };
            }
            return BotInput::stick(0.0, -1.0);
        }
        if self.att.phase == 1 && self.att.cj_seen == 0 {
            if el > 20 { self.notes.push("le crouch jab n'est pas sorti".into()); self.st = St::Pause; self.since = frame; }
            return if el < 2 { BotInput { attack: true, ..BotInput::stick(0.0, -1.0) } } else { BotInput::stick(0.0, -1.0) };
        }
        let i = phases::run_plan(&mut self.plan, c.f);
        let quiet = self.obs.statuses.last().map_or(0, |(t, _)| (frame.saturating_sub(self.obs.t0) as u32).saturating_sub(*t));
        if (i.is_none() && quiet >= 24 && !in_cj) || el >= 320 { self.eval(c, kz); }
        i.unwrap_or_else(|| BotInput::stick(0.0, -1.0))
    }

    fn run_ewgf_nair(&mut self, c: &Ctx, kz: &mut KzBrain, next: K) -> BotInput {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;
        let el = frame.saturating_sub(self.att.t) as u32;
        match self.att.phase {
            0 => {
                let i = phases::run_plan(&mut self.plan, c.f);
                if kz.para_watch.map_or(false, |w| !w.planned) && kz.paralysis_elapsed(frame).is_some() { self.att.phase = 1; }
                else if el >= 40 { self.eval(c, kz); }
                i.unwrap_or_default()
            }
            1 => {
                if let Some(i) = play::para_followup_only(c, kz, &mut self.plan, Some(&[next])) {
                    self.att.phase = 2;
                    self.att.hit_at = kz.watch.map_or(frame + 20, |w| w.hit_at);
                    return i;
                }

                if kz.para_watch.map_or(true, |w| w.planned || w.release.is_some()) || el >= 90 { self.eval(c, kz); }
                n()
            }
            _ => {
                if frame + 1 == self.att.hit_at { self.att.prev_oy = o.pos_y; }
                if frame == self.att.hit_at { self.att.geo = Some(((o.pos_x - me.pos_x) * me.facing, o.pos_y - me.pos_y, o.pos_y - self.att.prev_oy)); }
                let i = phases::run_plan(&mut self.plan, c.f);
                if (i.is_none() && frame > self.att.hit_at + 24) || el >= 160 { self.eval(c, kz); }
                i.unwrap_or_default()
            }
        }
    }

    fn launch_cdc(&mut self, c: &Ctx, kz: &mut KzBrain, from: u32, wait: u32) -> BotInput {
        kz.cdc.from_cj = from;
        kz.cdc.wait = wait;
        let b = play::kbot(c, kz);
        let cand = play::proven_cdc(c, kz, self.fwd);
        let (steps, _) = play::steps_of(&cand, &b, kz);
        self.plan = Plan::absolute(steps, true);
        phases::run_plan(&mut self.plan, c.f).unwrap_or_default()
    }

    fn eval(&mut self, c: &Ctx, kz: &mut KzBrain) {
        kz.arm_override = None;
        let frame = c.now.frame_count;
        let o = &c.now.opponent;
        self.st = St::Pause;
        self.since = frame;
        self.plan = Plan::Idle;
        let obs = self.obs.clone();
        let mut m = self.missions[self.mi].clone();
        let mut verdict: Option<String> = None;
        match &mut m {
            Mission::Input { cm, ctx, need, tries, streak, .. } => {
                *tries += 1;
                let want = cm.expected();
                let ok = obs.statuses.iter().any(|(t, s)| *t > 0 && want.contains(s));
                if ok { *streak += 1; } else { *streak = 0; }
                self.notes.push(format!("résultat {} {} : {} | {}", cm.name(), ctx.name(), if ok { "BON COUP" } else { "RATÉ" }, obs.names()));
                if *streak >= *need { verdict = Some(format!("MAÎTRISÉ : variante {} ({} d'affilée, {} essais)", kz.cmd.variant(*cm, *ctx), need, tries)); }
                else if *tries >= 24 { verdict = Some(format!("pas constant après {} essais (variante {} en dernier)", tries, kz.cmd.variant(*cm, *ctx))); }
            }
            Mission::Cdc { kind, cands, ci, fails, tries, streak } => {
                *tries += 1;
                let (mm, fi) = (self.att.m, self.att.fi);
                let after = kz.early.outcomes(mm, fi);
                let got = (0..after.len()).find(|i| after[*i] > self.att.before[(*i).min(7)]);
                let ok = got == Some(crate::brain::kz::kind_idx(*kind));
                let what = got.map_or("pas de verdict", crate::brain::kz::outcome_name);
                self.notes.push(format!("résultat : {} -> {} | {}", crate::brain::kz::early_name(mm), what, obs.names()));
                if ok { *streak += 1; *fails = 0; } else { *streak = 0; *fails += 1; }
                if *streak >= 4 {
                    verdict = Some(format!("TROUVÉ : « {} » à la frame {} (4 d'affilée, {} essais)", crate::brain::kz::early_name(mm), crate::brain::kz::EARLY_AT[fi], tries));
                } else if *fails >= 2 {
                    *fails = 0;
                    *ci += 1;
                    if *ci >= cands.len() || *tries >= 36 { verdict = Some(format!("PAS TROUVÉ ({} essais, {} façons essayées)", tries, (*ci).min(cands.len()))); }
                }
            }
            Mission::Dthrow { faf, tested, chosen, confirm, tries, misses } => {
                let t_throw = self.att.throw_t0.saturating_sub(obs.t0) as u32;
                if self.att.phase < 2 {
                    *misses += 1;
                    if *misses >= 8 { verdict = Some("PAS PU (grab / lancer impossibles sur ce CPU)".into()); }
                } else {
                    *tries += 1;
                    let free = obs.statuses.iter().find(|(t, s)| *t > t_throw && *s != *FIGHTER_STATUS_KIND_THROW).map(|(t, _)| *t);
                    let ewgf = obs.first(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F, t_throw + 1);
                    let res: i32 = match (free, ewgf) { (Some(f), Some(e)) => e as i32 - f as i32, _ => -1 };
                    let combo = ewgf.map_or(false, |e| obs.hits.iter().any(|(t, hs)| *t >= e && *hs));
                    let hit = ewgf.map_or(false, |e| obs.hits.iter().any(|(t, _)| *t >= e));
                    self.notes.push(format!("résultat (FAF supposée {}) : {} | Kazuya libre {} f après le début du lancer{} | {}", faf,
                        match res { -1 => "pas d'EWGF".to_string(), 0 => "EWGF à la première frame libre".to_string(), r => format!("EWGF {} f en retard", r) },
                        free.map_or(-1, |f| (f - t_throw) as i32), if combo { ", ET IL L'A TOUCHÉ EN COMBO" } else if hit { ", touché (pas en combo)" } else { ", raté" }, obs.names()));
                    crate::log!("[kazuyabot] f{} banc : dthrow > EWGF, FAF supposée {} -> {} (combo : {}, lui {:.0} %)", frame, faf, res, combo, o.percent);
                    if let Some(ch) = *chosen {
                        *confirm += 1;
                        if res == 0 { kz.cmd.note_buffered(true); }
                        if res == 0 && *confirm >= 2 {
                            kz.set_throw_faf(data::KThrow::D, ch);
                            verdict = Some(format!("TROUVÉ : EWGF à la frame près avec la FAF {} (confirmé){}", ch, if combo { ", vrai combo à ce %" } else { "" }));
                        } else if res != 0 {

                            *chosen = None; *confirm = 0;
                        }
                    }
                    if verdict.is_none() && chosen.is_none() {
                        tested.retain(|(f, _)| *f != *faf);
                        tested.push((*faf, res));
                        let has = |f: u32| tested.iter().any(|(x, _)| *x == f);
                        let perfect: Vec<u32> = { let mut v: Vec<u32> = tested.iter().filter(|(_, r)| *r == 0).map(|(f, _)| *f).collect(); v.sort(); v };

                        const ORDER: [u32; 14] = [54, 56, 58, 52, 50, 60, 48, 46, 62, 44, 64, 42, 40, 66];
                        let next = if let (Some(&lo), Some(&hi)) = (perfect.first(), perfect.last()) {
                            [lo.saturating_sub(1), hi + 1].into_iter().find(|f| (30..=70).contains(f) && !has(*f))
                        } else if let Some(&(f, r)) = tested.iter().filter(|(_, r)| *r > 0).min_by_key(|(_, r)| *r) {
                            let g = f.saturating_sub(r as u32);
                            if !has(g) { Some(g) } else { ORDER.iter().copied().find(|x| !has(*x)) }
                        } else { ORDER.iter().copied().find(|x| !has(*x)) };
                        match next {
                            Some(f) if *tries < 18 => *faf = f,
                            _ => {
                                if let Some(&mid) = perfect.get(perfect.len() / 2) { *chosen = Some(mid); *faf = mid; *confirm = 0; }
                                else {
                                    let best = tested.iter().filter(|(_, r)| *r > 0).min_by_key(|(_, r)| *r).map(|(f, r)| (*f, *r));
                                    if let Some((b, _)) = best { kz.set_throw_faf(data::KThrow::D, b); }
                                    verdict = Some(match best {
                                        Some((b, r)) => format!("PAS PARFAIT après {} lancers : au mieux {} f de retard (FAF {} gardée)", tries, r, b),
                                        None => format!("PAS TROUVÉ : aucun EWGF n'est sorti après le lancer ({} lancers)", tries),
                                    });
                                }
                            }
                        }
                        if verdict.is_none() && *tries >= 24 { verdict = Some(format!("PAS TROUVÉ après {} lancers", tries)); }
                    }
                }
            }
            Mission::Infinite { from, wait, stage, tries, streak, best, whiffs } => {

                let cj = *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2;
                let cj1 = obs.first(cj, 0);
                let hit1 = cj1.map_or(false, |t| obs.hits.iter().any(|(h, _)| *h >= t));

                if kz.cdc.target < 2 || kz.cdc.target > INF_MAX_CDC { kz.cdc.target = 2; }
                let cell = inf_cell(*from, *wait, kz.cdc.soft, kz.cdc.dash, kz.cdc.pat);
                if kz.cdc.center.is_none() { kz.cdc.center = Some(inf_start()); }
                if cj1.is_none() || !hit1 {
                    *whiffs += 1;
                    self.notes.push(format!("le 1er crouch jab ne l'a pas touché : on se rapproche | {}", obs.names()));
                } else {
                    *tries += 1;
                    let t1 = cj1.unwrap();
                    let cd = obs.first(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP, t1 + 1);
                    let crouch = cd.and_then(|t| obs.statuses.iter().find(|(x, s)| *x > t && (*s == *FIGHTER_STATUS_KIND_SQUAT || *s == *FIGHTER_STATUS_KIND_SQUAT_WAIT)).map(|(x, _)| *x));
                    let cj_after = cd.and_then(|t| obs.first(cj, t + 1));
                    let smash = cd.map_or(false, |t| obs.statuses.iter().any(|(x, st)| *x > t
                        && [*FIGHTER_STATUS_KIND_ATTACK_LW4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD].contains(st)));
                    let combo_hits = obs.hits.iter().filter(|(_, hs)| *hs).count() as u32;
                    let links = combo_hits + 1;
                    *best = (*best).max(links);

                    let step_st = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
                    let cds: Vec<u32> = obs.statuses.iter().filter(|(t, x)| *x == step_st && *t > t1).map(|(t, _)| *t).collect();
                    let mut cdc_true = 0u32;
                    for (i, t) in cds.iter().enumerate() {
                        let end = cds.get(i + 1).copied().unwrap_or(u32::MAX);
                        let good = obs.first(cj, t + 1).map_or(false, |tc| tc < end && obs.hits.iter().any(|(h, hs)| *h >= tc && *h < end && *hs));
                        if good { cdc_true += 1; } else { break; }
                    }
                    if kz.cdc.found == Some(cell) {
                        kz.cdc.note_pct(kz.lab_pct, cdc_true >= 2);
                        let rows: Vec<String> = kz.cdc.by_pct.iter().map(|r| format!("{}-{} % {}/{}", r.0 * 10, r.0 * 10 + 9, r.2, r.1)).collect();
                        crate::log!("[kazuyabot] f{} banc : infini prouvé par % : {}", frame, rows.join(", "));
                        self.save_wanted = true;

                        if kz.cdc.pct_todo(&INF_PCTS).is_none() && self.mode == 1 {
                            self.say(frame, format!("infini mesuré à tous les % ({}) : le banc passe aux COMBOS", rows.join(", ")));
                            crate::input::LAB_MODE.store(0, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                    let score = cdc_true * 100 + links;
                    let improved = score > kz.cdc.best_links;
                    if improved { kz.cdc.best_links = score; kz.cdc.center = Some(cell); }
                    if !kz.cdc.tested.contains(&cell) { kz.cdc.tested.push(cell); }
                    let (f, w, so, da, pa) = (*from, *wait, kz.cdc.soft, kz.cdc.dash, kz.cdc.pat);
                    let (ax, ay) = kz.cdc.angle();
                    let desc = format!("crouch dash +{}, accroupi {}, angle {} ({},{}), {} frame(s) de crouch dash{}, {}",
                        f, w, so, ax, ay, 1 + da / 2, if da % 2 == 1 { " + 2 f au neutre" } else { " + 1 f au neutre" },
                        ["1 crouch jab", "2 crouch jabs", "1 puis 2 crouch jabs", "2 crouch jabs si près, sinon 1"][pa.min(3) as usize]);
                    self.notes.push(format!("résultat ({}) : crouch dash {}, accroupi {}, crouch jab après {}, CDC true {} (objectif {}, record {}), coups en combo {} | {}",
                        desc, cd.map_or("non".into(), |t| format!("à +{}", t - t1)), crouch.map_or("non".into(), |t| format!("à +{}", t - t1)),
                        cj_after.map_or("non".into(), |t| format!("à +{}", t - t1)), cdc_true, kz.cdc.target, kz.cdc.best_links / 100, links, obs.names()));
                    crate::log!("[kazuyabot] f{} banc : infini ({}) -> crouch dash {} / crouch jab après {} / CDC true {} / {} coups en combo (objectif {} CDC, record {}, {} réglages essayés)",
                                frame, desc, cd.is_some(), cj_after.is_some(), cdc_true, links, kz.cdc.target, kz.cdc.best_links / 100, kz.cdc.tested.len());
                    let ok = cdc_true >= kz.cdc.target;
                    if ok {
                        *stage = 2;
                        *streak += 1;
                        if *streak >= 3 {
                            kz.cdc.ok += 3; kz.cdc.cd_ok += 3; kz.cdc.pairs = true;
                            if kz.cdc.found.is_none() { kz.cdc.found = Some(cell); }
                            let msg = format!("TROUVÉ : {} CDC true d'affilée ({}), 3 fois de suite", kz.cdc.target, desc);
                            self.say(frame, msg.clone());
                            self.summary.push(format!("infini : {}", msg));
                            *streak = 0;
                            if kz.cdc.target < INF_MAX_CDC {

                                kz.cdc.target += 1;
                                kz.cdc.tested.clear();
                                self.say(frame, format!("objectif suivant : {} CDC true d'affilée", kz.cdc.target));
                            } else {
                                self.say(frame, "MAÎTRISÉ jusqu'au bout de la scène : il continue pour le rendre constant".into());
                            }
                        }
                    } else {
                        *streak = 0;
                        *stage = if cd.is_none() { 0 } else { 1 };

                        if cd.is_none() && cds.is_empty() { inf_mark(&mut kz.cdc.tested, |p| p.0 == f); }
                        if smash { inf_mark(&mut kz.cdc.tested, |p| p.1 == w && p.2 == so && p.3 == da); }

                        if !improved {
                            let next = match inf_next(kz.cdc.center.unwrap_or(cell), &kz.cdc.tested) {
                                Some(n) => n,
                                None => {

                                    kz.cdc.tested.clear();
                                    kz.cdc.grid_rounds += 1;
                                    self.say(frame, format!("tous les réglages essayés (tour {}) : il recommence autour du record ({} CDC true)", kz.cdc.grid_rounds, kz.cdc.best_links / 100));
                                    kz.cdc.center.unwrap_or(cell)
                                }
                            };
                            let (nf, nw, ns, nd, np) = inf_parts(next);
                            *from = nf; *wait = nw; kz.cdc.soft = ns; kz.cdc.dash = nd; kz.cdc.pat = np;
                        }
                    }
                    kz.cdc.from_cj = *from;
                    kz.cdc.wait = *wait;
                    self.save_wanted = true;
                }

                if cfg!(test) && verdict.is_none() && *tries + *whiffs >= 40 { verdict = Some("(test) faux jeu sans CDC".into()); }
            }
            Mission::Combos { .. } => {}
            Mission::Footstool { pct, tries, streak, okc, nostart, prior } if *pct >= 1000 => {
                let code = *pct;
                let (_, p0) = ferps_parts(code);
                let _ = prior;
                let sid = c.stage.id;
                let map = crate::brain::stage::known_name(sid).unwrap_or("map hors tournoi");
                let ewgf_hit = obs.hits.iter().any(|(h, _)| *h >= self.att.lt[0]);
                let table = |kz: &KzBrain| -> String { (1..=4u8).map(|d| { let (t, h) = kz.ferps_get(sid, code, d); format!("{} {}/{}", crate::brain::kz::di_name(d), h, t) }).collect::<Vec<_>>().join(", ") };
                if c.world().n_plats == 0 {
                    verdict = Some(format!("PAS DE PLATEFORME sur {} : maps Ferps encore à faire : {}", map, kz.ferps_maps_left().join(", ")));
                } else if kz.ferps_full(sid, code) {

                    verdict = Some(format!("déjà FINI sur {} | par DI : {}", map, table(kz)));
                } else if self.att.nl == 0 || !ewgf_hit {
                    *nostart += 1;
                    if *nostart >= 8 && *tries == 0 { verdict = Some(format!("PAS ENCORE à {} % : l'EWGF ne touche pas d'ici", p0)); }
                } else {
                    *tries += 1;
                    let ok = self.att.phase == 1 && self.att.d > 0.5;
                    if ok { *streak += 1; *okc += 1; } else { *streak = 0; }

                    let di = if kz.di_seen == 3 && kz.di_strong { 4 } else { kz.di_seen.clamp(1, 3) };
                    kz.ferps_note(sid, code, di, ok);

                    let sh = crate::brain::kz::FERPS_J_SHIFT.load(std::sync::atomic::Ordering::Relaxed);
                    kz.ferps_shift_note(sid, sh, ok);
                    crate::log!("[kazuyabot] f{} banc : {} : double saut de la Ferps décalé {:+} f -> {} | par décalage : {}", frame, map, sh,
                                if ok { "posé avec lui" } else { "raté" }, kz.ferps_shift_table(sid));
                    let tb = table(kz);
                    crate::log!("[kazuyabot] f{} banc : {} : EWGF > Ferps tech à {} % (départ {:+.0}) (DI {}) -> {}{} | par DI : {}", frame, map, p0, FERPS_OFFS[ferps_parts(code).0.min(4)], crate::brain::kz::di_name(di),
                                if ok { "sur la plateforme avec lui" } else if self.att.phase == 1 { "sur la plateforme, mais pas avec lui" } else { "pas monté" },
                                if obs.hits.len() >= 2 { " | il l'a retouché derrière" } else { "" }, tb);
                    if kz.ferps_full(sid, code) {
                        verdict = Some(format!("FINI sur {} à {} % : {} réussis sur {} cette session | par DI : {}", map, p0, okc, tries, tb));
                        if kz.ferps_map_done(sid) {
                            let left = kz.ferps_maps_left();
                            crate::log!("[kazuyabot] f{} banc : FERPS TECH FINI SUR {} (20 missions, toutes les DI) | maps encore à faire : {}", frame, map,
                                        if left.is_empty() { "AUCUNE, tout est labé".to_string() } else { left.join(", ") });
                            crate::input::bench_flash();
                        }
                    }
                    kz.save();
                    self.save_wanted = true;
                }
            }
            Mission::Footstool { pct, tries, streak, okc, nostart, prior } if (700..800).contains(pct) => {
                let p0 = *pct - 700;
                let _ = prior;
                if c.world().n_plats == 0 {
                    verdict = Some("PAS DE PLATEFORME sur cette scène : Wind God Step à faire sur une map à plateformes".into());
                } else if self.att.nl == 0 {
                    *nostart += 1;
                    if *nostart >= 8 { verdict = Some(format!("PAS ENCORE à {} % : le sature n'est pas parti (placement sur la plateforme)", p0)); }
                } else {
                    *tries += 1;
                    let hits = obs.hits.iter().filter(|(h, _)| *h >= self.att.lt[0]).count();
                    let ok = hits >= 3;
                    if ok { *streak += 1; *okc += 1; } else { *streak = 0; }

                    kz.wgs_note(p0 as f32, ok);
                    crate::log!("[kazuyabot] f{} banc : Wind God Step à {} % -> {} ({} coups après le sature ; réussis {}/{}) | par % (réussis/essais) : {} | {}", frame, p0,
                                if ok { "RÉUSSI" } else { "raté" }, hits, okc, tries, kz.wgs_table(), obs.names());
                    if *streak >= 3 { verdict = Some(format!("MAÎTRISÉ : 3 Wind God Step de suite à {} % ({} essais)", p0, tries)); }
                    else if *tries >= 10 { verdict = Some(format!("PAS ENCORE à {} % : {} réussis sur {} (réessayé au prochain tour)", p0, okc, tries)); }
                    self.save_wanted = true;
                }
                kz.lab_plat_spot = None;
            }
            Mission::Footstool { pct, tries, streak, okc, nostart, prior } => {
                let ewgf_hit = obs.hits.iter().any(|(h, _)| *h >= self.att.lt[0]);
                if self.att.nl == 0 || !ewgf_hit {
                    *nostart += 1;
                    self.notes.push(format!("EWGF > footstool : l'EWGF n'a pas touché | {}", obs.names()));
                    if *nostart >= 8 && *tries == 0 { verdict = Some(format!("PAS ENCORE à {} % : l'EWGF ne touche pas d'ici (réessayé au prochain tour)", pct)); }
                } else {
                    *tries += 1;
                    let full = matches!(*pct, 500..=699);
                    let fin_hit = self.att.nl >= 4 && obs.hits.iter().any(|(h, _)| *h >= self.att.lt[3]);
                    let ok = if full { fin_hit } else { kz.foot.ok > self.att.before[0] };
                    let tried = self.att.nl >= 2;
                    if ok { *streak += 1; *okc += 1; } else { *streak = 0; }
                    self.notes.push(format!("résultat EWGF > footstool à {} % : {} (réussis {}/{}, hauteur visée {:+.1}) | {}", pct,
                        if ok { "RÉUSSI" } else if tried { "raté" } else { "pas tenté (rien d'atteignable d'après le planificateur)" }, okc, tries, kz.foot.dy(), obs.names()));
                    crate::log!("[kazuyabot] f{} banc : EWGF > footstool à {} % -> {} (réussis {}/{})", frame, pct, if ok { "réussi" } else { "raté" }, okc, tries);
                    let need = if *prior { 2 } else { 3 };
                    if *streak >= need { verdict = Some(format!("MAÎTRISÉ : {} footstools de suite à {} % ({} essais)", need, pct, tries)); }
                    else if *tries >= 10 { verdict = Some(format!("PAS ENCORE à {} % : {} réussis sur {} (réessayé au prochain tour)", pct, okc, tries)); }
                    self.save_wanted = true;
                }
            }
            Mission::Route { seq, pct, tries, streak, okc, best, nostart, prior } => {
                let seq: &'static [K] = seq;
                let nl = (self.att.nl as usize).min(seq.len());
                let opp = kz.opp_name.clone();
                let n_links = seq.len().saturating_sub(1);
                let (lt0, lt1) = (self.att.lt[0], if nl >= 2 { self.att.lt[1] } else { u32::MAX });

                let start_missed = nl >= 1 && !(seq[0] == K::Grab && obs.grabbed) && !obs.hits.iter().any(|(h, _)| *h >= lt0 && *h < lt1);
                if nl == 0 || start_missed {

                    *nostart += 1;
                    self.notes.push(format!("départ {} : {} | {}", data::get(seq[0]).name, if nl == 0 { "pas parti" } else { "pas touché" }, obs.names()));

                    if *nostart >= 8 {
                        verdict = Some(format!("PAS ENCORE à {} % : le départ ({}) ne touche pas d'ici (réessayé au prochain tour)", pct, data::get(seq[0]).name));
                    }
                } else {
                    *tries += 1;
                    let (lt, lp) = (self.att.lt, self.att.lp);
                    let win = |i: usize| (lt[i.min(11)], if i + 1 < nl { lt[(i + 1).min(11)] } else { u32::MAX });
                    let (a0, b0) = win(0);
                    let start_hit = (seq[0] == K::Grab && obs.grabbed) || obs.hits.iter().any(|(h, _)| *h >= a0 && *h < b0);
                    let mut links_ok = 0usize;
                    let mut broke: Option<(usize, &'static str)> = None;
                    if !start_hit {
                        broke = Some((0, "le coup de départ n'a pas touché"));
                    } else {
                        for i in 1..seq.len() {
                            if i >= nl {

                                kz.book.learn(&opp, seq[i - 1], seq[i], o.percent, false);
                                broke = Some((i, "pas lancée : rien ne pouvait toucher à temps d'après le planificateur"));
                                break;
                            }
                            let (a, b) = win(i);
                            let mut any = false;
                            let mut ok = false;
                            for (h, hs) in obs.hits.iter() { if *h >= a && *h < b { any = true; if *hs { ok = true; } } }
                            kz.book.learn(&opp, seq[i - 1], seq[i], lp[i.min(11)], ok);
                            if ok { links_ok += 1; } else {
                                broke = Some((i, if any { "touché, mais il était déjà sorti du hitstun" } else { "dans le vide" }));
                                break;
                            }
                        }
                    }

                    let mut geo_note = String::new();
                    if let (Some((bi, _)), true) = (broke, self.att.geo_link > 0) {
                        if bi == self.att.geo_link as usize {
                            if let Some((dx, dy, vy)) = self.att.geo {
                                let r = data::get(K::Nair).reach;
                                let rising = vy > 0.0;
                                let (why, step) = if dy > r.y1 - 1.0 { ("trop haut", if rising { -1 } else { 1 }) }
                                    else if dy < r.y0 - kz.opp_size.1 + 3.0 { ("trop bas", if rising { 1 } else { -1 }) }
                                    else if dx > r.x1 + kz.opp_size.0 * 0.5 { ("trop loin devant", 0) }
                                    else if dx < r.x0 - kz.opp_size.0 * 0.5 { ("derrière", 0) }
                                    else { ("à portée (coup parti en retard ?)", 0) };
                                kz.para_shift = (kz.para_shift + step).clamp(-6, 6);
                                geo_note = format!(" ; nair : il était à x{:+.0} y{:+.0} ({}, {}) -> décalage {:+}", dx, dy, if rising { "il montait" } else { "il retombait" }, why, kz.para_shift);
                            }
                        }
                    }
                    *best = (*best).max(links_ok as u32);

                    let mut arm_note = String::new();
                    if let Some((a, i)) = self.att.arm {
                        let ok = start_hit && links_ok >= i;
                        kz.nair_arms.note(&opp, *pct as f32, a, ok);
                        kz.note_ff_nair(ok, frame);

                        let di = kz.di_seen;
                        let mut di_note = String::new();
                        if di > 0 {
                            let key = format!("{}#DI {}", opp, crate::brain::kz::di_name(di));
                            kz.nair_arms.note(&key, *pct as f32, a, ok);
                            let tally: Vec<String> = [1u8, 2, 3].iter().map(|d| {
                                let k = format!("{}#DI {}", opp, crate::brain::kz::di_name(*d));
                                let (t, h) = kz.nair_arms.rows.iter().filter(|r| r.0 == k).fold((0, 0), |acc, r| (acc.0 + r.3, acc.1 + r.4));
                                format!("{} {}/{}", crate::brain::kz::di_name(*d), h, t)
                            }).collect();
                            di_note = format!(" | DI {} ; nairs passés par DI : {}", crate::brain::kz::di_name(di), tally.join(", "));
                        }
                        arm_note = format!(" | réglage « {} » : {} ; à ce % : {}{}", crate::brain::kz::NairArms::name(a), if ok { "nair passé" } else { "raté" }, kz.nair_arms.table(&opp, *pct as f32), di_note);
                    }
                    let success = start_hit && links_ok == n_links;
                    if success { *streak += 1; *okc += 1; } else { *streak = 0; }

                    let mut di4 = String::new();
                    if self.mode == 4 {
                        let ni = seq.iter().position(|k| *k == K::Nair).unwrap_or(1);
                        let line = di_tab_note(&route_name(seq), *pct, self.di_first, start_hit && links_ok >= ni, success);
                        di4 = format!(" | LABO DI : cet essai DI {} | {}", if self.di_first == 0 { "pas lue" } else { crate::brain::kz::di_name(self.di_first) }, line);
                    }
                    let why = match broke {
                        None => String::new(),
                        Some((0, w)) => format!(" ; {}", w),
                        Some((i, w)) => format!(" ; cassé à {} : {}", data::get(seq[i]).name, w),
                    } + &geo_note;
                    self.notes.push(format!("résultat {} à {} % : {}/{} liens vrais{} (réussis {}/{}, record {}) | {}",
                        route_name(seq), pct, links_ok, n_links, why, okc, tries, best, obs.names()));

                    let spike = if seq.contains(&K::Nair) { format!(" | spike du nair : recouvrement visé {:.1}, mesuré {}", kz.spike.margin(), kz.spike.summary()) } else { String::new() };
                    crate::log!("[kazuyabot] f{} banc : {} à {} % -> {}/{} liens vrais{} (réussis {}/{}){}{}{}",
                                frame, route_name(seq), pct, links_ok, n_links, why, okc, tries, spike, arm_note, di4);

                    let nair = self.mode >= 2;
                    let need = if *prior { 2 } else if nair { 4 } else { 3 };
                    if self.mode == 4 {
                        if *tries >= DI_TRIES {
                            verdict = Some(format!("{} essais faits à {} % ({} entiers) : % suivant", tries, pct, okc));
                            for l in di_tab_all() { crate::log!("[kazuyabot] LABO DI, tableau : {}", l); }
                            let good = di_tab_good();
                            crate::log!("[kazuyabot] LABO DI : CE QUI MARCHE (7 sur 10 ou mieux) : {}", if good.is_empty() { "rien encore".to_string() } else { good.join(" ; ") });
                        }
                    } else if *streak >= need {
                        verdict = Some(format!("MAÎTRISÉ : {} vrais combos de suite à {} % ({} essais{})", need, pct, tries, if *prior { ", déjà maîtrisé sur lui ou un perso proche" } else { "" }));
                    } else if *tries >= if nair { 12 } else { 10 } {
                        verdict = Some(format!("PAS ENCORE à {} % : {} réussis sur {}, record {}/{} liens (réessayé au prochain tour)", pct, okc, tries, best, n_links));

                        let nm = Mission::Route { seq, pct: *pct, tries: 0, streak: 0, okc: 0, best: 0, nostart: 0, prior: false }.name();
                        if *okc == 0 && nair && demo_routes(kz).iter().any(|m| m.name() == nm) && !kz.demo_bad.contains(&nm) {
                            crate::log!("[kazuyabot] banc : « {} » (tirée de tes démos) jamais réussie en {} essais : bannie du labo", nm, tries);
                            kz.demo_bad.push(nm);
                            kz.save();
                        }
                    }
                    if verdict.is_some() {
                        crate::log!("[kazuyabot] banc : enchaînements mesurés sur {} : {}", if opp.is_empty() { "?" } else { &opp }, kz.book.table(&opp));
                    }
                    self.save_wanted = true;
                }
            }
            Mission::EwgfNair { next, tries, streak, misses, skipped } => {
                let next = *next;
                let ewgf_hit = obs.hits.first().map(|h| h.0);
                if self.att.phase < 2 || ewgf_hit.is_none() {

                    let nm = data::get(next).name;
                    let high = obs.pct0 > if next == K::CrouchJab { 30.0 } else { 50.0 };
                    if high { *skipped += 1; } else { *misses += 1; }
                    self.notes.push(format!("pas de {} cette fois ({}) | {}", nm, if ewgf_hit.is_none() { "l'EWGF ne l'a pas touché".to_string() }
                        else if high { format!("il était à {:.0} % : trop haut pour un {} après l'EWGF", obs.pct0, nm) } else { format!("pas de {} possible d'après la simulation", nm) }, obs.names()));
                    if *misses >= 12 { verdict = Some(format!("PAS PU (l'EWGF ou le {} ne partent pas sur ce CPU)", nm)); }
                    else if *skipped >= 40 { verdict = Some("PAS PU (le CPU reste trop haut en % : remets ses dégâts à 0)".into()); }
                } else {
                    *tries += 1;
                    let combo = obs.hits.iter().skip(1).any(|h| h.1);
                    let geo = self.att.geo;
                    let mut why = String::new();
                    if combo { *streak += 1; } else {
                        *streak = 0;

                        let r = data::get(next).reach;
                        if let Some((dx, dy, vy)) = geo {
                            let rising = vy > 0.0;
                            let step = if dy > r.y1 - 1.0 { why = "trop haut".into(); if rising { -1 } else { 1 } }
                                else if dy < r.y0 - kz.opp_size.1 + 3.0 { why = "trop bas".into(); if rising { 1 } else { -1 } }
                                else if dx > r.x1 + kz.opp_size.0 * 0.5 { why = "trop loin devant".into(); 0 }
                                else if dx < r.x0 - kz.opp_size.0 * 0.5 { why = "derrière".into(); 0 }
                                else { why = "à portée (DI, ou coup parti en retard)".into(); 0 };

                            if next == K::Nair { kz.para_shift = (kz.para_shift + step).clamp(-6, 6); }
                        }
                    }
                    self.notes.push(format!("résultat EWGF > {} : {}{} | au contact prévu il était à {} | décalage {:+} | {}", data::get(next).name, if combo { "VRAI COMBO" } else { "raté" },
                        if why.is_empty() { String::new() } else { format!(" ({})", why) },
                        geo.map_or("?".to_string(), |(dx, dy, vy)| format!("x{:+.0} y{:+.0} ({})", dx, dy, if vy > 0.0 { "il montait" } else { "il retombait" })), kz.para_shift, obs.names()));
                    crate::log!("[kazuyabot] f{} banc : EWGF > {} {}{} (lui {:.0} %, décalage {:+})", frame, data::get(next).name, if combo { "VRAI COMBO" } else { "raté" },
                        if why.is_empty() { String::new() } else { format!(" ({})", why) }, o.percent, kz.para_shift);
                    if *streak >= 3 {

                        let opp = kz.opp_name.clone();
                        kz.links.forget(&opp, K::Ewgf, next);
                        for _ in 0..3 { kz.links.learn(&opp, K::Ewgf, next, true); }
                        verdict = Some(format!("MAÎTRISÉ : 3 vrais combos de suite ({} essais{})", tries, if next == K::Nair { format!(", décalage de la paralysie {:+}", kz.para_shift) } else { String::new() }));
                    }
                    else if *tries >= 30 { verdict = Some(format!("pas constant après {} essais (décalage {:+} gardé)", tries, kz.para_shift)); }
                }
            }
            Mission::Reach { mv, d, hit, miss, tries } => {
                *tries += 1;
                let dist = self.att.d;
                let touched = if *mv == K::Grab { obs.grabbed } else { !obs.hits.is_empty() };
                let came = match mv {
                    K::Ewgf => obs.first(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F, 0).is_some(),
                    K::CrouchJab => obs.first(*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2, 0).is_some(),
                    _ => obs.first(*FIGHTER_STATUS_KIND_CATCH, 0).is_some() || obs.grabbed,
                };
                self.notes.push(format!("résultat portée {} à {:.1} : {} | {}", data::get(*mv).name, dist, if !came { "le coup n'est pas sorti" } else if touched { "TOUCHÉ" } else { "raté" }, obs.names()));
                if came {
                    if touched { *hit = Some(hit.map_or(dist, |h| h.max(dist))); } else { *miss = Some(miss.map_or(dist, |m| m.min(dist))); }
                }
                let model = Self::model_reach(kz, *mv);
                *d = match (*hit, *miss) {
                    (Some(h), Some(ms)) if ms > h => (h + ms) / 2.0,
                    (Some(h), Some(_)) => h + 1.0,
                    (Some(h), None) => h + 3.0,
                    (None, Some(ms)) => (ms - 3.0).max(4.0),
                    (None, None) => model,
                }.clamp(4.0, 40.0);
                let narrow = matches!((*hit, *miss), (Some(h), Some(ms)) if ms - h <= 1.2 && ms > h);
                if narrow || *tries >= 14 {
                    match (*hit, *miss) {

                        (Some(h), Some(ms)) if ms > h => {
                            let delta = (h - model).clamp(-6.0, 6.0);
                            kz.set_reach(*mv, h, delta);
                            verdict = Some(format!("touche jusqu'à {:.1}, rate à {:.1} ; simulation {:.1} -> correction {:+.1} appliquée", h, ms, model, delta));
                        }
                        (Some(h), _) => verdict = Some(format!("touche jusqu'à {:.1} au moins, pas de limite trouvée ({} essais) : pas de correction", h, tries)),
                        (None, _) => verdict = Some(format!("jamais touché ({} essais) : pas de correction", tries)),
                    }
                }
            }
        }

        if let Some(v) = &verdict {
            if matches!(m, Mission::Route { .. } | Mission::Footstool { .. }) {
                let opp = kz.opp_name.clone();
                if v.starts_with("MAÎTRISÉ") { kz.book.set_mastered(&opp, &m.name()); }
                else if v.starts_with("PAS ENCORE") {
                    let ok = match &m { Mission::Route { okc, .. } | Mission::Footstool { okc, .. } => *okc, _ => 0 };
                    kz.book.note_fail(&opp, &m.name(), ok);
                    if kz.book.is_done(&opp, &m.name()) {
                        self.say(frame, format!("{} : fini pour {} ({})", m.name(), opp, if ok == 0 && kz.book.failed.iter().any(|f| f.0 == opp && f.1 == m.name() && f.3 == 0) { "ne combote pas sur lui à ce %" } else { "pas constant" }));
                    }
                }
                self.save_wanted = true;
            }
        }
        self.missions[self.mi] = m;
        if let Some(v) = verdict { self.finish(frame, v); }
    }

    fn model_reach(kz: &KzBrain, mv: K) -> f32 {
        let m = data::get(mv);
        kz.dx(mv) + m.reach.x1 + kz.opp_size.0 / 2.0 - plan::MIN_DEPTH
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn your_method_goes_first() {

        assert_eq!(human_method(EarlyKind::Crouch, 2, 1, 4), Some((1, 1)));
        assert_eq!(human_method(EarlyKind::Dash, 1, 6, 4), Some((4, 1)));

        assert_eq!(human_method(EarlyKind::Dash, 4, 6, 7), Some((12, 3)));
        let h = crate::brain::lab::Hints { cdc: vec![(EarlyKind::Dash, 4, 6, 7)], dthrow_faf: Some(51) };
        let b = Bench::with_hints(&h);
        assert!(b.missions.iter().any(|m| matches!(m, Mission::Dthrow { faf: 51, .. })));
        assert!(matches!(&b.missions[1], Mission::Cdc { kind: EarlyKind::Dash, cands, .. } if cands == &vec![(12usize, 3usize)]));
        assert!(matches!(b.missions.last(), Some(Mission::Combos { .. })), "le tour finit par les combos");
        assert!(b.missions.iter().any(|m| matches!(m, Mission::EwgfNair { .. })), "EWGF > nair au labo");
        assert!(!b.missions.iter().any(|m| matches!(m, Mission::Input { cm: Cmd::Btilt, .. })), "plus de coups au hasard");
    }
    #[test]
    fn missions_in_order() {
        let b = Bench::new();
        println!("{} missions", b.missions.len());
        let names: Vec<String> = b.missions.iter().map(|m| m.name()).collect();
        assert!(names[0].contains("EWGF"));

        assert_eq!(names.iter().filter(|n| n.contains("infini")).count(), 1, "l'infini au banc");
        let pos = |what: &str| names.iter().position(|n| n.contains(what)).unwrap();
        assert!(pos("infini") == 2 && pos("infini") < pos("EWGF > nair") && pos("infini") < pos("dthrow"));
        assert_eq!(names.iter().filter(|n| n.contains("crouch dash cancel")).count(), 1, "un seul CDC");
        assert!(!names.iter().any(|n| n.contains("dftilt")), "plus de coups au hasard");
        assert!(names.iter().any(|n| n.contains("dthrow")));
        assert!(b.missions.len() >= 9 && b.missions.len() <= 11, "{}", b.missions.len());
    }
}

#[cfg(test)]
mod infinite_search_v67 {
    use super::*;
    #[test]
    fn cells_round_trip_and_cover_the_grid() {
        let all = inf_all();
        assert_eq!(all.len(), 6 * 5 * 6 * 4);
        for c in &all { let (f, w, s, d, p) = inf_parts(*c); assert_eq!(inf_cell(f, w, s, d, p), *c); }
    }
    #[test]
    fn search_goes_outward_from_the_record_and_never_ends() {
        let center = inf_start();
        let mut tested = vec![center];
        let n1 = inf_next(center, &tested).unwrap();
        let (cf, cw, cs, cd, cp) = inf_parts(center);
        let dist = |c: u32| { let (f, w, s, d, p) = inf_parts(c); f.abs_diff(cf) + w.abs_diff(cw) + (s as u32).abs_diff(cs as u32) + d.abs_diff(cd) + (p as u32).abs_diff(cp as u32) };
        assert_eq!(dist(n1), 1);

        let mut last = 0;
        for _ in 0..150 { let n = inf_next(center, &tested).unwrap(); assert!(!tested.contains(&n)); assert!(dist(n) >= last); last = dist(n); tested.push(n); }

        assert!(inf_next(center, &inf_all()).is_none());
    }
}

#[cfg(test)]
mod combo_lab_v69 {
    use super::*;
    use crate::brain::kz::routes::{self, Spot};
    #[test]
    fn every_route_is_a_real_route() {

        for (seq, pcts) in ROUTES {
            assert!(seq.len() >= 2 && seq.len() <= 12, "{}", route_name(seq));
            for p in pcts.iter() {
                for w in seq.windows(2) {
                    let ok = [true, false].iter().any(|g| {
                        let s = Spot { pct: *p as f32 + 15.0, grounded: *g, near_ledge: false, rage: false, low: !*g, off: false };
                        routes::allowed(w[0], w[1], s) || routes::kill_ok(w[0], w[1], s)
                    });
                    assert!(ok, "{} à {} % : {} > {} hors des routes", route_name(seq), p, data::get(w[0]).name, data::get(w[1]).name);
                }
            }
        }
        let all = route_missions();
        assert!(all.len() >= 40, "{} essais de routes", all.len());
        let names: Vec<String> = all.iter().map(|m| m.name()).collect();
        assert!(names.iter().any(|n| n == "crouch jab > EWGF à 0 %"));
        assert!(names.iter().any(|n| n == "grab, dthrow > EWGF à 60 %"));
        assert!(names.iter().any(|n| n == "EWGF > nair > EWGF à 40 %"));
    }
    #[test]
    fn the_book_learns_by_percent() {
        let mut b = crate::brain::kz::ComboBook::default();
        assert_eq!(b.factor("mario", K::Grab, K::Ewgf, 70.0), 1.0);
        for _ in 0..3 { b.learn("mario", K::Grab, K::Ewgf, 70.0, false); }
        for _ in 0..3 { b.learn("mario", K::Grab, K::Ewgf, 10.0, true); }

        assert_eq!(b.factor("mario", K::Grab, K::Ewgf, 65.0), 0.0);
        assert!(b.factor("mario", K::Grab, K::Ewgf, 5.0) >= 1.0);

        assert!(b.factor("fox", K::Grab, K::Ewgf, 65.0) > 0.0);
        for _ in 0..12 { b.learn("luigi", K::Grab, K::Ewgf, 70.0, false); }
        assert_eq!(b.factor("fox", K::Grab, K::Ewgf, 65.0), 0.0);

        b.note_body("mario", 98.0, 0.087, 1.5);
        b.note_body("luigi", 97.0, 0.069, 1.34);
        b.note_body("bowser", 135.0, 0.13, 1.6);
        assert!(b.sim("mario", "luigi") > b.sim("mario", "bowser"));
        b.set_mastered("luigi", "crouch jab > EWGF à 0 %");
        assert!(b.mastered_by_similar("mario", "crouch jab > EWGF à 0 %") > 0.3);
        assert!(b.is_mastered("luigi", "crouch jab > EWGF à 0 %") && !b.is_mastered("mario", "crouch jab > EWGF à 0 %"));

        for _ in 0..3 { b.note_fail("mario", "dthrow > EWGF à 90 %", 0); }
        assert!(b.is_done("mario", "dthrow > EWGF à 90 %"));
        for _ in 0..3 { b.note_fail("mario", "EWGF > nair à 60 %", 1); }
        assert!(!b.is_done("mario", "EWGF > nair à 60 %"));
        for _ in 0..2 { b.note_fail("mario", "EWGF > nair à 60 %", 0); }
        assert!(b.is_done("mario", "EWGF > nair à 60 %"));
        assert!(b.table("mario").contains("grab > EWGF") || b.table("mario").contains("EWGF"), "{}", b.table("mario"));
    }
}

#[cfg(test)]
mod per_character_v74 {
    use super::*;
    #[test]
    fn mastered_routes_are_skipped_and_similar_ones_go_first() {
        let mut kz = KzBrain::new();
        kz.opp_name = "mario".into();
        kz.book.note_body("luigi", 97.0, 0.069, 1.34);
        kz.book.set_mastered("mario", "crouch jab > EWGF à 0 %");
        kz.book.set_mastered("mario", "crouch jab > EWGF à 30 %");
        kz.book.set_mastered("luigi", "dftilt > EWGF à 40 %");
        let mut b = Bench::new();
        b.missions = route_missions();
        let total = b.missions.len();
        let body = crate::brain::physics::Body { weight: 98.0, gravity: 0.087, fall_speed: 1.5, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 };
        b.prepare_for(&mut kz, &body, 0);
        assert_eq!(b.missions.len(), total - 2, "les 2 routes maîtrisées sur Mario sont retirées");
        assert_eq!(b.missions[0].name(), "dftilt > EWGF à 40 %", "celle de Luigi (proche) d'abord");
        assert!(matches!(b.missions[0], Mission::Route { prior: true, .. }));
        assert!(matches!(b.missions[1], Mission::Route { prior: false, .. }));
    }
}
