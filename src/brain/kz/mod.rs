
pub mod bench;
pub mod bodies;
pub mod cdloop;
pub mod cmd;
pub mod data;
pub mod macros;
pub mod plan;
pub mod play;
pub mod rescue;
pub mod routes;
pub mod chars;
pub mod sits;

use crate::game_state::FighterSnapshot;
use crate::input::BotInput;
use data::K;
use serde::{Deserialize, Serialize};
use smash::lib::lua_const::*;
use std::sync::atomic::{AtomicBool, Ordering};

static KAZUYA: AtomicBool = AtomicBool::new(false);
pub fn is_kazuya() -> bool { KAZUYA.load(Ordering::Relaxed) }
pub fn set_kazuya(on: bool) { KAZUYA.store(on, Ordering::Relaxed); }

static OPP_FACER: AtomicBool = AtomicBool::new(false);
pub fn opp_facer() -> bool { OPP_FACER.load(Ordering::Relaxed) }
pub fn set_opp_facer(on: bool) { OPP_FACER.store(on, Ordering::Relaxed); }

pub fn free_status(s: i32) -> bool {
    [*FIGHTER_DEMON_STATUS_KIND_WALK_BACK, *FIGHTER_DEMON_STATUS_KIND_WALK_BRAKE_BACK, *FIGHTER_DEMON_STATUS_KIND_DASH_BACK,
     *FIGHTER_DEMON_STATUS_KIND_TURN_RUN_BACK, *FIGHTER_DEMON_STATUS_KIND_TURN_AUTO, *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO,

     *FIGHTER_STATUS_KIND_OTTOTTO, *FIGHTER_STATUS_KIND_OTTOTTO_WAIT].contains(&s)
}

pub fn move_name(p: &FighterSnapshot) -> Option<&'static str> {
    let s = p.status;
    let named: [(i32, &'static str); 24] = [
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, "WGF"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F, "EWGF"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2L, "dragon uppercut"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S, "spinning demon"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_1, "tombstone"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2, "crouch jab"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_3, "crouch spin kick"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_4, "demon god fist"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_1, "left splits kick"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_2, "uftilt"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_3, "dftilt"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_4, "dbtilt"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_5, "btilt"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_6, "ubtilt"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_COMBO, "10-hit combo"), (*FIGHTER_DEMON_STATUS_KIND_FLASH_PUNCH, "flash punch"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE, "rage drive"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_GROUND, "rage drive"),
        (*FIGHTER_DEMON_STATUS_KIND_THROW_COMMAND, "gates of hell"), (*FIGHTER_DEMON_STATUS_KIND_SPECIAL_S_HIT, "devil fist"),
        (*FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_GROUND, "heaven's door"), (*FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_RISE, "devil wings"),
        (*FIGHTER_DEMON_STATUS_KIND_SPECIAL_N_GROUND_SHOOT, "devil blaster"), (*FIGHTER_DEMON_STATUS_KIND_SPECIAL_N_AIR_SHOOT, "devil blaster"),
    ];
    if let Some((_, n)) = named.iter().find(|(k, _)| *k == s) { return Some(n); }
    Some(if s == *FIGHTER_STATUS_KIND_SPECIAL_S { "devil fist" }
        else if s == *FIGHTER_STATUS_KIND_SPECIAL_LW { "heaven's door" }
        else if s == *FIGHTER_STATUS_KIND_SPECIAL_HI { "devil wings" }
        else if s == *FIGHTER_STATUS_KIND_SPECIAL_N { "devil blaster" }
        else { return None })
}

#[derive(Default, Clone, Copy)]
pub struct Stale { recent: [Option<K>; 9] }
impl Stale {
    pub fn push(&mut self, id: K) { self.recent.rotate_right(1); self.recent[0] = Some(id); }
    pub fn factor(&self, id: K) -> f32 {
        let mut f = 1.0;
        let mut found = false;
        for (i, m) in self.recent.iter().enumerate() { if *m == Some(id) { f -= 0.09 - 0.01 * i as f32; found = true; } }
        if found { f.max(0.5) } else { 1.05 }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct CdLearn {

    pub disp: Vec<f32>,
    pub disp_n: Vec<u32>,

    pub chain_at: u32,
    pub chain_ok: u32,
    pub chain_fail: u32,

    pub best_ok: u32,
    pub worst_fail: u32,

    pub game_cancel: i32,

    #[serde(default)]
    pub v: u32,
}

impl Default for CdLearn {
    fn default() -> Self {
        Self { disp: vec![0.0; 25], disp_n: vec![0; 25], chain_at: data::cd::CHAIN_DEFAULT, chain_ok: 0, chain_fail: 0, best_ok: 0,
               worst_fail: 0, game_cancel: -1, v: 32 }
    }
}

impl CdLearn {

    pub fn disp_at(&self, f: u32) -> f32 {
        let i = f as usize;
        if i < self.disp.len() && self.disp_n[i] >= 2 { self.disp[i] } else { data::cd::default_disp(f) }
    }

    pub fn cycle_dist(&self, c: u32) -> f32 { (1..=c + 1).map(|f| self.disp_at(f)).sum() }

    pub fn chain_works(&self) -> bool { self.chain_ok >= 1 || self.chain_fail < 10 }

    pub fn fastest_chain(&self) -> u32 {
        let speed = |c: u32| (2..=c).map(|f| self.disp_at(f)).sum::<f32>() / (c + 1) as f32;
        (13..=19u32).max_by(|a, b| speed(*a).partial_cmp(&speed(*b)).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(data::cd::CHAIN_DEFAULT)
    }
}

pub const EARLY_METHODS: usize = 13;
pub const EARLY_FRAMES: usize = 5;

pub const EARLY_AT: [u32; EARLY_FRAMES] = [3, 4, 5, 7, 10];

pub struct EarlyDef { pub name: &'static str, pub kind: EarlyKind, pub neutral: u32, pub x: f32, pub y: f32, pub hold: u32, pub shield: bool }
pub const EARLY_DEFS: [EarlyDef; EARLY_METHODS] = [
    EarlyDef { name: "neutre puis bas-arrière", kind: EarlyKind::Crouch, neutral: 1, x: -0.71, y: -0.71, hold: 3, shield: false },
    EarlyDef { name: "neutre 2f puis bas-arrière", kind: EarlyKind::Crouch, neutral: 2, x: -0.71, y: -0.71, hold: 3, shield: false },
    EarlyDef { name: "neutre puis haut", kind: EarlyKind::Stand, neutral: 1, x: 0.0, y: 1.0, hold: 2, shield: false },
    EarlyDef { name: "neutre 2f puis haut", kind: EarlyKind::Stand, neutral: 2, x: 0.0, y: 1.0, hold: 2, shield: false },
    EarlyDef { name: "neutre puis avant", kind: EarlyKind::Dash, neutral: 1, x: 1.0, y: 0.0, hold: 3, shield: false },
    EarlyDef { name: "neutre 2f puis avant", kind: EarlyKind::Dash, neutral: 2, x: 1.0, y: 0.0, hold: 3, shield: false },
    EarlyDef { name: "neutre puis arrière", kind: EarlyKind::Back, neutral: 1, x: -1.0, y: 0.0, hold: 2, shield: false },
    EarlyDef { name: "stick arrière", kind: EarlyKind::Back, neutral: 0, x: -1.0, y: 0.0, hold: 2, shield: false },
    EarlyDef { name: "neutre 3f puis bas-arrière", kind: EarlyKind::Crouch, neutral: 3, x: -0.71, y: -0.71, hold: 3, shield: false },
    EarlyDef { name: "neutre puis haut tenu", kind: EarlyKind::Stand, neutral: 1, x: 0.0, y: 1.0, hold: 4, shield: false },
    EarlyDef { name: "neutre puis haut-arrière", kind: EarlyKind::Stand, neutral: 1, x: -0.71, y: 0.71, hold: 2, shield: false },
    EarlyDef { name: "neutre puis haut-avant", kind: EarlyKind::Stand, neutral: 1, x: 0.71, y: 0.71, hold: 2, shield: false },

    EarlyDef { name: "neutre 4f puis avant", kind: EarlyKind::Dash, neutral: 4, x: 1.0, y: 0.0, hold: 3, shield: false },
];

pub fn early_neutral(m: usize) -> u32 { EARLY_DEFS[m.min(EARLY_METHODS - 1)].neutral }

pub fn early_hold(m: usize) -> u32 { EARLY_DEFS[m.min(EARLY_METHODS - 1)].hold }

pub fn early_valid(m: usize, at: u32) -> bool { at >= early_neutral(m) + 2 }

const OUTCOMES: usize = 6;
const TURN: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EarlyKind {

    Stand,

    Crouch,

    Back,

    Dash,
}
pub fn kind_idx(k: EarlyKind) -> usize { match k { EarlyKind::Stand => 0, EarlyKind::Crouch => 1, EarlyKind::Back => 2, EarlyKind::Dash => 3 } }

pub fn outcome_name(o: usize) -> &'static str { OUTCOME_NAMES[o.min(OUTCOMES - 1)] }
const OUTCOME_NAMES: [&str; OUTCOMES] = ["debout", "accroupi", "backdash", "dash", "demi-tour", "rien (il glisse)"];

pub fn early_kind(m: usize) -> EarlyKind { EARLY_DEFS[m.min(EARLY_METHODS - 1)].kind }
pub fn early_name(m: usize) -> &'static str { EARLY_DEFS[m.min(EARLY_METHODS - 1)].name }

pub fn early_input(m: usize) -> BotInput {
    let d = &EARLY_DEFS[m.min(EARLY_METHODS - 1)];
    BotInput { shield: d.shield, ..BotInput::stick(d.x, d.y) }
}

pub fn early_after_for(k: EarlyKind) -> BotInput { if k == EarlyKind::Crouch { BotInput::stick(0.0, -1.0) } else { BotInput::neutral() } }
pub fn early_after(m: usize) -> BotInput { early_after_for(early_kind(m)) }

pub fn early_steps(m: usize, fwd: impl Fn(BotInput) -> BotInput) -> Vec<crate::brain::phases::Step> {
    use crate::brain::phases::Step;
    let mut v = Vec::new();
    let nn = early_neutral(m);
    if nn > 0 { v.push(Step::Hold(nn, BotInput::neutral())); }
    v.push(Step::Hold(early_hold(m), fwd(early_input(m))));
    v
}

fn early_prior(m: usize, fi: usize, k: EarlyKind) -> f32 {
    let f = EARLY_AT[fi.min(EARLY_FRAMES - 1)];
    let d = &EARLY_DEFS[m.min(EARLY_METHODS - 1)];
    if !early_valid(m, f) { return 0.0; }
    if d.kind != k { return 0.03; }
    match d.kind {
        EarlyKind::Crouch => match f { 3 => 0.5, 4 | 5 => 0.6, 7 => 0.55, _ => 0.45 },
        EarlyKind::Stand => match f { 3 => 0.4, 4 | 5 => 0.5, 7 => 0.45, _ => 0.4 },
        EarlyKind::Dash => match f { 3 => 0.45, 4 | 5 => 0.5, 7 => 0.45, _ => 0.4 },
        EarlyKind::Back if d.neutral == 0 => match f { 3 => 0.75, 4 => 0.6, 5 => 0.5, _ => 0.35 },
        EarlyKind::Back => match f { 3 => 0.6, 4 | 5 => 0.55, _ => 0.4 },
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct EarlyLearn {

    pub counts: Vec<Vec<Vec<u32>>>,
}
impl Default for EarlyLearn { fn default() -> Self { Self { counts: vec![vec![vec![0; OUTCOMES]; EARLY_FRAMES]; EARLY_METHODS] } } }
impl EarlyLearn {
    fn fix(&mut self) {
        self.counts.resize(EARLY_METHODS, vec![vec![0; OUTCOMES]; EARLY_FRAMES]);
        for r in self.counts.iter_mut() {
            r.resize(EARLY_FRAMES, vec![0; OUTCOMES]);
            for c in r.iter_mut() { c.resize(OUTCOMES, 0); }
        }
    }
    fn tries(&self, m: usize, fi: usize) -> u32 { self.counts[m][fi].iter().sum() }

    pub fn outcomes(&self, m: usize, fi: usize) -> Vec<u32> { self.counts[m][fi].clone() }

    pub fn candidates(&self, kind: EarlyKind) -> Vec<(usize, usize)> {
        let mut v: Vec<(usize, usize, f32)> = Vec::new();
        for m in 0..EARLY_METHODS {
            if early_kind(m) != kind { continue; }
            for fi in 0..EARLY_FRAMES {
                if !early_valid(m, EARLY_AT[fi]) { continue; }
                v.push((m, fi, self.mean(m, fi, kind)));
            }
        }
        v.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
        v.into_iter().map(|(m, fi, _)| (m, fi)).collect()
    }

    pub fn mean(&self, m: usize, fi: usize, k: EarlyKind) -> f32 {
        let n = self.tries(m, fi) as f32;
        (self.counts[m][fi][kind_idx(k)] as f32 + 2.0 * early_prior(m, fi, k)) / (n + 2.0)
    }

    pub fn best(&self, kind: EarlyKind, late: bool) -> (usize, usize, f32) {
        let mut best = (0usize, 0usize, -1.0f32);
        for m in 0..EARLY_METHODS {
            for fi in 0..EARLY_FRAMES {
                if !early_valid(m, EARLY_AT[fi]) { continue; }
                let s = self.mean(m, fi, kind) + if late { 0.02 * fi as f32 } else { -0.005 * fi as f32 };
                if s > best.2 { best = (m, fi, s); }
            }
        }
        (best.0, best.1, self.mean(best.0, best.1, kind))
    }

    pub fn pick(&self, kind: EarlyKind, explore: f32, roll: f32, late: bool) -> (usize, usize) {
        let (m, fi, _) = self.best(kind, late);
        if roll >= explore { return (m, fi); }
        let mut least = (m, fi, u32::MAX);
        for mm in 0..EARLY_METHODS {
            for f in 0..EARLY_FRAMES {
                if early_prior(mm, f, kind) < 0.05 || !early_valid(mm, EARLY_AT[f]) { continue; }
                let n = self.tries(mm, f);
                if n < least.2 { least = (mm, f, n); }
            }
        }
        (least.0, least.1)
    }

    pub fn record(&mut self, m: usize, fi: usize, got: Option<EarlyKind>, turned: bool, want: EarlyKind, status: i32, frame: u64) {
        let o = if turned { TURN } else { got.map_or(OUTCOMES - 1, kind_idx) };
        self.counts[m][fi][o] += 1;
        let n = self.tries(m, fi);
        let ok = got == Some(want);
        if (ok && self.counts[m][fi][o] == 1) || (!ok && (n <= 2 || n % 5 == 0)) {
            crate::log!("[kazuyabot] f{} crouch dash : « {} » à la frame {} -> {}{} (statut {}, {} essai(s) ici)", frame, early_name(m), EARLY_AT[fi],
                        OUTCOME_NAMES[o], if ok { "" } else { " (voulu : autre)" }, cmd::status_name(status), n);
        }
    }
    pub fn summary(&self) -> String {
        let mut v = Vec::new();
        for m in 0..EARLY_METHODS {
            for fi in 0..EARLY_FRAMES {
                let n = self.tries(m, fi);
                if n == 0 { continue; }
                let parts: Vec<String> = (0..OUTCOMES).filter(|o| self.counts[m][fi][*o] > 0).map(|o| format!("{} {}", OUTCOME_NAMES[o], self.counts[m][fi][o])).collect();
                v.push(format!("{} f{} [{}]", early_name(m), EARLY_AT[fi], parts.join(", ")));
            }
        }
        if v.is_empty() { "aucune essayée".to_string() } else { v.join(", ") }
    }
}

#[derive(Clone, Debug)]
pub struct LatLearn {
    sent: std::collections::VecDeque<(u64, i8, i8)>,
    prev_obs: (i32, i32),
    pub samples: [u32; 10],

    pub obs: u32,

    pub prior: u32,
    logged: u32,

    cand: u16,

    est: u32,

    pend: u16,
    pend_n: u8,
    last_total: u32,
}
impl Default for LatLearn {
    fn default() -> Self { Self { sent: std::collections::VecDeque::new(), prev_obs: (0, 0), samples: [0; 10], obs: 0, prior: 3, logged: 0,
                                  cand: 0, est: 0, pend: 0, pend_n: 0, last_total: 0 } }
}
impl LatLearn {
    pub fn note_sent(&mut self, x: i8, y: i8, tick: u64) {
        self.sent.push_back((tick, x, y));
        while self.sent.len() > 16 { self.sent.pop_front(); }
    }

    fn count(&self) -> u32 { if self.obs > 0 { self.obs } else { self.samples.iter().sum() } }
    pub fn measured(&self) -> bool { self.count() >= 6 }
    pub fn total(&self) -> u32 {
        if self.count() < 6 { return self.prior; }

        if self.est != 0 { return self.est; }

        (1..10).rev().max_by_key(|k| self.samples[*k]).unwrap_or(3) as u32
    }

    fn settle(&mut self, mask: u16) {
        if self.cand == 0 { self.cand = mask; }
        else if self.cand & mask != 0 { self.cand &= mask; self.pend = 0; self.pend_n = 0; }
        else {
            if self.pend != 0 && self.pend & mask != 0 { self.pend &= mask; self.pend_n += 1; } else { self.pend = mask; self.pend_n = 1; }
            if self.pend_n >= 2 { self.cand = self.pend; self.pend = 0; self.pend_n = 0; }
        }
        let fits = |k: u32| (self.cand >> k) & 1 == 1;
        if self.est != 0 && fits(self.est) { return; }

        let prev = self.est;
        if let Some(k) = (1..10u32).filter(|k| fits(*k)).min_by_key(|k| (if prev == 0 { 0 } else { k.abs_diff(prev) }, *k)) { self.est = k; }
    }

    pub fn observe(&mut self, ox: f32, oy: f32, tick: u64) {
        let o = ((ox * 127.0) as i32, (oy * 127.0) as i32);
        let near = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs() <= 30 && (a.1 - b.1).abs() <= 30;
        let jumped = !near(o, self.prev_obs) && (o.0.abs() > 60 || o.1.abs() > 60);
        self.prev_obs = o;
        if !jumped { return; }

        let mut any = false;
        let mut mask = 0u16;
        for k in 1..10u64 {
            let at = |t: u64| self.sent.iter().find(|e| e.0 == t).map(|e| (e.1 as i32, e.2 as i32));
            let (Some(cur), Some(before)) = (at(tick.saturating_sub(k)), at(tick.saturating_sub(k + 1))) else { continue };
            if near(cur, o) && !near(before, o) { self.samples[k as usize] += 1; any = true; mask |= 1u16 << k; }
        }
        if any {
            self.settle(mask);
            self.obs += 1;
            let now_total = self.total();
            if self.obs >= 6 && self.last_total != 0 && now_total != self.last_total {
                crate::log!("[kazuyabot] délai des inputs : passé de {} à {} frames ({})", self.last_total, now_total, if now_total >= 3 { "en ligne" } else { "hors ligne" });
            }
            if self.obs >= 6 { self.last_total = now_total; }
            let n = self.obs;
            if n == 6 || (n % 50 == 0 && self.logged < 6) {
                self.logged += 1;
                crate::log!("[kazuyabot] délai des inputs mesuré : {} frames ({} mesures)", self.total(), n);
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct EarlyWatch { pub m: usize, pub fi: usize, pub at: u64, pub want: EarlyKind }

pub const CDC_ANGLES: [(i8, i8); 8] = [(0, -127), (0, -92), (0, -82), (-30, -90), (-60, -90), (-90, -90), (20, -85), (-45, -70)];
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct CdcLearn { pub wait: u32, pub ok: u32, pub fail: u32,

    #[serde(default)] pub from_cj: u32,

    #[serde(default)] pub cd_ok: u32,

    #[serde(default)] pub soft: u8,

    #[serde(default)] pub pairs: bool,

    #[serde(default)] pub dash: u32,

    #[serde(default)] pub pat: u8,

    #[serde(default)] pub v68: bool,

    #[serde(default)] pub v88: bool,
    #[serde(default)] pub v89: bool,

    #[serde(default)] pub found: Option<u32>,
    #[serde(default)] pub by_pct: Vec<(u32, u32, u32)>,

    #[serde(default)] pub best_links: u32,
    #[serde(default)] pub center: Option<u32>,
    #[serde(default)] pub tested: Vec<u32>,
    #[serde(default)] pub target: u32,
    #[serde(default)] pub grid_rounds: u32 }
impl Default for CdcLearn { fn default() -> Self { Self { wait: 1, ok: 0, fail: 0, from_cj: 0, cd_ok: 0, soft: 0, pairs: false,
    dash: 0, pat: 0, v68: true, v88: true, v89: true, found: None, by_pct: Vec::new(), best_links: 0, center: None, tested: Vec::new(), target: 0, grid_rounds: 0 } } }

pub fn cell_parts(c: u32) -> (u32, u32, u8, u32, u8) { (c & 15, (c >> 4) & 15, ((c >> 8) & 7) as u8, (c >> 11) & 7, ((c >> 14) & 3) as u8) }
impl CdcLearn {

    pub fn inf_with(soft: u8, dash: u32) -> (u32, u32, i8, i8) { let (x, y) = CDC_ANGLES[(soft as usize).min(CDC_ANGLES.len() - 1)]; (dash / 2, 1 + dash % 2, x, y) }

    pub fn keep_found(&mut self) {
        if self.v89 && self.pairs && self.found.is_none() {
            self.found = self.center;
            if self.by_pct.is_empty() { self.by_pct = vec![(0, 7, 0), (5, 7, 7), (9, 5, 5), (13, 6, 6)]; }
        }
    }

    pub fn note_pct(&mut self, pct: f32, ok: bool) {
        let t = (pct.max(0.0) / 10.0) as u32;
        match self.by_pct.iter_mut().find(|r| r.0 == t) { Some(r) => { r.1 += 1; if ok { r.2 += 1; } } None => self.by_pct.push((t, 1, ok as u32)) }
        self.by_pct.sort_by_key(|r| r.0);
    }

    pub fn works_at(&self, pct: f32) -> bool {
        if !self.pairs || self.found.is_none() { return false; }
        let t = (pct.max(0.0) / 10.0) as u32;
        let good = |r: &(u32, u32, u32)| r.2 * 3 >= r.1 * 2;
        if let Some(r) = self.by_pct.iter().find(|r| r.0 == t && r.1 >= 2) { return good(r); }
        self.by_pct.iter().filter(|r| r.0 < t && r.1 >= 2).last().map_or(false, good)
    }

    pub fn min_pct(&self) -> f32 {
        if !self.pairs || self.found.is_none() { return f32::MAX; }
        let good = |r: &(u32, u32, u32)| r.1 >= 2 && r.2 * 3 >= r.1 * 2;
        let mut best = f32::MAX;
        for r in self.by_pct.iter().rev() { if r.1 < 2 { continue; } if good(r) { best = r.0 as f32 * 10.0; } else { break; } }
        best
    }

    pub fn pct_todo(&self, pcts: &[f32]) -> Option<f32> {
        pcts.iter().copied().filter(|p| self.by_pct.iter().find(|r| r.0 == (*p / 10.0) as u32).map_or(0, |r| r.1) < 3)
            .min_by_key(|p| self.by_pct.iter().find(|r| r.0 == (*p / 10.0) as u32).map_or(0, |r| r.1))
    }

    pub fn down(&self) -> i8 { self.angle().1 }

    pub fn angle(&self) -> (i8, i8) { CDC_ANGLES[(self.soft as usize).min(CDC_ANGLES.len() - 1)] }

    pub fn inf(&self) -> (u32, u32, i8, i8) { let (x, y) = self.angle(); (self.dash / 2, 1 + self.dash % 2, x, y) }

    pub fn adapt(&mut self, status: i32) -> &'static str {
        let dsmash = [*FIGHTER_STATUS_KIND_ATTACK_LW4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD].contains(&status);
        let dtilt = status == *FIGHTER_STATUS_KIND_ATTACK_LW3;
        if dsmash && self.soft < 2 { self.soft += 1; "down smash : bas plus doux" }
        else if dtilt && self.soft > 0 { self.soft -= 1; if self.wait < 6 { self.wait += 1; } "down tilt : bas plus franc, une frame accroupi de plus" }
        else { if self.ok == 0 && self.wait < 6 { self.wait += 1; } "une frame accroupi de plus" }
    }
    pub fn reliability(&self) -> f32 {
        if self.ok + self.fail == 0 { 0.5 } else { (self.ok as f32 + 0.5) / (self.ok as f32 + self.fail as f32 + 1.0) }
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct LoopLearn { pub tries: u32, pub links: u32 }
impl LoopLearn {

    pub fn link(&self) -> f32 { (self.links as f32 + 4.0) / (self.tries as f32 + 5.0) }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct ParaLearn { pub n: u32, pub release: f32, pub act: f32 }
impl ParaLearn {
    pub fn learned(&self) -> Option<(u32, u32)> { (self.n >= 1).then(|| (self.release.round().max(1.0) as u32, self.act.round().max(1.0) as u32)) }
    fn add(&mut self, rel: u32, act: u32) {
        self.n += 1;
        let k = 1.0 / self.n.min(8) as f32;
        self.release += k * (rel as f32 - self.release);
        self.act += k * (act as f32 - self.act);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ParaWatch { pub hit: u64, pub release: Option<u64>, pub act: Option<u64>, pub y0: f32, pub dy12: Option<f32>,

    pub grounded: bool, pub facing: f32, pub planned: bool,

    pub prev_oy: f32, pub rise: u32, pub rise_from: u64 }

#[derive(Clone, Debug)]
pub struct TrajWatch { pub mv: K, pub hit: u64, pub pct: f32, pub grounded: bool, pub release: Option<(u64, f32, f32, f32, f32, f32)>,
                       pub pts: Vec<(f32, f32)>, pub last: (f32, f32),

                       pub ratios: Vec<f32>, pub prev_kin: f32,

                       pub mags: Vec<f32>, pub esc0: i32, pub esc_free: Option<u64>, pub inv: i32 }

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct JumpLearn {

    pub apex: f32, pub n: u32,

    #[serde(skip)] pub on: bool,
    #[serde(skip)] pub k: u32,
    #[serde(skip)] pub y0: f32,
    #[serde(skip)] pub full: bool,
    #[serde(skip)] squat: bool,
    #[serde(skip)] top: f32,
    #[serde(skip)] clean: bool,
    #[serde(skip)] heights: [f32; 18],
    #[serde(skip)] speeds: [f32; 6],
    #[serde(skip)] logged: u32,
    #[serde(skip)] logged_short: u32,

    #[serde(default)] pub lift_sum: [f32; 5],
    #[serde(default)] pub lift_n: [u32; 5],
    #[serde(skip)] prev_y: f32,
    #[serde(skip)] prev_step: f32,
    #[serde(skip)] prev_jump: bool,
    #[serde(skip)] lift_logged: u32,
}

pub fn lift_bucket(n: u32) -> usize { ((n.max(1) - 1) / 3).min(4) as usize }
impl JumpLearn {

    pub fn scale(&self) -> f32 { if self.n >= 2 { (self.apex / data::stats::FULL_HOP_APEX).clamp(0.95, 1.05) } else { 1.0 } }

    pub fn lift(&self) -> [f32; 5] {
        let mut out = data::stats::AERIAL_LIFT;
        for b in 0..5 { if self.lift_n[b] >= 2 { out[b] = (self.lift_sum[b] / self.lift_n[b] as f32).clamp(0.0, 6.0); } }
        out
    }

    pub fn air_k(&self, p: &FighterSnapshot) -> u32 {
        if self.on && !p.grounded && p.status == *FIGHTER_STATUS_KIND_JUMP { self.k } else { 0 }
    }

    pub fn rising_full(&self, p: &FighterSnapshot) -> bool {
        self.on && self.full && !p.grounded && self.k > 0 && (self.k as usize) < data::stats::FULL_HOP_RISE.len()
    }
    pub fn observe(&mut self, p: &FighterSnapshot, frame: u64) {
        let st = p.status;
        if st == *FIGHTER_STATUS_KIND_JUMP_SQUAT { self.squat = true; self.on = false; self.y0 = p.pos_y; return; }
        if self.squat {
            self.squat = false;
            if !p.grounded && st == *FIGHTER_STATUS_KIND_JUMP {
                let h = p.pos_y - self.y0;
                self.on = true; self.k = 1; self.full = h > 2.5; self.top = h; self.clean = true;
                self.prev_jump = true; self.prev_step = h; self.prev_y = p.pos_y;
                self.heights = [0.0; 18]; self.heights[0] = h;
                self.speeds = [0.0; 6]; self.speeds[0] = p.speed_y;
                return;
            }
        }
        if !self.on { return; }
        let ended = p.grounded || p.in_hitstun() || p.is_held() || st == *FIGHTER_STATUS_KIND_JUMP_AERIAL || st == *FIGHTER_STATUS_KIND_CLIFF_CATCH;
        if ended {

            if self.full && self.clean && self.k >= 16 && self.top > 10.0 && self.top < 30.0 {
                self.apex = if self.n == 0 { self.top } else { (self.apex * self.n.min(9) as f32 + self.top) / (self.n.min(9) + 1) as f32 };
                self.n += 1;
                if self.logged < 4 {
                    self.logged += 1;
                    let hs: Vec<String> = self.heights.iter().take(16).map(|h| format!("{:.1}", h)).collect();
                    let vs: Vec<String> = self.speeds.iter().map(|v| format!("{:.2}", v)).collect();
                    crate::log!("[kazuyabot] f{} saut complet mesuré : sommet {:.1} (table {:.1}, moyenne {:.1} sur {}) | hauteur par frame [{}] | vitesse annoncée par le jeu [{}]",
                                frame, self.top, data::stats::FULL_HOP_APEX, self.apex, self.n, hs.join(" "), vs.join(" "));
                }
            }

            if !self.full && self.clean && self.k >= 14 && self.top > 6.0 && self.top < 20.0 && self.logged_short < 2 {
                self.logged_short += 1;
                let hs: Vec<String> = self.heights.iter().take(16).map(|h| format!("{:.1}", h)).collect();
                let vs: Vec<String> = self.speeds.iter().map(|v| format!("{:.2}", v)).collect();
                crate::log!("[kazuyabot] f{} short hop mesuré : sommet {:.1} (modèle {:.1}) | hauteur par frame [{}] | vitesse annoncée par le jeu [{}]",
                            frame, self.top, data::stats::SHORT_HOP_APEX, hs.join(" "), vs.join(" "));
            }
            self.on = false; self.k = 0;
            return;
        }
        self.k += 1;
        let h = p.pos_y - self.y0;

        if self.prev_jump && st == *FIGHTER_STATUS_KIND_ATTACK_AIR && self.k >= 3 && !p.in_hitlag {
            let rise = &data::stats::FULL_HOP_RISE;
            let expected = if self.full && (self.k as usize) <= rise.len() { rise[self.k as usize - 1] } else { self.prev_step - data::stats::GRAVITY };
            let pop = (p.pos_y - self.prev_y) - expected;
            if (-1.5..=8.0).contains(&pop) {
                let b = lift_bucket(self.k);

                if self.lift_n[b] >= 12 { self.lift_sum[b] *= 11.0 / 12.0; self.lift_n[b] = 11; }
                self.lift_sum[b] += pop; self.lift_n[b] += 1;
                if self.lift_logged < 10 {
                    self.lift_logged += 1;
                    crate::log!("[kazuyabot] f{} aerial lancée à la frame {} en l'air du saut : la position de Kazuya monte de {:+.1} d'un coup (labo {:.1} ; moyenne de la tranche {:.1} sur {})",
                                frame, self.k, pop, data::stats::AERIAL_LIFT[b], self.lift_sum[b] / self.lift_n[b] as f32, self.lift_n[b]);
                }
            }
        }
        self.prev_jump = st == *FIGHTER_STATUS_KIND_JUMP;
        self.prev_step = p.pos_y - self.prev_y;
        self.prev_y = p.pos_y;
        if (self.k as usize) <= 18 { self.heights[self.k as usize - 1] = h; }
        if (self.k as usize) <= 6 { self.speeds[self.k as usize - 1] = p.speed_y; }

        if st != *FIGHTER_STATUS_KIND_JUMP && st != *FIGHTER_STATUS_KIND_FALL && self.k < 16 { self.clean = false; }
        if h > self.top { self.top = h; }
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct DjLearn { pub n: u32, pub delay: f32, pub height: f32, pub cn: u32, pub c_delay: f32, pub c_height: f32,

    #[serde(default)] pub xn: u32, #[serde(default)] pub c_vx: f32 }

pub const DJ_HOVER_MIN: u32 = 8;
impl DjLearn {
    pub fn model(&self) -> plan::DjModel {
        let g = data::stats::GRAVITY;
        let d = plan::DjModel::default();

        let (delay, vy) = if self.n >= 1 { (self.delay.round().max(DJ_HOVER_MIN as f32) as u32, (2.0 * g * self.height.max(5.0)).sqrt()) } else { (d.delay.max(DJ_HOVER_MIN), d.vy) };
        let (c_delay, c_vy) = if self.cn >= 1 { (self.c_delay.round().max(1.0) as u32, (2.0 * g * self.c_height.max(5.0)).sqrt()) } else { (d.c_delay, d.c_vy) };
        let c_vx = if self.xn >= 1 { self.c_vx.clamp(0.3, 2.5) } else { d.c_vx };
        plan::DjModel { delay, vy, c_delay, c_vy, c_vx }
    }
    fn add(&mut self, djc: bool, delay: u32, height: f32) {
        if djc {
            self.cn += 1; let k = 1.0 / self.cn.min(8) as f32;
            self.c_delay += k * (delay as f32 - self.c_delay); self.c_height += k * (height - self.c_height);
        } else {
            self.n += 1; let k = 1.0 / self.n.min(8) as f32;
            self.delay += k * (delay as f32 - self.delay); self.height += k * (height - self.height);
        }
    }
}

#[derive(Clone, Debug)]
pub struct DjWatch { pub start: u64, pub y0: f32, pub ys: Vec<f32>, pub aerial_at: Option<u32>, pub x0: f32, pub xs: Vec<f32>, pub side: f32 }

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct ReflectLearn {

    pub kinds: Vec<(i32, u32, u32)>,

    pub early: i32,
}

impl ReflectLearn {
    pub fn record(&mut self, kind: i32, ok: bool) {
        match self.kinds.iter_mut().find(|k| k.0 == kind) {
            Some(e) => { if ok { e.1 += 1 } else { e.2 += 1 } }
            None => self.kinds.push((kind, ok as u32, (!ok) as u32)),
        }
    }

    pub fn chance(&self, kind: i32) -> f32 {
        self.kinds.iter().find(|k| k.0 == kind).map_or(0.7, |k| (k.1 as f32 + 0.7) / (k.1 as f32 + k.2 as f32 + 1.0))
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct HitCalib {

    pub rows: Vec<(String, bool, u32, f32)>,
}
impl HitCalib {

    fn prior(id: K, grounded: bool) -> f32 {
        match (id, grounded) {

            (K::Jab1 | K::Jab12, _) => 0.67,
            (K::Du, _) => 0.9,
            (K::DashAttack, _) => 0.92,
            _ => 1.0,
        }
    }
    pub fn factor(&self, id: K, grounded: bool) -> f32 {
        let name = data::get(id).name;
        self.rows.iter().find(|r| r.0 == name && r.1 == grounded).map_or(Self::prior(id, grounded), |r| r.3)
    }

    pub fn learn(&mut self, id: K, grounded: bool, ratio: f32) -> (u32, f32) {
        let ratio = ratio.clamp(0.35, 1.5);
        let name = data::get(id).name;
        let prior = Self::prior(id, grounded);
        let row = match self.rows.iter_mut().position(|r| r.0 == name && r.1 == grounded) {
            Some(i) => &mut self.rows[i],
            None => { self.rows.push((name.to_string(), grounded, 0, prior)); self.rows.last_mut().unwrap() }
        };
        row.2 += 1;

        let k = 1.0 / (row.2.min(10) as f32 + 1.0);
        row.3 += k * (ratio - row.3);
        (row.2, row.3)
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct LinkLearn {
    pub rows: Vec<(String, String, String, u32, u32)>,
}
impl LinkLearn {
    fn find(&self, opp: &str, prev: K, next: K) -> Option<&(String, String, String, u32, u32)> {
        let (a, b) = (data::get(prev).name, data::get(next).name);
        self.rows.iter().find(|r| r.0 == opp && r.1 == a && r.2 == b)
    }

    pub fn factor(&self, opp: &str, prev: K, next: K) -> f32 {
        match self.find(opp, prev, next) {
            None => 1.0,
            Some(r) => {
                let (tries, hits) = (r.3 as f32, r.4 as f32);
                if r.3 >= 4 && hits < 0.3 * tries { 0.0 } else { ((hits + 1.0) / (tries + 1.0)).clamp(0.25, 1.0) }
            }
        }
    }

    pub fn learn(&mut self, opp: &str, prev: K, next: K, hit: bool) -> (u32, u32) { self.learn_with(opp, prev, next, hit, false) }

    pub fn learn_with(&mut self, opp: &str, prev: K, next: K, hit: bool, fair: bool) -> (u32, u32) {
        let (a, b) = (data::get(prev).name, data::get(next).name);
        let i = match self.rows.iter().position(|r| r.0 == opp && r.1 == a && r.2 == b) {
            Some(i) => i,
            None => { self.rows.push((opp.to_string(), a.to_string(), b.to_string(), 0, 0)); self.rows.len() - 1 }
        };
        let r = &mut self.rows[i];

        if r.3 >= 12 { r.4 = if fair { (r.4 * 11 + if hit { 11 } else { 0 }) / 12 } else { ((r.4 as f32) * 11.0 / 12.0).round() as u32 }; r.3 = 11; }
        r.3 += 1;
        if hit { r.4 += 1; }
        (r.3, r.4)
    }

    pub fn forget(&mut self, opp: &str, prev: K, next: K) {
        let (a, b) = (data::get(prev).name, data::get(next).name);
        self.rows.retain(|r| !(r.0 == opp && r.1 == a && r.2 == b));
    }
    pub fn summary(&self, opp: &str) -> String {
        let v: Vec<String> = self.rows.iter().filter(|r| r.0 == opp).map(|r| format!("{} > {} {}/{}", r.1, r.2, r.4, r.3)).collect();
        if v.is_empty() { "aucun".into() } else { v.join(", ") }
    }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct FootLearn { pub ok: u32, pub miss: u32, pub gap_sum: f32 }
impl FootLearn {

    pub fn dy(&self) -> f32 {
        if self.ok > 0 { (self.gap_sum / self.ok as f32).clamp(-8.0, 8.0) } else { [0.0f32, -3.0, 3.0, -6.0, 6.0][(self.miss % 5) as usize] }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct FootWatch { pub at: u64, pub gap: Option<f32>, pub seen: bool }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NairDemo { pub pct: f32, pub takeoff: i32, pub dash: u32, pub press_air: u32, pub ff: i32, pub touched: bool, pub spiked: bool,

                      #[serde(default)] pub after: String,

                      #[serde(default)] pub dx_press: f32, #[serde(default)] pub dy_press: f32, #[serde(default = "neg1")] pub land_after: i32,

                      #[serde(default)] pub di: u8 }
fn neg1() -> i32 { -1 }
#[derive(Clone, Copy, Debug, Default)]
pub struct DemoWatch { pub hit: u64, pub pct: f32, pub dash: u32, pub takeoff: Option<u64>, pub press: Option<u64>, pub ff: Option<u64>,
                       pub touched: bool, pub pct_nair: f32, pub spike: Option<bool>,

                       pub release: Option<u64>, pub rise: u32, pub rise_from: u64, pub prev_oy: f32,

                       pub after: Option<K>,

                       pub dx_press: f32, pub dy_press: f32, pub hit_at: Option<u64>, pub land_at: Option<u64>,

                       pub di_x0: f32, pub di: u8 }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ComboDemo { pub pct: f32, pub moves: Vec<(String, u32, u32, bool, f32)> }
#[derive(Clone, Debug, Default)]
pub struct ComboRec { pub pct: f32, pub moves: Vec<(K, u32, u32, bool, f32)>, pub last_hit: u64, pub land: Option<u64>, pub prev_ground: bool, pub free: u32,

                       pub acted: bool }

pub fn di_class(dx_away: f32) -> u8 { if dx_away > 1.8 { 3 } else if dx_away < -1.2 { 2 } else { 1 } }

pub fn demo_dx_press_only(demos: &[NairDemo], after: &str, di: u8) -> Option<f32> {
    let same: Vec<NairDemo> = demos.iter().filter(|d| d.di == di && d.touched && d.land_after >= 0).cloned().collect();
    if same.len() < 2 { return None; }
    demo_dx_press(&same, after)
}

pub const FERPS_MAPS: [(i32, &str); 6] = [(0x0, "Battlefield"), (0x15B, "Small Battlefield"), (0x5F, "Smashville"), (0x101, "Town and City"), (0x6B, "Pokémon Stadium 2"), (0x169, "Hollow Bastion")];

pub fn ferps_codes() -> Vec<u32> { let mut v = Vec::new(); for pos in 0..5u32 { for p in [40u32, 60, 80, 100] { v.push(10000 + pos * 1000 + p); } } v }
impl KzBrain {

    pub fn my_pct(&self) -> f32 { self.prev_pct }

    pub fn ferps_get(&self, stage: i32, code: u32, di: u8) -> (u32, u32) {
        self.ferps.iter().find(|e| e.0 == stage && e.1 == code && e.2 == di).map_or((0, 0), |e| (e.3, e.4))
    }
    pub fn ferps_note(&mut self, stage: i32, code: u32, di: u8, ok: bool) {
        match self.ferps.iter_mut().find(|e| e.0 == stage && e.1 == code && e.2 == di) {
            Some(e) => { e.3 += 1; if ok { e.4 += 1; } }
            None => self.ferps.push((stage, code, di, 1, ok as u32)),
        }
    }

    pub fn ferps_full(&self, stage: i32, code: u32) -> bool {
        (1..=4u8).all(|d| self.ferps_get(stage, code, d).0 >= 4) || (1..=4u8).map(|d| self.ferps_get(stage, code, d).0).sum::<u32>() >= 80
    }
    pub fn ferps_map_done(&self, stage: i32) -> bool { ferps_codes().iter().all(|c| self.ferps_full(stage, *c)) }

    pub fn ferps_maps_left(&self) -> Vec<&'static str> { FERPS_MAPS.iter().filter(|m| !self.ferps_map_done(m.0)).map(|m| m.1).collect() }

    pub fn ferps_ok_now(&self) -> bool {
        if crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed) { return true; }
        let p = self.opp_pct_now;
        let b = [40u32, 60, 80, 100].iter().copied().min_by_key(|x| ((*x as f32 - p).abs() * 10.0) as i32).unwrap_or(60);
        let di = if self.di_seen == 3 && self.di_strong { 4 } else { self.di_seen.clamp(1, 3) };
        let (t, h) = (0..5u32).map(|pos| self.ferps_get(self.stage_id, 10000 + pos * 1000 + b, di)).fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));

        !(t >= 20 && (h as f32) < 0.20 * t as f32)
    }
}

impl KzBrain {
    pub fn situ_enter(&mut self, why: &str, frame: u64) {
        let key: String = why.split(|ch| ch == ':' || ch == '(').next().unwrap_or("").trim().chars().take(40).collect();
        if key.is_empty() { return; }
        if key != self.cur_situ || frame > self.cur_situ_at + 90 {
            match self.situ.iter_mut().find(|x| x.0 == key) { Some(x) => x.1 += 1, None => if self.situ.len() < 200 { self.situ.push((key.clone(), 1, 0)); } }
            self.situ_punished = false;
        }
        self.cur_situ = key;
        self.cur_situ_at = frame;
    }
    pub fn situ_tick(&mut self, hit: bool, frame: u64) {

        if hit && !self.was_hit && !self.cur_situ.is_empty() && frame <= self.cur_situ_at + 60 && !self.situ_punished {
            self.situ_punished = true;
            let k = self.cur_situ.clone();
            if let Some(x) = self.situ.iter_mut().find(|x| x.0 == k) { x.2 += 1; }
        }
        self.was_hit = hit;
    }

    pub fn situ_hard(&self, key_part: &str) -> bool {
        self.situ.iter().any(|x| x.0.contains(key_part) && x.1 >= 4 && x.2 * 2 > x.1)
    }

    pub fn situ_report(&mut self) {
        let mut v: Vec<(String, u32, u32)> = self.situ.iter().map(|x| {
            let b = self.situ_base.iter().find(|y| y.0 == x.0).map_or((0, 0), |y| (y.1, y.2));
            (x.0.clone(), x.1.saturating_sub(b.0), x.2.saturating_sub(b.1))
        }).filter(|x| x.1 >= 2 && x.2 > 0).collect();
        v.sort_by(|a, b| (b.2 as f32 / b.1 as f32).partial_cmp(&(a.2 as f32 / a.1 as f32)).unwrap_or(std::cmp::Ordering::Equal).then(b.2.cmp(&a.2)));
        if !v.is_empty() {
            let top: Vec<String> = v.iter().take(4).map(|x| format!("« {} » puni {}/{}", x.0, x.2, x.1)).collect();
            crate::log!("[kazuyabot] SITUATIONS OÙ IL A DU MAL (cette partie) : {} -> à la prochaine, il y teste d'autres options", top.join(" | "));
        }
        let hard: Vec<String> = self.situ.iter().filter(|x| x.1 >= 4 && x.2 * 2 > x.1).map(|x| format!("{} ({}/{})", x.0, x.2, x.1)).collect();
        if !hard.is_empty() { crate::log!("[kazuyabot]     situations difficiles (toutes parties) : {}", hard.join(", ")); }
        for x in self.situ.iter_mut() { if x.1 > 40 { x.2 = (x.2 as f32 * 40.0 / x.1 as f32).round() as u32; x.1 = 40; } }
        self.situ_base = self.situ.clone();
        self.sits.report();
    }
}
impl KzBrain {

    pub fn opp_cant_tech(&self) -> bool { false }
}

pub const REC_METHODS: [&str; 5] = ["rebord bas (double saut tard)", "double saut tout de suite", "up B au plus bas", "up B en angle large", "up B vertical"];
pub fn rec_bins(out: f32, y: f32) -> (u8, i8) { ((out / 20.0).round().clamp(0.0, 8.0) as u8, (y / 20.0).round().clamp(-4.0, 3.0) as i8) }
impl KzBrain {
    pub fn rec_note(&mut self, out: f32, y: f32, m: u8, ok: bool) {
        let (bo, by) = rec_bins(out, y);
        match self.rec_table.iter_mut().find(|r| r.0 == bo && r.1 == by && r.2 == m) {
            Some(r) => { r.3 += 1; if ok { r.4 += 1; } }
            None => self.rec_table.push((bo, by, m, 1, ok as u32)),
        }
    }
    pub fn rec_good_bad(&self, out: f32, y: f32) -> (Vec<u8>, Vec<u8>) { rec_good_bad(&self.rec_table, out, y) }
}

pub fn rec_good_bad(table: &[(u8, i8, u8, u32, u32)], out: f32, y: f32) -> (Vec<u8>, Vec<u8>) {
    {
        let (bo, by) = rec_bins(out, y);
        let rows = table.iter().filter(|r| r.0 == bo && r.1 == by);
        let good = rows.clone().filter(|r| r.3 >= 2 && r.4 * 10 >= r.3 * 6).map(|r| r.2).collect();
        let bad = rows.filter(|r| r.3 >= 2 && r.4 == 0).map(|r| r.2).collect();
        (good, bad)
    }
}
impl KzBrain {

    pub fn rec_max_report(&self) -> String {
        (0..REC_METHODS.len() as u8).map(|m| {
            let mx = self.rec_table.iter().filter(|r| r.2 == m && r.4 > 0).map(|r| r.0 as u32 * 20).max();
            format!("{} : {}", REC_METHODS[m as usize], mx.map_or("pas encore".into(), |d| format!("jusqu'à {} du bord", d)))
        }).collect::<Vec<_>>().join(" | ")
    }
}

pub static FERPS_J_SHIFT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
pub const FERPS_SHIFTS: [i32; 4] = [0, 1, -1, 2];
impl KzBrain {
    pub fn ferps_shift_for(&self, stage: i32, lab: bool) -> i32 {
        let get = |sh: i32| self.ferps_shift.iter().find(|r| r.0 == stage && r.1 == sh).map_or((0, 0), |r| (r.2, r.3));
        if lab { if let Some(sh) = FERPS_SHIFTS.iter().copied().find(|sh| get(*sh).0 < 3) { return sh; } }
        FERPS_SHIFTS.iter().copied().filter(|sh| get(*sh).0 >= 2)
            .max_by(|a, b| { let (ta, ha) = get(*a); let (tb, hb) = get(*b);
                ((ha as f32 + 0.5) / (ta as f32 + 1.0)).partial_cmp(&((hb as f32 + 0.5) / (tb as f32 + 1.0))).unwrap_or(std::cmp::Ordering::Equal) })
            .unwrap_or(0)
    }
    pub fn ferps_shift_note(&mut self, stage: i32, sh: i32, ok: bool) {
        match self.ferps_shift.iter_mut().find(|r| r.0 == stage && r.1 == sh) {
            Some(r) => { r.2 += 1; if ok { r.3 += 1; } }
            None => self.ferps_shift.push((stage, sh, 1, ok as u32)),
        }
    }
    pub fn ferps_shift_table(&self, stage: i32) -> String {
        FERPS_SHIFTS.iter().map(|sh| { let r = self.ferps_shift.iter().find(|r| r.0 == stage && r.1 == *sh).map_or((0, 0), |r| (r.2, r.3)); format!("{:+} f : {}/{}", sh, r.1, r.0) }).collect::<Vec<_>>().join(", ")
    }
}
pub fn di_name(d: u8) -> &'static str { match d { 1 => "aucune", 2 => "in", 3 => "out", 4 => "out forte", _ => "?" } }

pub fn demo_dx_press_di(demos: &[NairDemo], after: &str, di: u8) -> Option<f32> {
    let same: Vec<NairDemo> = demos.iter().filter(|d| d.di == di && d.touched && d.land_after >= 0).cloned().collect();
    if same.len() >= 2 { if let Some(x) = demo_dx_press(&same, after) { return Some(x); } }
    demo_dx_press(demos, after)
}

pub fn demo_dy_press(demos: &[NairDemo], after: &str) -> Option<f32> {
    let v: Vec<&NairDemo> = demos.iter().filter(|d| d.touched && d.spiked && d.land_after >= 0 && nair_cat(&d.after) == nair_cat(after)).collect();
    let v: Vec<&NairDemo> = if v.len() >= 2 { v } else { demos.iter().filter(|d| d.touched && d.spiked && d.land_after >= 0).collect() };
    if v.len() < 2 { return None; }
    let mut x: Vec<f32> = v.iter().rev().take(10).map(|d| d.dy_press).collect();
    x.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(x[x.len() / 2])
}
pub fn demo_dx_press(demos: &[NairDemo], after: &str) -> Option<f32> {
    let same: Vec<&NairDemo> = demos.iter().filter(|d| d.touched && d.land_after >= 0 && nair_cat(&d.after) == nair_cat(after)).collect();
    let v: Vec<&NairDemo> = if same.len() >= 2 { same } else { demos.iter().filter(|d| d.touched && d.land_after >= 0).collect() };
    if v.len() < 2 { return None; }
    let mut x: Vec<f32> = v.iter().rev().take(10).map(|d| d.dx_press).collect();
    x.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(x[x.len() / 2])
}

pub static SHIELD_HIT_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn demo_sane(d: &NairDemo) -> bool { d.press_air <= 30 && d.takeoff <= 45 && d.takeoff >= -10 }
pub fn demo_template(demos: &[NairDemo]) -> Option<(i32, u32, u32)> { demo_template_ff(demos).map(|(a, b, c, _)| (a, b, c)) }

pub fn demo_template_ff(demos: &[NairDemo]) -> Option<(i32, u32, u32, i32)> { demo_template_in(demos, None) }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AimRow { pub opp: String, pub cat: u8, pub di: u8, pub off: u8, pub t: u32, pub h: u32,

                    #[serde(default)] pub locked: bool }
pub const AIM_OFFS: [f32; 5] = [6.0, 8.0, 10.0, 12.0, 14.0];
pub fn cat_name(c: u8) -> &'static str { match c { 1 => "après down throw", 2 => "2e nair", _ => "1er nair" } }
impl KzBrain {
    fn aim_get(&self, cat: u8, di: u8, off: u8) -> (u32, u32) {
        self.aim.iter().find(|r| r.opp == self.opp_name && r.cat == cat && r.di == di && r.off == off).map_or((0, 0), |r| (r.t, r.h))
    }

    pub fn aim_pick(&self, cat: u8, di: u8, start: u8, lab: bool, tick: u64) -> Option<u8> {
        let order: Vec<u8> = { let mut o: Vec<u8> = (0..AIM_OFFS.len() as u8).collect(); o.sort_by_key(|i| (*i as i32 - start as i32).abs()); o };

        if let Some(r) = self.aim.iter().find(|r| r.opp == self.opp_name && r.cat == cat && r.di == di && r.locked) { return Some(r.off); }
        let rate = |i: u8| { let (t, h) = self.aim_get(cat, di, i); (h as f32 + 0.5) / (t as f32 + 1.0) };
        let best = order.iter().copied().filter(|i| { let (t, h) = self.aim_get(cat, di, *i); t >= 3 && h > 0 })
            .max_by(|a, b| rate(*a).partial_cmp(&rate(*b)).unwrap_or(std::cmp::Ordering::Equal));
        if !lab { return best; }
        if let Some(i) = order.iter().copied().find(|i| self.aim_get(cat, di, *i).0 < 2) { return Some(i); }

        if tick % 12 == 0 { let mut v = order.clone(); v.sort_by(|a, b| rate(*b).partial_cmp(&rate(*a)).unwrap_or(std::cmp::Ordering::Equal)); return Some(v[(tick as usize / 4) % 2 + 1]); }
        best.or(Some(start))
    }
    pub fn aim_note(&mut self, cat: u8, di: u8, off: u8, ok: bool) {
        let opp = self.opp_name.clone();
        let i = match self.aim.iter().position(|r| r.opp == opp && r.cat == cat && r.di == di && r.off == off) {
            Some(i) => i, None => { self.aim.push(AimRow { opp, cat, di, off, t: 0, h: 0, locked: false }); self.aim.len() - 1 }
        };
        let r = &mut self.aim[i];
        if r.t >= 20 { r.h = ((r.h as f32) * 19.0 / 20.0).round() as u32; r.t = 19; }
        r.t += 1; if ok { r.h += 1; }
        let (t, h, was) = (r.t, r.h, r.locked);

        if !was && t >= 4 && h * 4 >= t * 3 {
            for o in self.aim.iter_mut().filter(|o| o.opp == self.opp_name && o.cat == cat && o.di == di) { o.locked = false; }
            self.aim[i].locked = true;
            crate::log!("[kazuyabot] nair ({}, DI {}) : distance {:.0} TROUVÉE ({}/{}) -> jouée en MACRO, en match comme au labo", cat_name(cat), di_name(di), AIM_OFFS[off as usize], h, t);
        } else if was && t >= 8 && h * 4 < t * 3 {
            self.aim[i].locked = false;
            crate::log!("[kazuyabot] nair ({}, DI {}) : distance {:.0} retombée sous 3 sur 4 ({}/{}) -> plus en macro, il recherche (le but : true à chaque fois)", cat_name(cat), di_name(di), AIM_OFFS[off as usize], h, t);
        }
    }
    pub fn aim_table(&self, cat: u8, di: u8) -> String {
        let v: Vec<String> = (0..AIM_OFFS.len() as u8).filter_map(|i| { let (t, h) = self.aim_get(cat, di, i);
            let lk = self.aim.iter().any(|r| r.opp == self.opp_name && r.cat == cat && r.di == di && r.off == i && r.locked);
            (t > 0).then(|| format!("{:.0} : {}/{}{}", AIM_OFFS[i as usize], h, t, if lk { " MACRO" } else { "" })) }).collect();
        if v.is_empty() { "rien".into() } else { v.join(", ") }
    }
}

pub const EWGF_PRIOR: [(u32, u32); 3] = [(175, 105), (364, 266), (297, 208)];
pub const FIN_PRIOR: [(u32, u32); 6] = [(201, 119), (127, 60), (141, 72), (159, 84), (158, 85), (98, 36)];
pub static SAVE_DUE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static LAST_SAVE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub fn nair_cat(after: &str) -> u8 { match after { "nair" | "EWGF" => 2, "grab" | "dthrow" | "lancer" => 1, _ => 0 } }
pub fn demo_template_at(demos: &[NairDemo], after: Option<&str>, pct: f32) -> Option<(i32, u32, u32, i32)> {
    if demos.iter().any(|d| !demo_sane(d)) {
        let ok: Vec<NairDemo> = demos.iter().filter(|d| demo_sane(d)).cloned().collect();
        return demo_template_at(&ok, after, pct);
    }

    if let Some(a) = after {
        let cat = nair_cat(a);
        let same: Vec<NairDemo> = demos.iter().filter(|d| nair_cat(&d.after) == cat && d.touched).cloned().collect();
        if same.len() >= 2 {
            let near: Vec<NairDemo> = same.iter().filter(|d| (d.pct - pct).abs() <= 15.0).cloned().collect();
            if near.iter().filter(|d| d.spiked).count() >= 2 { if let Some(t) = demo_template_in(&near, None) { return Some(t); } }
            return demo_template_in(&same, None);
        }
    }
    let near: Vec<NairDemo> = demos.iter().filter(|d| (d.pct - pct).abs() <= 15.0).cloned().collect();

    if near.iter().filter(|d| d.spiked).count() >= 2 { if let Some(t) = demo_template_in(&near, after) { return Some(t); } }
    demo_template_in(demos, after)
}

pub fn demo_template_in(demos: &[NairDemo], after: Option<&str>) -> Option<(i32, u32, u32, i32)> {

    if demos.iter().any(|d| !demo_sane(d)) {
        let ok: Vec<NairDemo> = demos.iter().filter(|d| demo_sane(d)).cloned().collect();
        return demo_template_in(&ok, after);
    }
    if let Some(a) = after {
        let same: Vec<NairDemo> = demos.iter().filter(|d| d.after == a && d.touched).cloned().collect();
        if same.len() >= 2 { return demo_template_in(&same, None); }
    }

    let all_sp: Vec<&NairDemo> = demos.iter().filter(|d| d.spiked).collect();
    let recent = &demos[demos.len().saturating_sub(10)..];
    let v: Vec<&NairDemo> = if all_sp.len() >= 2 { all_sp[all_sp.len().saturating_sub(10)..].to_vec() } else { recent.iter().filter(|d| d.touched).collect() };
    if v.len() < 2 { return None; }
    let med = |mut x: Vec<i32>| { x.sort(); x[x.len() / 2] };
    Some((med(v.iter().map(|d| d.takeoff).collect()), med(v.iter().map(|d| d.press_air as i32).collect()) as u32, med(v.iter().map(|d| d.dash as i32).collect()) as u32,
          med(v.iter().map(|d| d.ff).collect())))
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct NairArms { pub rows: Vec<(String, u32, u8, u32, u32)> }

pub const NAIR_ARMS: u8 = 15;

const ARM_ORDER: [u8; 15] = [2, 1, 3, 7, 12, 6, 8, 11, 13, 0, 4, 5, 9, 10, 14];
impl NairArms {

    pub fn parts(a: u8) -> (usize, i32) { ((a / 5) as usize, (a % 5) as i32 - 2) }
    pub fn name(a: u8) -> String { let (g, s) = Self::parts(a); format!("distance {}, décalage {:+}", [8, 6, 10][g.min(2)], s) }
    fn get(&self, opp: &str, b: u32, a: u8) -> (u32, u32) {
        self.rows.iter().find(|r| r.0 == opp && r.1 == b && r.2 == a).map_or((0, 0), |r| (r.3, r.4))
    }
    pub fn note(&mut self, opp: &str, pct: f32, a: u8, ok: bool) {
        let b = ComboBook::bucket(pct);
        let i = match self.rows.iter().position(|r| r.0 == opp && r.1 == b && r.2 == a) {
            Some(i) => i,
            None => { self.rows.push((opp.to_string(), b, a, 0, 0)); self.rows.len() - 1 }
        };
        let r = &mut self.rows[i];
        if r.3 >= 20 { r.4 = ((r.4 as f32) * 19.0 / 20.0).round() as u32; r.3 = 19; }
        r.3 += 1;
        if ok { r.4 += 1; }
    }

    pub fn explore(&self, opp: &str, pct: f32, tick: u64) -> u8 {
        let b = ComboBook::bucket(pct);
        if let Some(a) = ARM_ORDER.iter().copied().find(|a| self.get(opp, b, *a).0 < 2) { return a; }
        let n: u32 = (0..NAIR_ARMS).map(|a| self.get(opp, b, a).0).sum();

        let mut v: Vec<(u8, f32)> = (0..NAIR_ARMS).map(|a| {
            let (t, h) = self.get(opp, b, a);
            (a, (h as f32 + 0.5) / (t as f32 + 1.0) + (2.0 * (n.max(1) as f32).ln() / t.max(1) as f32).sqrt() * 0.3)
        }).collect();
        v.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap_or(std::cmp::Ordering::Equal));
        if tick % 5 == 0 { v[(tick as usize / 5) % 3].0 } else { v[0].0 }
    }

    pub fn best(&self, opp: &str, pct: f32) -> Option<u8> {
        let b = ComboBook::bucket(pct);
        (0..NAIR_ARMS).filter(|a| self.get(opp, b, *a).0 >= 2)
            .max_by(|x, y| {
                let r = |a: u8| { let (t, h) = self.get(opp, b, a); (h as f32 + 0.5) / (t as f32 + 1.0) };
                r(*x).partial_cmp(&r(*y)).unwrap_or(std::cmp::Ordering::Equal)
            })
            .filter(|a| self.get(opp, b, *a).1 > 0)
    }

    pub fn best_robust(&self, opp: &str, pct: f32) -> Option<u8> {
        let b = ComboBook::bucket(pct);
        let keys: Vec<String> = [1u8, 2, 3].iter().map(|d| format!("{}#DI {}", opp, di_name(*d))).collect();
        let mut best: Option<(u8, f32)> = None;
        for a in 0..NAIR_ARMS {
            let per: Vec<(u32, u32)> = keys.iter().map(|k| self.get(k, b, a)).collect();
            if per.iter().map(|p| p.0).sum::<u32>() < 3 { continue; }
            let worst = per.iter().map(|(t, h)| (*h as f32 + 0.5) / (*t as f32 + 1.0)).fold(f32::MAX, f32::min);
            if best.map_or(true, |(_, w)| worst > w) { best = Some((a, worst)); }
        }
        best.map(|(a, _)| a)
    }

    pub fn best_dist_di(&self, opp: &str, pct: f32, di: u8) -> Option<usize> {
        let b = ComboBook::bucket(pct);
        let k = format!("{}#DI {}", opp, di_name(di));
        (0..3usize).map(|g| {
            let (t, h) = (0..5u8).map(|s| self.get(&k, b, g as u8 * 5 + s)).fold((0, 0), |x, y| (x.0 + y.0, x.1 + y.1));
            (g, t, h)
        }).filter(|(_, t, h)| *t >= 3 && *h > 0)
          .max_by(|x, y| ((x.2 as f32 + 0.5) / (x.1 as f32 + 1.0)).partial_cmp(&((y.2 as f32 + 0.5) / (y.1 as f32 + 1.0))).unwrap_or(std::cmp::Ordering::Equal))
          .map(|(g, _, _)| g)
    }
    pub fn table(&self, opp: &str, pct: f32) -> String {
        let b = ComboBook::bucket(pct);
        let v: Vec<String> = (0..NAIR_ARMS).filter_map(|a| { let (t, h) = self.get(opp, b, a); (t > 0).then(|| format!("{} {}/{}", Self::name(a), h, t)) }).collect();
        if v.is_empty() { "rien".into() } else { v.join(" ; ") }
    }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct SpikeLearn { pub bins: [[u32; 2]; 6] }
impl SpikeLearn {
    fn bin(d: f32) -> usize { (d.max(0.0) as usize).min(5) }
    pub fn note(&mut self, d: f32, spiked: bool) {
        let b = &mut self.bins[Self::bin(d)];

        if b[1] >= 30 { b[0] = ((b[0] as f32) * 29.0 / 30.0).round() as u32; b[1] = 29; }
        b[1] += 1;
        if spiked { b[0] += 1; }
    }
    fn rate(&self, i: usize) -> Option<f32> { let b = self.bins[i]; (b[1] >= 3).then(|| b[0] as f32 / b[1] as f32) }

    pub fn margin(&self) -> f32 {
        if (0..6).all(|i| self.rate(i).is_none()) { return plan::SWEET_MARGIN; }
        for i in 0..6 {
            let Some(r) = self.rate(i) else { continue };
            if r >= 0.75 && (i + 1..6).all(|j| self.rate(j).map_or(true, |rj| rj >= 0.5)) {

                let below_failed = (0..i).any(|j| self.rate(j).map_or(false, |rj| rj < 0.75));
                let m = if below_failed { i as f32 } else { (i as f32).min(plan::SWEET_MARGIN) };
                return m.max(0.5).min(3.0);
            }
        }

        (plan::SWEET_MARGIN + 1.0).min(3.0)
    }
    pub fn summary(&self) -> String {
        let cells: Vec<String> = (0..6).filter(|i| self.bins[*i][1] > 0)
            .map(|i| format!("{}{} : {}/{}", i, if i == 5 { "+" } else { "" }, self.bins[i][0], self.bins[i][1])).collect();
        if cells.is_empty() { "rien de mesuré".into() } else { cells.join(", ") }
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct ComboBook {
    pub rows: Vec<(String, String, String, u32, u32, u32)>,

    #[serde(default)]
    pub mastered: Vec<(String, String)>,

    #[serde(default)]
    pub bodies: Vec<(String, f32, f32, f32)>,

    #[serde(default)]
    pub failed: Vec<(String, String, u32, u32)>,
}
impl ComboBook {
    pub fn note_fail(&mut self, opp: &str, name: &str, ok: u32) {
        if opp.is_empty() { return; }
        match self.failed.iter_mut().find(|f| f.0 == opp && f.1 == name) {
            Some(f) => { f.2 += 1; f.3 += ok; }
            None => self.failed.push((opp.to_string(), name.to_string(), 1, ok)),
        }
    }

    pub fn is_done(&self, opp: &str, name: &str) -> bool {
        self.is_mastered(opp, name) || self.failed.iter().any(|f| f.0 == opp && f.1 == name && (f.2 >= 5 || (f.2 >= 3 && f.3 == 0)))
    }

    pub fn progress(&self) -> Vec<(String, usize, usize)> {
        let mut v: Vec<(String, usize, usize)> = Vec::new();
        for b in &self.bodies {
            let m = self.mastered.iter().filter(|x| x.0 == b.0).count();
            let f = self.failed.iter().filter(|x| x.0 == b.0 && !self.is_mastered(&b.0, &x.1) && self.is_done(&b.0, &x.1)).count();
            v.push((b.0.clone(), m, f));
        }
        v
    }
    pub fn note_body(&mut self, opp: &str, w: f32, g: f32, fs: f32) {
        if opp.is_empty() { return; }
        match self.bodies.iter_mut().find(|b| b.0 == opp) { Some(b) => { b.1 = w; b.2 = g; b.3 = fs; } None => self.bodies.push((opp.to_string(), w, g, fs)) }
    }

    pub fn sim(&self, a: &str, b: &str) -> f32 {
        if a == b { return 1.0; }
        let (Some(x), Some(y)) = (self.bodies.iter().find(|r| r.0 == a), self.bodies.iter().find(|r| r.0 == b)) else { return 0.3 };
        let (dw, dg, df) = ((x.1 - y.1) / 20.0, (x.2 - y.2) / 0.03, (x.3 - y.3) / 0.4);
        (-(dw * dw + dg * dg + df * df) / 2.0).exp()
    }
    pub fn is_mastered(&self, opp: &str, name: &str) -> bool { self.mastered.iter().any(|m| m.0 == opp && m.1 == name) }
    pub fn set_mastered(&mut self, opp: &str, name: &str) { if !opp.is_empty() && !self.is_mastered(opp, name) { self.mastered.push((opp.to_string(), name.to_string())); } }

    pub fn mastered_by_similar(&self, opp: &str, name: &str) -> f32 {
        self.mastered.iter().filter(|m| m.0 != opp && m.1 == name).map(|m| self.sim(opp, &m.0)).fold(0.0, f32::max)
    }
    pub fn bucket(pct: f32) -> u32 { ((pct.max(0.0) / 20.0) as u32).min(9) }

    pub fn learn(&mut self, opp: &str, prev: K, next: K, pct: f32, ok: bool) -> (u32, u32) {
        let (a, b, t) = (data::get(prev).name, data::get(next).name, Self::bucket(pct));
        let i = match self.rows.iter().position(|r| r.0 == opp && r.1 == a && r.2 == b && r.3 == t) {
            Some(i) => i,
            None => { self.rows.push((opp.to_string(), a.to_string(), b.to_string(), t, 0, 0)); self.rows.len() - 1 }
        };
        let r = &mut self.rows[i];

        if r.4 >= 12 { r.5 = ((r.5 as f32) * 11.0 / 12.0).round() as u32; r.4 = 11; }
        r.4 += 1;
        if ok { r.5 += 1; }
        (r.4, r.5)
    }

    pub fn factor(&self, opp: &str, prev: K, next: K, pct: f32) -> f32 {
        let (a, b, t) = (data::get(prev).name, data::get(next).name, Self::bucket(pct));
        let (tries, hits, need) = match self.rows.iter().find(|r| r.0 == opp && r.1 == a && r.2 == b && r.3 == t) {
            Some(r) => (r.4 as f32, r.5 as f32, 3.0),
            None => {

                let (mut tt, mut hh) = (0.0f32, 0.0f32);
                for r in self.rows.iter().filter(|r| r.1 == a && r.2 == b && r.3 == t) { let s = self.sim(opp, &r.0); tt += s * r.4 as f32; hh += s * r.5 as f32; }
                (tt, hh, 4.0)
            }
        };
        if tries < 0.5 { return 1.0; }
        if tries >= need && hits < 0.05 { return 0.0; }
        ((hits + 1.0) / (tries + 1.0) * 1.2).clamp(0.25, 1.2)
    }

    pub fn table(&self, opp: &str) -> String {
        let mut keys: Vec<(String, String)> = Vec::new();
        for r in self.rows.iter().filter(|r| r.0 == opp) { let k = (r.1.clone(), r.2.clone()); if !keys.contains(&k) { keys.push(k); } }
        if keys.is_empty() { return "rien de mesuré".into(); }
        keys.iter().map(|(a, b)| {
            let mut cells: Vec<&(String, String, String, u32, u32, u32)> = self.rows.iter().filter(|r| r.0 == opp && &r.1 == a && &r.2 == b).collect();
            cells.sort_by_key(|r| r.3);
            format!("{} > {} : {}", a, b, cells.iter().map(|r| format!("{}-{} % {}/{}", r.3 * 20, r.3 * 20 + 19, r.5, r.4)).collect::<Vec<_>>().join(", "))
        }).collect::<Vec<_>>().join(" | ")
    }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug, PartialEq)]
pub struct WaveLearn { pub ok: [u32; 2], pub fail: [u32; 2] }
impl WaveLearn {
    pub const NAMES: [&'static str; 2] = ["bas puis bas-avant", "ta façon : C-stick bas puis avant"];

    pub fn mean(&self, m: usize) -> f32 {
        let prior = [0.6f32, 0.8][m.min(1)];
        (self.ok[m.min(1)] as f32 + prior) / ((self.ok[m.min(1)] + self.fail[m.min(1)]) as f32 + 1.0)
    }
    pub fn best(&self) -> usize { if self.mean(1) >= self.mean(0) { 1 } else { 0 } }

    pub fn usable(&self) -> bool { self.mean(self.best()) >= 0.35 }
    pub fn record(&mut self, m: usize, ok: bool) { if ok { self.ok[m.min(1)] += 1; } else { self.fail[m.min(1)] += 1; } }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct LearnFile {

    #[serde(default)]
    pub foot: Option<FootLearn>,

    #[serde(default, rename = "spike2")]
    pub spike: Option<SpikeLearn>,

    #[serde(default)]
    pub spike_di: Option<[SpikeLearn; 3]>,

    #[serde(default, rename = "nair_arms2")]
    pub nair_arms: Option<NairArms>,

    #[serde(default)]
    pub demos: Option<Vec<NairDemo>>,

    #[serde(default)]
    pub combo_demos: Option<Vec<ComboDemo>>,

    #[serde(default)]
    pub demo_bad: Option<Vec<String>>,

    #[serde(default)]
    pub air_gap: Option<f32>,

    #[serde(default)]
    pub ewgf_land: Option<(i32, bool)>,

    #[serde(default)]
    pub ewgf_stats: Option<Vec<(u32, u32)>>,
    #[serde(default)]
    pub fin_stats: Option<Vec<(u32, u32)>>,

    #[serde(default)]
    pub fin_margin: Option<Vec<(u32, u32)>>,

    #[serde(default)]
    pub wgs_stats: Option<Vec<(u32, u32)>>,

    #[serde(default)]
    pub fin_land: Option<(i32, bool)>,

    #[serde(default)]
    pub ff_adv: Option<i32>,

    #[serde(default)]
    pub para_pct: Option<Vec<(f32, u32, u32)>>,

    #[serde(default, rename = "aim_spike")]
    pub aim: Option<Vec<AimRow>>,

    #[serde(default)]
    pub ferps: Option<Vec<(i32, u32, u8, u32, u32)>>,

    #[serde(default)]
    pub def_stats: Option<Vec<(u32, u32)>>,

    #[serde(default)]
    pub aim_fix275: Option<bool>,
    #[serde(default)]
    pub nair_ab: Option<Vec<(u32, u32)>>,

    pub chains: Option<Vec<(String, u64, u32, u32)>>,

    #[serde(default)]
    pub sits_fix345: Option<bool>,

    #[serde(default)]
    pub def_fix414: Option<bool>,

    #[serde(default)]
    pub rew: Option<Vec<(String, u8, f32, u32)>>,

    #[serde(default)]
    pub situ: Option<Vec<(String, u32, u32)>>,

    #[serde(default)]
    pub sits: Option<sits::SitLearn>,

    #[serde(default)]
    pub rec_table: Option<Vec<(u8, i8, u8, u32, u32)>>,

    #[serde(default)]
    pub ferps_shift: Option<Vec<(i32, i32, u32, u32)>>,

    #[serde(default)]
    pub cover: Option<Vec<(u8, u8, u8, u32, u32)>>,

    #[serde(default)]
    pub dash_ewgf: Option<(u32, u32)>,

    #[serde(default)]
    pub ferps_xerr: Option<Vec<(i32, f32, u32)>>,
    #[serde(default)]
    pub def_hist: Option<Vec<u8>>,
    #[serde(default)]
    pub rec_count: Option<u32>,
    #[serde(default)]
    pub invuln_end: Option<Vec<(u64, f32)>>,

    #[serde(default)]
    pub lat_prior: Option<u32>,

    #[serde(default)]
    pub book: Option<ComboBook>,
    #[serde(default)]
    pub wave: Option<WaveLearn>,

    #[serde(default)]
    pub cd_loop: Option<cdloop::Stats>,
    pub dx: Vec<(String, f32, u32)>,
    pub wings_rise: f32,
    pub wings_samples: u32,
    #[serde(default)]
    pub cd: Option<CdLearn>,
    #[serde(default)]
    pub reflect: Option<ReflectLearn>,

    #[serde(default, rename = "cdc38")]
    pub cdc: Option<CdcLearn>,
    #[serde(default)]
    pub landing: Option<(u32, u32)>,

    #[serde(default)]
    pub early4: Option<EarlyLearn>,

    #[serde(default, rename = "calib48")]
    pub calib: Option<HitCalib>,
    #[serde(default)]
    pub loops: Option<LoopLearn>,

    #[serde(default)]
    pub para2: Option<ParaLearn>,

    #[serde(default)]
    pub dj2: Option<DjLearn>,

    #[serde(default)]
    pub jump: Option<JumpLearn>,

    #[serde(default, rename = "links51")]
    pub links: Option<LinkLearn>,

    #[serde(default)]
    pub throws: Option<Vec<(String, u32)>>,

    #[serde(default)]
    pub reach: Option<Vec<(String, String, f32, f32)>>,

    #[serde(default)]
    pub low: Option<Vec<(String, i32, f32)>>,

    #[serde(default, rename = "para_shift48")]
    pub para_shift: Option<i32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Watch {
    pub mv: K,

    pub press_at: u64,
    pub hit_at: u64,
    pub facing: f32,
    pub opp_pct: f32,
    pub press_x: Option<f32>,
    pub measured: bool,

    pub prev: Option<K>,
    pub came_out: bool,

    pub pred: Option<[f32; 4]>,
    pub real: Option<[f32; 4]>,

    pub sweet_d: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Commit {
    pub mv: K,
    pub ap: plan::Ap,

    pub inputs_at: u64,
    pub press_at: u64,
    pub value: f32,

    pub read: bool,

    pub stuck: u32,

    pub started: u64,

    pub hit_at: u64,

    pub ctx: cmd::Ctx,

    pub air: bool,

    pub want: Want,
    pub facing: f32,

    pub dir: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {

    Stand,

    Walk,
    Crouch,

    Step,

    Dash,

    Ground,

    Special,
    Air,

    Any,
}
impl Want {
    pub fn name(self) -> &'static str {
        match self { Want::Stand => "debout", Want::Walk => "en marche", Want::Crouch => "accroupi", Want::Step => "en crouch dash",
                     Want::Dash => "en dash", Want::Ground => "au sol", Want::Special => "au sol hors crouch dash et bouclier", Want::Air => "en l'air", Want::Any => "?" }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ReaderGate { pub started: u64, pub at: u64, pub until: u64, pub press: BotInput }

#[derive(Clone, Copy, Debug)]
pub struct Gate623 {

    pub started: u64,

    pub first: u64,

    pub press_at: u64,

    pub facing: f32,

    pub pressed: Option<u64>,

    pub press: BotInput,
}

#[derive(Clone, Copy, Debug)]
pub struct CdWatch { pub at_frame: u32, pub deadline: u64 }

#[derive(Clone, Copy, Debug)]
pub struct RefWatch { pub id: u32, pub kind: i32, pub start: u64, pub my_pct: f32, pub side: f32 }

pub struct KzBrain {
    pub cmd: cmd::CmdCheck,
    pub stale: Stale,
    learned_dx: Vec<(K, f32, u32)>,
    pub wings_rise: f32,
    wings_samples: u32,
    wings_start: Option<f32>,
    wings_measured: bool,
    pub watch: Option<Watch>,

    pub crouch_frames: u32,

    pub rage_spent: bool,
    pub rage: bool,
    pub wings_ok: bool,
    pub fist_ok: bool,
    prev_status: i32,
    prev_pct: f32,
    prev_opp_pct: f32,
    pub stats: KStats,

    pub last_engage: u64,
    pub next_gap: u64,
    pub last_blaster: u64,
    pub dance_dir: f32,
    pub dance_start: u64,
    pub dance_until: u64,
    pub opp_shield_frames: u32,

    pub opp_plat_frames: u32,
    pub last_reason: Option<&'static str>,

    pub shield_hold: u64,

    pub two_frame_at: u64,

    pub air_drift: f32, pub air_drift_at: u64,

    pub approach_mode: u8, pub approach_until: u64,

    pub macro_pending: Option<(crate::brain::kz::plan::KCand, u64)>,

    pub motion_lock: u64,

    pub read_cooldown: u64,

    pub combo_miss: u32,
    pub combo_retimes: u32,

    pub read_retimes: u32,

    pub state_cancels: u32,

    pub settle_until: u64,

    pub idle_frames: u32,
    pub gap_block: u64,
    pub tether_dodge_at: u64,

    pub dash_nair: bool,

    pub para_dash: Option<f32>,

    pub nair_arms: NairArms,
    pub arm_override: Option<u8>,
    pub arm_lock: bool,

    pub demos: Vec<NairDemo>,
    pub demo_watch: Option<DemoWatch>,
    pub last_release: Option<u64>,
    pub demo_prev_pct: f32,

    pub combo_demos: Vec<ComboDemo>,
    pub combo_rec: Option<ComboRec>,

    pub ferps_rec: Option<(u64, Vec<String>, u64)>,
    pub demo_prev_hs: bool,
    pub demo_last_hit: Option<(K, u64)>,

    pub opp_pct_now: f32,

    pub opp_pct_eff: f32,

    pub ferps: Vec<(i32, u32, u8, u32, u32)>, pub stage_id: i32,
    pub last_hit_at: u64,
    pub last_hit_mv: Option<K>,

    pub di_seen: u8, pub di_x0: f32,

    pub nair_hit_at: u64,

    pub in_bench: bool,

    pub ff_tap: u64,

    pub plat_prev_y: i8,

    pub state_streak: (u64, u32),

    pub traj: Option<TrajWatch>,
    pub traj_logged: u32,

    pub opp_prev: Option<(f32, f32, f32, f32)>,

    pub opp_ay: f32,

    pub cj_high_at: u64,

    pub last_hit_oy: f32,
    pub opp_disp: (f32, f32),
    pub opp_ratio: f32,
    pub opp_ratio_prev: f32,
    pub last_recovery: Option<&'static str>,
    pub ledge_since: Option<u64>,

    pub throw_done: bool,

    pub hs_start: u64,
    prev_hs: f32,

    pub ctx: Option<cmd::Ctx>,

    pub step_frame: u32,
    prev_motion: f32,
    prev_x: f32,
    pub cd: CdLearn,
    pub cd_watch: Option<CdWatch>,
    pub reflect: ReflectLearn,
    pub ref_watch: Option<RefWatch>,
    pub commit: Option<Commit>,
    pub last_practice: u64,

    pub opp_object: u32,

    pub lab_reset: Option<(f32, f32, u8)>,

    pub lab_dir: f32,

    pub lab_pct: f32,
    pub lab_self_pct: f32,
    pub lab_gap: f32,

    pub lab_bounds: (f32, f32),

    pub lab_tp_tries: u32,

    pub lab_plats: Vec<(f32, f32, f32)>,
    pub projectiles: Vec<crate::brain::projectiles::Proj>,

    pub opp_size: (f32, f32),

    pub facts: crate::brain::matchup::ComboFacts,

    pub prev_invalid_para: i32,

    pub opp_mag_prev: f32,

    pub wave: WaveLearn,
    pub wave_watch: Option<(usize, u64)>,
    pub wave_logged: u32,
    pub fly_on: bool,
    pub fly_s: f32,
    pub fly_vert: bool,
    pub fly_tumble: bool,

    pub cmd_lr: f32,
    cd_logged: bool,

    pub flags: Flags,

    pub cd_run: Option<cdloop::Run>,
    pub cd_loop: cdloop::Stats,
    pub cd_loop_logged: u32,

    pub step_frame_last: u32,
    pub cd_trace_last: String,

    pub jump_sent: bool,

    pub flick_at: u64,

    pub cd_seen_at: u64, pub in_fist_swap: bool,

    pub parry_grab: bool,

    pub dunk_parry_at: u64, pub dunk_parry_until: u64,

    pub parry_key: (u64, u64), pub parry_seen: u64, pub bk_dodge_at: u64,

    pub cs_ewgf_at: u64,

    pub wgs_nair_at: u64,

    pub prev_flick_at: u64,

    pub ledge_spot: f32,
    pub ledge_spot_until: u64,
    pub prev_sx: i8,

    pub cd_fail_frame: u64,

    pub cj_hits: u32,

    pub loop_hits: u32,
    pub loop_best: u32,

    pub combo_hist: Vec<K>,
    opp_free_frames: u32,
    pub cdc: CdcLearn,

    pub cdc_watch: Option<u64>,

    pub cdc_cd_seen: bool,

    pub cdc_from_cj: bool,

    pub land_kept: u32,
    pub land_cut: u32,
    land_check: Option<u64>,
    prev_opp_air_hs: bool,

    pub early: EarlyLearn,
    pub early_watch: Option<EarlyWatch>,

    pub gate: Option<Gate623>,

    pub reader: cmd::Reader623,

    pub rgate: Option<ReaderGate>,
    pub rgate_stats: [u32; 2],

    pub cj_gate: Option<(u64, u64, Option<u64>, crate::input::BotInput)>,
    pub cj_gate_n: u32,

    pub took_last: Option<(u64, u64)>,
    pub hit_chains: Vec<(String, u64, u32, u32)>,
    pub air_def_at: u64,

    pub tsu_sent: u64,

    pub wings_at: u64,

    pub btn_sent_at: u64,

    pub nair_sync: Option<(u64, u64, usize, usize)>,

    pub rec_dj_depth: f32,

    pub ledge_opt_until: u64,

    pub idle_neutral: u32,

    pub parry_launch_at: u64,

    pub opp_special: (u64, bool),

    pub wait_special_log: u64,

    pub off_mem: Option<Box<LearnFile>>,

    pub net_mem: Option<Box<LearnFile>>,

    pub net_off: u32, pub lat_off: u32,

    pub net_g: f32, pub net_h: f32, pub net_choice: Option<(bool, u64)>, pub net_dodge_at: u64, pub net_grab_at: u64, pub net_prev: (bool, bool, bool, bool),

    pub tilt_at: u64, pub tilt_off: bool, pub net_said: u64,

    pub opp_land_aerial: f32,

    pub dunk_side: (u64, f32),

    pub shield_sent_at: u64,
    pub shield_sent_from: u64,

    pub me_grounded_now: bool,

    pub close_guard_off: u64,
    pub close_guard_log: u64,

    pub gate_stats: [u32; 4],

    pub rescue_req: Option<i32>,
    pub rescue_then: Option<(i32, u64)>,
    pub rescue_cancel: Option<(EarlyKind, u64)>,
    pub rescued: u32,
    pub rescue_logged: u32,

    cd_traced: u32,
    cd_trace: String,

    pub cancel_trace: Option<(usize, usize)>,
    cancel_traced: u32,

    pub calib: HitCalib,
    pub calib_pending: Vec<(K, bool, f32, f32)>,
    pub calib_logged: u32,

    pub loops: LoopLearn,
    pub loop_watch: bool,

    pub dj_at: Option<u64>,

    pub lat: LatLearn,

    pub smash_ok: bool,

    pub opp_used_upb: bool,
    pub opp_used_airdodge: bool,

    pub my_airdodge_used: bool,

    pub last_ledge_seen: u64,

    pub dance_kind: u8,
    pub feint_len: u32,

    pub clock: Option<(K, u64, u32)>,
    clock_motion: f32,

    pub para: ParaLearn,
    pub para_pct: Vec<(f32, u32, u32)>,
    pub aim: Vec<AimRow>,

    pub aim_pending: Option<(u64, u8, [u8; 4])>,

    pub di_strong: bool,

    pub last_spike: Option<(u64, bool)>,

    pub nair_spike_at: Option<u64>,

    pub macro_next: Option<(K, K, u64)>,

    pub prev_me_status: i32, pub gates_done_at: u64,

    pub rec_mix: u8, pub rec_last: u64, pub rec_count: u32, pub ferps_why_at: u64, pub spot_punish_until: u64, pub dthrow_at: u64, pub trump_at: u64, pub rd_risky: bool, pub ferps_xerr: Vec<(i32, f32, u32)>, pub ferps_pred: Option<(u64, f32, f32)>, pub ferps_prev_oy: f32, pub lab_plat_spot: Option<(f32, f32, f32)>, pub lab_plat_done: u8, pub slip: Option<(u64, f32, u8)>, pub plat_drop_at: u64, pub bench_route: bool, pub ferps_shift: Vec<(i32, i32, u32, u32)>, pub ferps_dec_at: u64, pub in_usmash_chase: bool, pub ledge_feint_at: u64, pub ledge_feint_last: u8, pub rec_table: Vec<(u8, i8, u8, u32, u32)>, pub rec_force: Option<u8>, pub wings_x: f32, pub lab_offstage: Option<(f32, f32)>, pub rec_method: u8, pub situ_punished: bool, pub cur_frame: u64, pub ewgf_block_until: u64, pub nothing_at: u64, pub sits: sits::SitLearn, pub situ: Vec<(String, u32, u32)>, pub cur_situ: String, pub cur_situ_at: u64, pub was_hit: bool, pub situ_base: Vec<(String, u32, u32)>, pub ferps_skip_at: u64, pub last_reason_at_burned: u64, pub def_choice: Option<((u64, u64), u8)>, pub def_hist: Vec<u8>, pub def_stats: [(u32, u32); 10], pub def_pending: Option<(u8, u64)>, pub wave_pick: (u64, u8, u8, u64), pub rec_arrive: (u8, u8),

    pub rew: Vec<(String, u8, f32, u32)>, pub rew_cur: Option<(Option<K>, u8, f32, f32, u64)>, pub rew_last: Option<(usize, u64)>, pub rew_prev: f32,

    pub recent_engage: Vec<K>,
    pub demo_bad: Vec<String>,
    pub para_watch: Option<ParaWatch>,

    pub throw_faf: Option<u32>,

    pub dj: DjLearn,

    pub jump: JumpLearn,
    pub dj_watch: Option<DjWatch>,

    pub chain_active: Option<(K, u64, bool)>,

    pub rage_meter: f32,

    pub proj_last: Option<(u32, u64, &'static str)>,
    pub proj_logged: [u32; 8],
    pub proj_log_count: u32,

    pub hits_logged: u32,

    pub links: LinkLearn,

    pub book: ComboBook,

    pub foot: FootLearn,
    pub foot_watch: Option<FootWatch>,

    pub spike: SpikeLearn,
    pub spike_di: [SpikeLearn; 3],
    pub spike_watch: Option<(f32, u64, f32)>,

    pub invuln_end: Vec<(u64, f32)>,

    pub tech_dx: Vec<(u64, f32)>, pub tech_track: Option<(u64, f32, f32)>,

    pub ferps_run: Option<(u64, u32)>,

    pub ferps_land: Option<u64>,

    pub ferps_try: Option<(u64, u8)>,

    pub ferps_aim_logged: u64,

    pub ferps_early: bool,

    pub jab_reset: Option<u64>,

    pub no_foot_until: u64,

    pub ferps_hold: u32,

    pub cover: Vec<(u8, u8, u8, u32, u32)>,
    pub cover_pending: Option<(u8, u8, u8, u64)>,
    pub cover_free: bool,
    pub dgf_buffer: bool,
    pub ferps_nair_wait: u32,
    pub ferps_ff: bool,
    pub posture: u8,
    pub camp_frames: u32,
    pub question_at: u64,
    pub avail_frames: u32,
    pub shield_hit_at: u64,
    pub scare_at: u64,

    pub on_shield_at: u64,
    pub setplay_out_at: u64,
    pub ledge_hab_log: u64,
    pub ledge_grabs: u32,

    pub my_ledge_since: u64,
    pub my_ledge_last: u64,
    pub my_ledge_wait: u32,
    pub dash_ewgf_at: u64,

    pub opp_reach: f32,

    pub nair_ab: [(u32, u32); 2],
    pub nair_ab_pending: Option<(u64, u8)>,

    pub opp_ad_escape: f32,
    pub keep_since: u64,
    pub keep_wait: u32,
    pub zone_log: u64,
    pub dash_ewgf_check: bool,
    pub dash_ewgf_stats: (u32, u32),
    pub questions: u32,
    pub after_shield_hist: Vec<u8>,

    pub ledge_roll_d: f32, pub ledge_roll_from: Option<u64>,

    pub stage_edges: (f32, f32),

    pub blaster_at: u64,

    pub juggle_mix: (u64, u8, f32),

    pub delay_fix: u32, pub delay_fix_at: u64, pub shield_said_at: u64,

    pub air_gap: f32,

    pub ewgf_stats: [(u32, u32); 3], pub fin_stats: [(u32, u32); 6], pub fin_margin: [(u32, u32); 5], pub fin_class: usize, pub wgs_stats: [(u32, u32); 5],
    pub ewgf_d: i32, pub ewgf_d_ok: bool, pub fin_d: i32, pub fin_d_ok: bool, pub fin_d_fails: u32, pub fin_land_at: u64, pub fin_nair: u64, pub fin_pending: bool, pub ewgf_buf_nair: u64, pub ff_adv: i32, pub ff_fails: u32, pub ewgf_d_fails: u32, pub ewgf_land_at: u64, pub ewgf_buf_pending: bool,

    pub flight_sx: f32,
    pub flight_sy: f32,

    pub flight_by: Vec<(K, f32, f32, u32)>,
    pub flight_mv: Option<K>,
    pub flight_watch: Option<(u64, f32, f32, f32, f32)>,
    pub flight_n: u32,
    pub prev_opp_invuln: bool,
    pub prev_opp_motion: u64,
    pub opp_name: String,
    pub links_logged: u32,

    pub throw_fafs: Vec<(String, u32)>,

    pub reach_fix: Vec<(String, String, f32, f32)>,

    pub low_states: Vec<(String, i32, f32)>,

    pub opp_low_h: f32,

    pub whiff_logged: u32,

    pub para_shift: i32,
}

pub const PRED_FAR: f32 = 4.0;

#[derive(Default, Clone, Copy, Debug)]
pub struct KStats {
    pub planned: u32, pub planned_hit: u32, pub whiffs: u32, pub ewgf: u32, pub kills_confirmed: u32,
    pub cancelled: u32, pub reflects: u32, pub reflect_tries: u32, pub cds: u32, pub practice: u32, pub risky_skipped: u32,
    pub offstage: u32,

    pub contact_dt: [u32; 7],

    pub pred_n: u32,
    pub pred_me: [f32; 2],
    pub pred_opp: [f32; 2],
    pub pred_me_far: u32,
    pub pred_opp_far: u32,
}

impl Default for KzBrain { fn default() -> Self { Self::new() } }

impl KzBrain {

    pub fn spike_margin_now(&self) -> f32 {
        if (1..=3).contains(&self.di_seen) {
            let sl = &self.spike_di[self.di_seen as usize - 1];
            if sl.bins.iter().any(|b| b[1] >= 3) { return sl.margin(); }
        }
        self.spike.margin()
    }
}
impl KzBrain {
    pub fn new() -> Self {
        Self { cmd: cmd::CmdCheck::new(), stale: Stale::default(), learned_dx: Vec::new(), wings_rise: 30.0, wings_samples: 0, wings_start: None, wings_measured: false,
               watch: None, crouch_frames: 0, rage_spent: false, rage: false, wings_ok: true, fist_ok: true, prev_status: -1,
               prev_pct: 0.0, prev_opp_pct: 0.0, stats: KStats::default(), last_engage: 0, next_gap: 30, last_blaster: 0,
               dance_dir: 0.0, dance_start: 0, dance_until: 0, opp_shield_frames: 0, opp_plat_frames: 0, last_reason: None, shield_hold: 0, two_frame_at: 0, air_drift: 0.0, air_drift_at: 0, approach_mode: 0, approach_until: 0, macro_pending: None, motion_lock: 0, read_cooldown: 0, combo_miss: 0, combo_retimes: 0, read_retimes: 0, state_cancels: 0, settle_until: 0, idle_frames: 0, gap_block: 0, tether_dodge_at: 0, dash_nair: true, para_dash: None, nair_arms: NairArms::default(), arm_override: None, arm_lock: false, demos: Vec::new(), demo_watch: None, last_release: None, demo_prev_pct: 0.0, combo_demos: Vec::new(), combo_rec: None, ferps_rec: None, demo_prev_hs: false, demo_last_hit: None, opp_pct_now: 0.0, opp_pct_eff: 0.0, last_hit_at: 0, last_hit_mv: None, di_seen: 0, di_x0: 0.0, nair_hit_at: 0, in_bench: false, ff_tap: 0, plat_prev_y: 0, state_streak: (0, 0), traj: None, traj_logged: 0, opp_prev: None, opp_ay: 0.0, cj_high_at: 0, last_hit_oy: 0.0, opp_disp: (0.0, 0.0), opp_ratio: 1.0, opp_ratio_prev: 1.0, last_recovery: None,
               ledge_since: None, throw_done: false, hs_start: 0, prev_hs: 0.0,
               ctx: None, step_frame: 0, prev_motion: 0.0, prev_x: 0.0, cd: CdLearn::default(), cd_watch: None,
               reflect: ReflectLearn::default(), ref_watch: None, commit: None, last_practice: 0, opp_object: u32::MAX,
               projectiles: Vec::new(), opp_size: (9.0, 15.0), facts: crate::brain::matchup::ComboFacts::UNKNOWN, prev_invalid_para: 0, opp_mag_prev: 1.0, wave: WaveLearn::default(), wave_watch: None, wave_logged: 0, fly_on: false, fly_s: 0.0, fly_vert: false, fly_tumble: false, cmd_lr: 0.0, cd_logged: false, flags: Flags::default(), cd_run: None, cd_loop: cdloop::Stats::default(), cd_loop_logged: 0, step_frame_last: 0, cd_trace_last: String::new(), cd_fail_frame: 0, jump_sent: false, flick_at: 0, prev_flick_at: 0, ledge_spot: 16.0, ledge_spot_until: 0, lab_reset: None, lab_dir: 1.0, lab_pct: 0.0, lab_self_pct: 0.0, lab_gap: 0.0, lab_bounds: (-1.0e6, 1.0e6), lab_tp_tries: 0, lab_plats: Vec::new(), prev_sx: 0,
               cj_hits: 0, loop_hits: 0, loop_best: 0, combo_hist: Vec::new(), opp_free_frames: 0, cdc: CdcLearn::default(), cdc_watch: None, cdc_cd_seen: false, cdc_from_cj: false,
               land_kept: 0, land_cut: 0, land_check: None, prev_opp_air_hs: false,
               early: EarlyLearn::default(), early_watch: None, gate: None, reader: cmd::Reader623::new(), rgate: None, rgate_stats: [0; 2], gate_stats: [0; 4], rescue_req: None, rescue_then: None, rescue_cancel: None, rescued: 0, rescue_logged: 0, cd_traced: 0, cd_trace: String::new(), cancel_trace: None, cancel_traced: 0, calib: HitCalib::default(), calib_pending: Vec::new(), calib_logged: 0, loops: LoopLearn::default(), loop_watch: false, dj_at: None, lat: LatLearn::default(), smash_ok: false, opp_used_upb: false, opp_used_airdodge: false, my_airdodge_used: false, last_ledge_seen: 0, dance_kind: 1, feint_len: 3,
               clock: None, clock_motion: 0.0, para: ParaLearn::default(), para_watch: None, throw_faf: None,
               dj: DjLearn::default(), jump: JumpLearn::default(), dj_watch: None, chain_active: None, rage_meter: 0.0,
               proj_last: None, proj_logged: [u32::MAX; 8], proj_log_count: 0, hits_logged: 0,
               links: LinkLearn::default(), book: ComboBook::default(), foot: FootLearn::default(), foot_watch: None, spike: SpikeLearn::default(), spike_di: [SpikeLearn::default(); 3], spike_watch: None, invuln_end: Vec::new(), tech_dx: Vec::new(), tech_track: None, ferps_run: None, ferps_land: None, ferps_try: None, ferps_aim_logged: 0, ferps_early: false, jab_reset: None, no_foot_until: 0, ferps_hold: 0, cover: Vec::new(), cover_pending: None, cover_free: false, dgf_buffer: false, ferps_nair_wait: 0, ferps_ff: false, posture: 0, camp_frames: 0, question_at: 0, avail_frames: 0, shield_hit_at: 0, scare_at: 0, on_shield_at: 0, setplay_out_at: 0, ledge_hab_log: 0, ledge_grabs: 0, my_ledge_since: 0, my_ledge_last: 0, my_ledge_wait: 0, dash_ewgf_at: 0, cj_gate: None, cj_gate_n: 0, took_last: None, hit_chains: vec![("terry".to_string(), 0xab6928cf2, 26, 1), ("terry".to_string(), 0xc701f4d5d, 26, 1)], air_def_at: 0, tsu_sent: 0, wings_at: 0, btn_sent_at: 0, nair_sync: None, rec_dj_depth: 18.0, ledge_opt_until: 0, idle_neutral: 0, parry_launch_at: 0, opp_special: (0, false), wait_special_log: 0, off_mem: None, net_mem: None, net_off: 0, lat_off: 0, net_g: 0.0, net_h: 0.0, net_choice: None, net_dodge_at: 0, net_grab_at: 0, net_prev: (false, false, false, false), tilt_at: 0, tilt_off: false, net_said: 0, opp_land_aerial: -1.0, dunk_side: (0, 0.0), cd_seen_at: 0, in_fist_swap: false, parry_grab: false, bk_dodge_at: 0, parry_key: (0, 0), parry_seen: 0, dunk_parry_at: 0, dunk_parry_until: 0, wgs_nair_at: 0, cs_ewgf_at: 0, shield_sent_at: 0, shield_sent_from: 0, me_grounded_now: false, close_guard_off: 0, close_guard_log: 0, opp_reach: 22.0, nair_ab: [(0, 0); 2], nair_ab_pending: None, opp_ad_escape: 0.0, keep_since: 0, keep_wait: 0, zone_log: 0, dash_ewgf_check: false, dash_ewgf_stats: (0, 0), questions: 0, after_shield_hist: Vec::new(), ledge_roll_d: 0.0, ledge_roll_from: None, stage_edges: (-80.0, 80.0), blaster_at: 0, juggle_mix: (0, 0, 14.0), delay_fix: 0, delay_fix_at: 0, shield_said_at: 0, air_gap: 5.0, para_pct: Vec::new(), aim: Vec::new(), ferps: Vec::new(), stage_id: -1, ewgf_stats: [(0, 0); 3], fin_stats: [(0, 0); 6], fin_margin: [(0, 0); 5], fin_class: 0, wgs_stats: [(0, 0); 5], fin_d: 5, fin_d_ok: false, fin_d_fails: 0, fin_land_at: 0, fin_nair: 0, fin_pending: false, aim_pending: None, di_strong: false, last_spike: None, nair_spike_at: None, macro_next: None, prev_me_status: 0, gates_done_at: 0, rec_mix: 0, rec_last: 0, rec_count: 0, ferps_why_at: 0, spot_punish_until: 0, dthrow_at: 0, trump_at: 0, rd_risky: false, ferps_xerr: Vec::new(), ferps_pred: None, ferps_prev_oy: 0.0, lab_plat_spot: None, lab_plat_done: 0, slip: None, plat_drop_at: 0, bench_route: false, ferps_shift: Vec::new(), ferps_dec_at: 0, in_usmash_chase: false, ledge_feint_at: 0, ledge_feint_last: 9, rec_table: Vec::new(), rec_force: None, wings_x: 0.6, lab_offstage: None, rec_method: 0, situ_punished: false, cur_frame: 0, ewgf_block_until: 0, nothing_at: 0, sits: sits::SitLearn::default(), situ: Vec::new(), cur_situ: String::new(), cur_situ_at: 0, was_hit: false, situ_base: Vec::new(), ferps_skip_at: 0, last_reason_at_burned: 0, def_choice: None, def_hist: Vec::new(), def_stats: [(0, 0); 10], def_pending: None, wave_pick: (0, 0, 9, 0), rec_arrive: (0, 9), rew: Vec::new(), rew_cur: None, rew_last: None, rew_prev: -1.0, recent_engage: Vec::new(), demo_bad: Vec::new(), ewgf_d: 4, ewgf_d_ok: false, ewgf_buf_nair: 0, ff_adv: 2, ff_fails: 0, ewgf_d_fails: 0, ewgf_land_at: 0, ewgf_buf_pending: false, flight_sx: 1.0, flight_sy: 1.0, flight_by: Vec::new(), flight_mv: None, flight_watch: None, flight_n: 0, prev_opp_invuln: false, prev_opp_motion: 0, opp_name: String::new(), links_logged: 0,
               throw_fafs: Vec::new(), reach_fix: Vec::new(), low_states: Vec::new(), opp_low_h: f32::MAX, whiff_logged: 0, para_shift: 0 }
    }
    fn path() -> &'static str { "sd:/ultimate/kazuyabot/learned/kazuya_moves.toml" }

    pub fn load() -> Self {
        let mut s = Self::new();

        macros::load();
        s.cmd = cmd::CmdCheck::load();
        if let Some(f) = std::fs::read_to_string(Self::path()).ok().and_then(|t| toml::from_str::<LearnFile>(&t).ok()) { s.apply_file(f, true); }

        s.net_mem = std::fs::read_to_string(Self::net_path()).ok().and_then(|t| toml::from_str::<LearnFile>(&t).ok()).map(Box::new);
        crate::log!("[kazuyabot] Kazuya : inputs vérifiés [{}], déplacements mesurés {}, crouch dash : rechaînage frame {} ({} réussis / {} refusés), annulations immédiates [{}], reflect : {} types de projectiles connus",
                    s.cmd.summary(), s.learned_dx.len(), s.cd.chain_at, s.cd.chain_ok, s.cd.chain_fail, s.early.summary(), s.reflect.kinds.len());
        s
    }

    pub fn apply_file(&mut self, f: LearnFile, full: bool) {
        let s = self;
        if full {
            s.learned_dx.clear();
            for (name, dx, n) in f.dx {
                if let Some(m) = data::MOVES.iter().find(|m| m.name == name) { s.learned_dx.push((m.id, dx, n)); }
            }
            if f.wings_samples > 0 { s.wings_rise = f.wings_rise; s.wings_samples = f.wings_samples; }
        }
        if let Some(mut cd) = f.cd {
            cd.disp.resize(25, 0.0);
            cd.disp_n.resize(25, 0);
            if cd.v < 32 {

                let d = CdLearn::default();
                cd.chain_at = d.chain_at; cd.chain_ok = 0; cd.chain_fail = 0; cd.best_ok = 0; cd.worst_fail = 0; cd.v = 32;
            }
            cd.chain_at = cd.chain_at.clamp(13, 19);
            s.cd = cd;
        }
        if let Some(mut e) = f.early4 { e.fix(); s.early = e; }
        if let Some(c) = f.calib { s.calib = c; }
        if let Some(l) = f.loops { s.loops = l; }
        if let Some(pl) = f.para2 { s.para = pl; }
        if let Some(d) = f.dj2 { s.dj = d; }
        if let Some(j) = f.jump { s.jump = j; }
        if let Some(r) = f.reflect { s.reflect = r; }
        if let Some(d) = f.cdc {
            s.cdc = CdcLearn { wait: d.wait.clamp(0, 11), dash: d.dash.min(5), soft: d.soft.min(7), pat: d.pat.min(3), ..d };

            if !s.cdc.v68 {
                s.cdc.v68 = true; s.cdc.center = None; s.cdc.tested.clear(); s.cdc.best_links = 0; s.cdc.target = 0;
                s.cdc.dash = 0; s.cdc.pat = 0; s.cdc.pairs = false;
            }

            s.cdc.keep_found();
            if !s.cdc.v88 || !s.cdc.v89 {
                s.cdc.v88 = true; s.cdc.v89 = true; s.cdc.center = None; s.cdc.tested.clear(); s.cdc.best_links = 0; s.cdc.target = 0;
                s.cdc.dash = 0; s.cdc.pat = 0; s.cdc.pairs = false; s.cdc.wait = 7; s.cdc.soft = 3; s.cdc.from_cj = 0; s.cdc.ok = 0; s.cdc.fail = 0;
            }
        }
        if let Some((k, c)) = f.landing { s.land_kept = k; s.land_cut = c; }
        if let Some(l) = f.links { s.links = l; }
        if let Some(bk) = f.book { s.book = bk; }
        if let Some(ft) = f.foot { s.foot = ft; }
        if let Some(sp) = f.spike { s.spike = sp; }
        if let Some(sp) = f.spike_di { s.spike_di = sp; }
        if let Some(na) = f.nair_arms { s.nair_arms = na; }
        if let Some(dm) = f.demos { s.demos = dm; }

        { let n0 = s.demos.len(); s.demos.retain(|d| demo_sane(d)); if s.demos.len() != n0 { crate::log!("[kazuyabot] démos EWGF > nair : {} démo(s) retirée(s) (nair plus de 30 frames après le saut : ce n'est pas le geste)", n0 - s.demos.len()); } }
        if let Some(cd) = f.combo_demos { s.combo_demos = cd; }
        if let Some(b) = f.demo_bad { s.demo_bad = b; }
        s.fix_demo_categories();

        for d in s.combo_demos.iter_mut() {
            if let Some(j) = (1..d.moves.len()).find(|&j| d.moves[j - 1].0 == "nair" && d.moves[j].0 == "dftilt" && d.moves[j].4 < 50.0) { d.moves.truncate(j); }
        }
        s.book.rows.retain(|r| !(r.1 == "nair" && r.2 == "dftilt" && r.3 <= 2));

        for d in s.combo_demos.iter_mut() {
            for j in 1..d.moves.len() { if d.moves[j - 1].0 == "EWGF" && d.moves[j].0 == "crouch jab" && d.moves[j].1 > 80 { d.moves[j].3 = false; } }
        }
        if let Some(ag) = f.air_gap { s.air_gap = ag.clamp(-5.0, 12.0); }

        if let Some((d, ok)) = f.ewgf_land { s.ewgf_d = d.clamp(3, 5); s.ewgf_d_ok = ok; }

        let _ = f.ff_adv; s.ff_adv = 2;
        if let Some(v) = f.ewgf_stats { for (i, x) in v.iter().take(3).enumerate() { s.ewgf_stats[i] = *x; } }
        if let Some(v) = f.ferps { s.ferps = v; }
        if let Some(v) = f.fin_stats { for (i, x) in v.iter().take(6).enumerate() { s.fin_stats[i] = *x; } }
        if let Some(v) = f.fin_margin { for (i, x) in v.iter().take(5).enumerate() { s.fin_margin[i] = *x; } }
        if let Some(v) = f.wgs_stats { for (i, x) in v.iter().take(5).enumerate() { s.wgs_stats[i] = *x; } }

        s.ewgf_d = Self::stat_pick(&s.ewgf_stats) as i32 + 3;
        s.fin_d = Self::stat_pick(&s.fin_stats) as i32 + 2;
        if let Some((d, ok)) = f.fin_land { s.fin_d = d.clamp(2, 7); s.fin_d_ok = ok; }
        if let Some(v) = f.para_pct { s.para_pct = v; }
        if let Some(v) = f.aim { s.aim = v; }
        if let Some(t) = f.throws { s.throw_fafs = t; }
        if let Some(r) = f.reach { s.reach_fix = r; }
        if let Some(l) = f.low { s.low_states = l; }

        s.low_states.retain(|l| l.1 != 0x87);
        if let Some(p) = f.para_shift { s.para_shift = p.clamp(-6, 6); }
        if let Some(wv) = f.wave { s.wave = wv; }
        if let Some(cl) = f.cd_loop { s.cd_loop = cl; }
        if f.aim_fix275 != Some(true) {
            if let Some(r) = s.aim.iter_mut().find(|r| r.cat == 1 && r.di == 3 && r.off == 4) {
                r.h = (r.h + 2).min(r.t);
                crate::log!("[kazuyabot] nair après down throw (DI out, distance 14) : les 2 ratés de PS2 retirés (il était sur la plateforme) -> {}/{}", r.h, r.t);
            }
        }
        if let Some(v) = f.situ { s.situ = v; }
        if let Some(v) = f.sits { s.sits = v; }
        if f.sits_fix345 != Some(true) {
            s.sits.forget(&["recovery", "moi au rebord", "juggle subi"]);
            crate::log!("[kazuyabot] v345 : résultats faussés des micro-situations « recovery » et « juggle subi » oubliés (ils repartent de zéro)");
        }
        if let Some(v) = f.rec_table { s.rec_table = v; }
        if let Some(v) = f.ferps_shift { s.ferps_shift = v; }
        if let Some(v) = f.cover { s.cover = v; }
        if let Some(v) = f.dash_ewgf { s.dash_ewgf_stats = v; }
        if let Some(v) = f.nair_ab { if v.len() == 2 { s.nair_ab = [v[0], v[1]]; } }
        if let Some(v) = f.chains { if !v.is_empty() { s.hit_chains = v; } }

        if let Some(v) = f.ferps_xerr { s.ferps_xerr = v.into_iter().filter(|r| r.1.abs() <= 10.0).collect(); }
        if let Some(d) = f.def_stats { for (i, x) in d.into_iter().take(10).enumerate() { s.def_stats[i] = x; } }
        if let Some(h) = f.def_hist { s.def_hist = h; }

        if let Some(v) = f.rew { s.rew = v; }
        if f.def_fix414 != Some(true) {
            s.def_stats = [(0, 0); 10];
            s.def_hist.clear();
            s.sits.forget_opts(&["défense : "]);
            crate::log!("[kazuyabot] v414 : comptes des choix défensifs faussés (bouclier jugé « puni » alors qu'il n'était pas sorti) remis à zéro");
        }
        if let Some(r) = f.rec_count { s.rec_count = r; }
        if let Some(v) = f.invuln_end { s.invuln_end = v; }
        if let Some(p) = f.lat_prior { s.lat.prior = p.clamp(1, 9); }
    }

    pub fn throw_faf_for(&self, t: data::KThrow) -> u32 {
        let td = data::throw(t);
        self.throw_fafs.iter().find(|r| r.0 == td.name).map_or(td.faf, |r| r.1)
    }
    pub fn set_throw_faf(&mut self, t: data::KThrow, faf: u32) {
        let name = data::throw(t).name;
        match self.throw_fafs.iter_mut().find(|r| r.0 == name) { Some(r) => r.1 = faf, None => self.throw_fafs.push((name.to_string(), faf)) }
    }

    pub fn reach_delta(&self, id: K) -> f32 {

        let air = if data::get(id).kind == data::Kind::Air { -self.air_gap.clamp(0.0, 10.0) * 0.8 } else { 0.0 };
        self.reach_delta_ground(id) + air
    }
    fn reach_delta_ground(&self, id: K) -> f32 {
        let name = data::get(id).name;
        if let Some(r) = self.reach_fix.iter().find(|r| r.0 == self.opp_name && r.1 == name) { return r.3; }

        let v: Vec<f32> = self.reach_fix.iter().filter(|r| r.1 == name).map(|r| r.3).collect();
        if v.is_empty() { 0.0 } else { v.iter().sum::<f32>() / v.len() as f32 }
    }
    pub fn set_reach(&mut self, id: K, max_hit: f32, delta: f32) {
        let (opp, name) = (self.opp_name.clone(), data::get(id).name.to_string());
        match self.reach_fix.iter_mut().find(|r| r.0 == opp && r.1 == name) {
            Some(r) => { r.2 = max_hit; r.3 = delta; }
            None => self.reach_fix.push((opp, name, max_hit, delta)),
        }
    }

    pub fn fix_demo_categories(&mut self) {
        let mut fixed = 0;
        for d in self.demos.iter_mut() {
            if !(d.after.is_empty() || d.after == "EWGF") { continue; }
            let mut cats: Vec<&str> = Vec::new();
            for cd in self.combo_demos.iter() {
                for j in 1..cd.moves.len() {
                    if cd.moves[j].0 != "nair" || cd.moves[j - 1].0 != "EWGF" || (cd.moves[j].4 - d.pct).abs() > 1.5 { continue; }
                    let before = if j >= 2 { cd.moves[j - 2].0.as_str() } else { "" };
                    let cat = if before == "nair" { "nair" } else if before == "grab" { "grab" } else { "" };
                    if !cats.contains(&cat) { cats.push(cat); }
                }
            }
            if cats.len() == 1 && cats[0] != d.after { d.after = cats[0].to_string(); fixed += 1; }
            else if cats.is_empty() && d.after == "EWGF" { d.after = "nair".into(); fixed += 1; }
        }
        if fixed > 0 { crate::log!("[kazuyabot] tes démos de nair : {} rangées dans leur catégorie (1er nair / après down throw / 2e nair)", fixed); }
    }

    pub fn rew_band(pct: f32) -> u8 { if pct < 40.0 { 0 } else if pct < 80.0 { 1 } else if pct < 120.0 { 2 } else { 3 } }

    pub fn rew_measured(&self, mv: K, pct: f32) -> Option<(f32, u32)> {
        let (n, b) = (data::get(mv).name, Self::rew_band(pct));
        self.rew.iter().find(|r| r.0 == n && r.1 == b && r.3 > 0).map(|r| (r.2 / r.3 as f32, r.3))
    }

    pub fn rew_tick(&mut self, p: &FighterSnapshot, o: &FighterSnapshot, frame: u64) {
        let prev = self.rew_prev;
        self.rew_prev = o.percent;

        if prev < 0.0 { return; }
        let died = o.percent < prev - 20.0;
        if died {
            if self.rew_cur.is_some() { self.rew_close(frame, true); }
            else if let Some((i, at)) = self.rew_last.take() { if frame <= at + 300 { if let Some(r) = self.rew.get_mut(i) { r.2 += 40.0; } } }
            return;
        }
        if o.percent > prev + 0.5 {
            let id = current_move(p);
            let fresh = self.rew_cur.map_or(true, |c| frame > c.4 + 75);
            if fresh {
                self.rew_close(frame, false);
                self.rew_cur = Some((id, Self::rew_band(prev), prev, o.percent, frame));
            } else if let Some(c) = self.rew_cur.as_mut() { c.3 = o.percent; c.4 = frame; if c.0.is_none() { c.0 = id; } }
        } else if self.rew_cur.map_or(false, |c| frame > c.4 + 75) { self.rew_close(frame, false); }
    }
    fn rew_close(&mut self, frame: u64, kill: bool) {
        let Some((mv, band, p0, p1, last)) = self.rew_cur.take() else { return };
        let Some(mv) = mv else { return };
        let gain = (p1 - p0).max(0.0) + if kill { 40.0 } else { 0.0 };
        let name = data::get(mv).name;
        let i = match self.rew.iter().position(|r| r.0 == name && r.1 == band) {
            Some(i) => i,
            None => { self.rew.push((name.to_string(), band, 0.0, 0)); self.rew.len() - 1 }
        };
        let r = &mut self.rew[i];
        if r.3 >= 60 { r.2 *= 59.0 / r.3 as f32; r.3 = 59; }
        r.2 += gain; r.3 += 1;
        self.rew_last = if kill { None } else { Some((i, last)) };
        crate::log!("[kazuyabot] f{} reward mesuré : ouverture par {} à {:.0} % : +{:.0}{} | moyenne de ce coup dans cette tranche : +{:.0} sur {} essais", frame, name, p0, gain,
                    if kill { " (stock pris)" } else { "" }, r.2 / r.3 as f32, r.3);
    }
    fn stat_note(x: &mut (u32, u32), hit: bool) { if x.0 >= 40 { x.1 = ((x.1 as f32) * 39.0 / 40.0).round() as u32; x.0 = 39; } x.0 += 1; if hit { x.1 += 1; } }

    fn stat_note_fair(x: &mut (u32, u32), hit: bool) { if x.0 >= 40 { x.1 = (x.1 * 39 + if hit { 39 } else { 0 }) / 40; x.0 = 39; } x.0 += 1; if hit { x.1 += 1; } }

    fn note_stat(net: bool, x: &mut (u32, u32), hit: bool) { if net { Self::stat_note_fair(x, hit) } else { Self::stat_note(x, hit) } }

    pub fn wgs_bucket(pct: f32) -> Option<usize> {
        let k = ((pct - 30.0) / 10.0).round();
        if (0.0..=4.0).contains(&k) && (pct - (30.0 + 10.0 * k)).abs() <= 5.0 { Some(k as usize) } else { None }
    }

    pub fn wgs_note(&mut self, pct: f32, ok: bool) {
        if let Some(k) = Self::wgs_bucket(pct) { Self::stat_note(&mut self.wgs_stats[k], ok); self.save(); }
    }

    pub fn wgs_ok_at(&self, pct: f32) -> bool {
        Self::wgs_bucket(pct).map_or(false, |k| { let (t, h) = self.wgs_stats[k]; t >= 3 && h * 10 >= t * 6 })
    }
    pub fn wgs_table(&self) -> String {
        (0..5).map(|k| format!("{} % {}/{}", 30 + 10 * k, self.wgs_stats[k].1, self.wgs_stats[k].0)).collect::<Vec<_>>().join(", ")
    }
    fn stat_pick(v: &[(u32, u32)]) -> usize {
        let prior: &[(u32, u32)] = if v.len() == 3 { &EWGF_PRIOR } else { &FIN_PRIOR };
        (0..v.len()).max_by(|a, b| {
            let r = |i: usize| { let (pt, ph) = prior.get(i).copied().unwrap_or((0, 0)); (v[i].1 + ph) as f32 / (v[i].0 + pt).max(1) as f32 };
            r(*a).partial_cmp(&r(*b)).unwrap_or(std::cmp::Ordering::Equal)
        }).unwrap_or(0)
    }
    fn stat_table(v: &[(u32, u32)], base: i32) -> String { v.iter().enumerate().map(|(i, x)| format!("{} f {}/{}", i as i32 + base, x.1, x.0)).collect::<Vec<_>>().join(", ") }
    pub fn note_ff_nair(&mut self, ok: bool, frame: u64) {

        let _ = (ok, frame); return;
        #[allow(unreachable_code)]
        if self.ff_adv == 0 { return; }
        if ok { self.ff_fails = 0; return; }
        self.ff_fails += 1;
        if self.ff_fails >= 4 {
            crate::log!("[kazuyabot] f{} fastfall avancé de {} f : 4 nairs ratés de suite -> retour à ton timing d'avant (sauvegardé)", frame, self.ff_adv);
            self.ff_adv = 0; self.ff_fails = 0; self.save();
        }
    }
    pub fn learn_link(&mut self, prev: K, next: K, hit: bool, frame: u64) {

        let net = true;

        if prev == K::Nair && matches!(next, K::DevilFist | K::Dgf) && self.fin_pending {
            self.fin_pending = false;
            let d0 = self.fin_d;
            let k = (d0 - 2).clamp(0, 5) as usize;
            Self::note_stat(net, &mut self.fin_stats[k], hit);

            let cl = self.fin_class.min(4);
            Self::note_stat(net, &mut self.fin_margin[cl], hit);
            let names = ["jugé true", "contact à sa frame libre", "1 frame après", "2 frames après", "3 frames après"];
            crate::log!("[kazuyabot] f{} side B après le nair, marge « {} » : {} | par marge (touchés/essais) : {}", frame, names[cl], if hit { "TOUCHÉ" } else { "raté" },
                        (0..5).map(|i| format!("{} {}/{}", names[i], self.fin_margin[i].1, self.fin_margin[i].0)).collect::<Vec<_>>().join(", "));
            self.fin_d = Self::stat_pick(&self.fin_stats) as i32 + 2;
            self.fin_d_ok = self.fin_stats.iter().all(|x| x.0 >= 10);
            crate::log!("[kazuyabot] f{} {} après le nair, {} f après l'atterrissage : {} | par délai (true/essais) : {} -> prochain {} f", frame, data::get(next).name, d0,
                        if hit { "TRUE" } else { "raté" }, Self::stat_table(&self.fin_stats, 2), self.fin_d);
            self.save();
        }
        if prev == K::Nair && next == K::Ewgf && self.ewgf_buf_pending {
            self.ewgf_buf_pending = false;
            let d0 = self.ewgf_d;
            let k = (d0 - 3).clamp(0, 2) as usize;
            Self::note_stat(net, &mut self.ewgf_stats[k], hit);
            self.ewgf_d = Self::stat_pick(&self.ewgf_stats) as i32 + 3;
            self.ewgf_d_ok = self.ewgf_stats.iter().all(|x| x.0 >= 10);
            crate::log!("[kazuyabot] f{} EWGF après le nair, {} f après l'atterrissage : {} | par délai (true/essais) : {} -> prochain {} f", frame, d0,
                        if hit { "TRUE" } else { "raté" }, Self::stat_table(&self.ewgf_stats, 3), self.ewgf_d);
            self.save();
        }
        let opp = if self.opp_name.is_empty() { "?".to_string() } else { self.opp_name.clone() };
        let before = self.links.factor(&opp, prev, next);
        let (t, h) = self.links.learn_with(&opp, prev, next, hit, net);
        let after = self.links.factor(&opp, prev, next);
        if self.links_logged < 40 && (!hit || t <= 2 || (before > 0.0) != (after > 0.0)) {
            self.links_logged += 1;
            crate::log!("[kazuyabot] f{} enchaînement réel {} > {} sur {} : {} ({} touches / {} essais){}", frame, data::get(prev).name, data::get(next).name, opp,
                        if hit { "touché" } else { "RATÉ" }, h, t, if after <= 0.0 { " -> abandonné (il ne marche pas en vrai)" } else { "" });
        }
    }

    pub fn save(&self) { SAVE_DUE.store(true, std::sync::atomic::Ordering::Relaxed); }
    pub fn save_flush(&self, frame: u64, quiet: bool) {
        if !SAVE_DUE.load(std::sync::atomic::Ordering::Relaxed) || !quiet { return; }

        if crate::log::live_match() { return; }
        if frame < LAST_SAVE.load(std::sync::atomic::Ordering::Relaxed) + 1800 && frame >= LAST_SAVE.load(std::sync::atomic::Ordering::Relaxed) { return; }
        SAVE_DUE.store(false, std::sync::atomic::Ordering::Relaxed);
        LAST_SAVE.store(frame, std::sync::atomic::Ordering::Relaxed);
        self.save_now();
    }
    pub fn save_now(&self) {
        crate::log::SAVED.store(true, std::sync::atomic::Ordering::Relaxed);
        SAVE_DUE.store(false, std::sync::atomic::Ordering::Relaxed);
        self.cmd.save();
        let (f, net) = self.files_to_save();

        let path = Self::path().to_string();

        crate::log::run_async(Box::new(move || {
            if let Ok(t) = toml::to_string(&f) { crate::log::write_async(path, t); }
            if let Some(n) = net { if let Ok(t) = toml::to_string(&n) { crate::log::write_async(Self::net_path().to_string(), t); } }
        }));
    }

    pub fn files_to_save(&self) -> (LearnFile, Option<LearnFile>) {
        match &self.off_mem {
            Some(off) => ((**off).clone(), Some(Self::net_stats(self.to_file()))),
            None => (self.to_file(), None),
        }
    }
    fn net_path() -> &'static str { "sd:/ultimate/kazuyabot/learned/kazuya_en_ligne.toml" }

    pub fn net_stats(f: LearnFile) -> LearnFile {
        LearnFile { ewgf_land: f.ewgf_land, ewgf_stats: f.ewgf_stats, fin_stats: f.fin_stats, fin_margin: f.fin_margin, fin_land: f.fin_land, links: f.links, loops: f.loops,
                    dash_ewgf: f.dash_ewgf, def_stats: f.def_stats, def_hist: f.def_hist, situ: f.situ, sits: f.sits, aim_fix275: Some(true), sits_fix345: Some(true), def_fix414: Some(true), rew: f.rew, ..Default::default() }
    }

    pub fn net_memory(&mut self, on: bool, frame: u64) {
        if on {
            self.net_off = 0;
            if self.off_mem.is_none() {

                let mut off = self.to_file();
                off.lat_prior = Some(if self.lat_off != 0 { self.lat_off } else { self.lat.prior });
                self.off_mem = Some(Box::new(off));
                let kept = self.net_mem.is_some();

                if play::NET_RULES { if let Some(n) = self.net_mem.clone() { self.apply_file(*n, false); } }
                crate::log!("[kazuyabot] f{} EN LIGNE : mémoire hors ligne mise de côté (rien de cette partie n'y sera écrit){}", frame,
                            if kept && play::NET_RULES { " ; timings appris en ligne les fois d'avant repris" } else { " ; je joue avec les timings hors ligne, décalés du délai" });
            }
        } else if self.off_mem.is_none() { if self.lat.measured() { self.lat_off = self.lat.total(); } }
        else if self.lat.measured() {
            self.net_off += 1;
            if self.net_off >= 90 {
                self.net_off = 0;
                let n = Self::net_stats(self.to_file());
                let path = Self::net_path().to_string();
                let n2 = n.clone();
                crate::log::run_async(Box::new(move || { if let Ok(t) = toml::to_string(&n2) { crate::log::write_async(path, t); } }));
                self.net_mem = Some(Box::new(n));
                if let Some(off) = self.off_mem.take() { self.apply_file(*off, true); }
                crate::log!("[kazuyabot] f{} hors ligne : mémoire hors ligne remise telle qu'elle était (ce qui a été appris en ligne est rangé à part)", frame);
            }
        }
    }

    pub fn to_file(&self) -> LearnFile {
        LearnFile { dx: self.learned_dx.iter().map(|(id, dx, n)| (data::get(*id).name.to_string(), *dx, *n)).collect(),
                            wings_rise: self.wings_rise, wings_samples: self.wings_samples, cd: Some(self.cd.clone()), reflect: Some(self.reflect.clone()),
                            cdc: Some(self.cdc.clone()), landing: Some((self.land_kept, self.land_cut)), early4: Some(self.early.clone()), calib: Some(self.calib.clone()), loops: Some(self.loops.clone()),
                            para2: Some(self.para.clone()), dj2: Some(self.dj.clone()), jump: Some(self.jump.clone()), links: Some(self.links.clone()),
                            throws: Some(self.throw_fafs.clone()), reach: Some(self.reach_fix.clone()), low: Some(self.low_states.clone()), para_shift: Some(self.para_shift), wave: Some(self.wave), cd_loop: Some(self.cd_loop), book: Some(self.book.clone()), foot: Some(self.foot), spike: Some(self.spike), spike_di: Some(self.spike_di), nair_arms: Some(self.nair_arms.clone()), demos: Some(self.demos.clone()), combo_demos: Some(self.combo_demos.clone()), demo_bad: Some(self.demo_bad.clone()), air_gap: Some(self.air_gap), ewgf_land: Some((self.ewgf_d, self.ewgf_d_ok)), ff_adv: Some(self.ff_adv), ewgf_stats: Some(self.ewgf_stats.to_vec()), fin_stats: Some(self.fin_stats.to_vec()), fin_margin: Some(self.fin_margin.to_vec()), wgs_stats: Some(self.wgs_stats.to_vec()), fin_land: Some((self.fin_d, self.fin_d_ok)), para_pct: Some(self.para_pct.clone()), aim: Some(self.aim.clone()), ferps: Some(self.ferps.clone()),
                            def_stats: Some(self.def_stats.to_vec()), aim_fix275: Some(true), nair_ab: Some(self.nair_ab.to_vec()), chains: Some(self.hit_chains.clone()), sits_fix345: Some(true), def_fix414: Some(true), rew: Some(self.rew.clone()), situ: Some(self.situ.clone()), sits: Some(self.sits.clone()), rec_table: Some(self.rec_table.clone()), ferps_shift: Some(self.ferps_shift.clone()), cover: Some(self.cover.clone()), dash_ewgf: Some(self.dash_ewgf_stats), ferps_xerr: Some(self.ferps_xerr.clone()), def_hist: Some(self.def_hist.clone()), rec_count: Some(self.rec_count), invuln_end: Some(self.invuln_end.clone()), lat_prior: Some(if self.lat.measured() { self.lat.total() } else { self.lat.prior }) }
    }

    pub fn cd_stop_failed(&self, frame: u64) -> bool { self.cd_fail_frame != 0 && frame.saturating_sub(self.cd_fail_frame) < 20 }

    pub fn note_sent(&mut self, i: &BotInput, tick: u64) {
        self.lat.note_sent(i.stick_x, i.stick_y, tick);
        self.reader.push(tick, i.stick_x, i.stick_y);
        self.jump_sent = i.jump;
        if i.attack || i.special || i.grab { self.btn_sent_at = tick; }

        if i.stick_x.unsigned_abs() > 80 && self.prev_sx.unsigned_abs() < 50 { self.prev_flick_at = self.flick_at; self.flick_at = tick; }

        if i.shield && !i.grab && self.me_grounded_now {
            if self.shield_sent_at == 0 || tick != self.shield_sent_at + 1 { self.shield_sent_from = tick; }
            self.shield_sent_at = tick;
        }
        self.prev_sx = i.stick_x;
    }

    pub fn hidden_delay(&self) -> u32 { if self.lat.measured() { 0 } else { self.delay_fix } }
    pub fn latency(&self) -> u32 { self.lat.total() + self.hidden_delay() }

    pub fn lat_extra(&self) -> u32 { (self.lat.total() + self.hidden_delay()).saturating_sub(1).min(10) }

    pub fn busy_left(&self, p: &FighterSnapshot, frame: u64) -> Option<u32> {
        let (m, start, stop) = self.clock?;

        if current_move(p) != Some(m) || matches!(m, K::HeavensDoor | K::RageDrive | K::DevilFist | K::Blaster | K::Gates | K::Dgf) { return None; }

        if let Some((cm, at, _)) = self.chain_active {
            if data::chain_base(cm) == m && frame <= at + data::get(cm).faf as u64 + 30 { return None; }
        }

        let faf = if m == K::Grab { self.throw_faf? } else { data::get(m).faf };
        let run = (frame.saturating_sub(start) as u32).saturating_sub(stop);
        let left = faf.saturating_sub(run + 1);

        Some(if p.in_hitlag { left + 1 } else { left })
    }

    pub fn para_learned(&self) -> Option<(u32, u32)> { self.para.learned() }

    pub fn para_learned_at(&self, pct: f32) -> Option<(u32, u32)> {
        let mut v: Vec<&(f32, u32, u32)> = self.para_pct.iter().filter(|p| (p.0 - pct).abs() <= 6.0).collect();
        if v.len() < 3 { return self.para_learned(); }
        v.sort_by_key(|p| p.1);
        let rel = v[v.len() / 2].1;
        let mut a: Vec<u32> = v.iter().map(|p| p.2).collect();
        a.sort();
        Some((rel, a[a.len() / 2]))
    }

    pub fn fly_gravity(&self, body: &crate::brain::physics::Body) -> (f32, f32) {
        use crate::brain::physics as ph;
        let g = if self.fly_vert { ph::vertical_gravity(body.weight) } else { body.gravity };
        let cap = ph::fall_cap_for(body, self.fly_vert, self.fly_tumble);
        ((g * self.fly_s).min(cap), cap)
    }

    pub fn opp_speedup(&self, o: &FighterSnapshot) -> (f32, u32) {

        if o.speed_up > 1.01 && o.speed_up < 8.0 && o.in_hitstun() && !o.in_hitlag {

            let d = if self.opp_mag_prev > o.speed_up + 0.001 && self.opp_mag_prev < 8.0 { (o.speed_up / self.opp_mag_prev).clamp(0.8, 0.97) } else { 0.905 };

            return (o.speed_up, ((o.speed_up.ln() / -d.ln()).round() as u32).clamp(1, 40));
        }
        let m = self.opp_ratio;
        if o.grounded || !o.in_hitstun() || o.in_hitlag || m < 1.12 { return (1.0, 0); }

        let slope = if self.opp_ratio_prev > m + 0.02 && self.opp_ratio_prev < 6.0 { self.opp_ratio_prev - m } else { (m - 1.0) / 12.0 };
        (m, (((m - 1.0) / slope.max(0.01)).ceil() as u32).clamp(1, 40))
    }

    pub fn paralysis_elapsed(&self, frame: u64) -> Option<u32> {
        let w = self.para_watch?;
        if w.release.is_some() { return None; }
        let e = frame.saturating_sub(w.hit) as u32;

        let max = self.para.learned().map_or(30, |(rel, _)| rel + 8);
        (e <= max).then_some(e)
    }

    pub fn plan_rescue(&mut self, frame: u64, p: &FighterSnapshot) {
        if !rescue::ON || p.in_hitstun() || p.is_held() || !p.grounded { self.rescue_then = None; self.rescue_cancel = None; return; }
        let step = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;

        if let Some((st, until)) = self.rescue_then {
            if p.status == step { self.rescue_req = Some(st); self.rescue_then = None; return; }
            if frame > until || p.status == st { self.rescue_then = None; }
        }
        let lat = self.latency() as u64;

        if let Some((c, at, buffered)) = self.cmd.pending_info() {
            if !buffered && frame >= at + lat + 1 && !c.expected().contains(&p.status) {
                if let Some(plan) = rescue::plan_for(c, p.status, p.motion_frame, p.can_act) {
                    self.cmd.fail_now(p.status, frame);
                    self.rescue_req = Some(plan.now);
                    self.rescue_then = plan.then.map(|t| (t, frame + 3));
                    self.rescued += 1;
                    if self.rescue_logged < 20 {
                        self.rescue_logged += 1;
                        crate::log!("[kazuyabot] f{} input rattrapé : {} demandé directement au jeu (l'input avait donné : {}){}", frame, c.name(),
                                    cmd::status_name(p.status), if plan.then.is_some() { " : crouch dash puis le coup, comme le jeu" } else { "" });
                    }
                    return;
                }
            }
        }

        if let Some((kind, at)) = self.rescue_cancel {
            if frame >= at {
                self.rescue_cancel = None;
                if p.status == step && self.step_frame >= 2 {

                    if let Some(w) = self.early_watch.filter(|w| w.want == kind) {
                        self.early.record(w.m, w.fi, None, false, w.want, p.status, frame);
                        self.early_watch = None;
                    }
                    self.rescue_req = Some(rescue::cancel_target(kind));
                    self.rescued += 1;
                    if self.rescue_logged < 20 {
                        self.rescue_logged += 1;
                        crate::log!("[kazuyabot] f{} annulation rattrapée : crouch dash -> {} demandé directement au jeu (il glissait, frame {} du crouch dash)",
                                    frame, OUTCOME_NAMES[kind_idx(kind)], self.step_frame);
                    }
                }
            }
        }
    }

    pub fn cdc_use(&self) -> (u32, u8, u32, u8) {
        match (self.in_bench, self.cdc.found) {
            (false, Some(c)) => { let (_, w, s, d, p) = cell_parts(c); (w, s, d, p) }
            _ => (self.cdc.wait, self.cdc.soft, self.cdc.dash, self.cdc.pat),
        }
    }
    pub fn halt_model(&self) -> plan::Halt {
        let (sm, sf, sr) = self.early.best(EarlyKind::Stand, false);
        let (cm, cf, cr) = self.early.best(EarlyKind::Crouch, false);
        plan::Halt { stand_at: EARLY_AT[sf], stand_rel: sr, stand_m: sm, crouch_at: EARLY_AT[cf], crouch_rel: cr, crouch_m: cm,
                     stand_n: early_neutral(sm), crouch_n: early_neutral(cm), cdc_down: CdcLearn::inf_with(self.cdc_use().1, 0).3, inf: { let (_, so, da, _) = self.cdc_use(); Some(CdcLearn::inf_with(so, da)) } }
    }

    pub fn landing_keeps(&self) -> bool { self.land_kept + 1 >= self.land_cut }

    pub fn dx(&self, id: K) -> f32 {
        self.learned_dx.iter().find(|(m, _, n)| *m == id && *n >= 3).map(|(_, d, _)| *d).unwrap_or(data::get(id).dx)
    }

    pub fn reset_stock(&mut self) { self.rage_spent = false; self.rage_meter = 0.0; self.stale = Stale::default(); }

    pub fn observe(&mut self, now: &crate::game_state::Frame, flags: Flags) {
        let p = &now.me;
        let o = &now.opponent;
        let frame = now.frame_count;
        self.save_flush(frame, !o.in_hitstun() && !o.frozen && !o.in_hitlag && !p.in_hitstun());
        if self.prev_me_status == *FIGHTER_DEMON_STATUS_KIND_THROW_COMMAND && p.status != *FIGHTER_DEMON_STATUS_KIND_THROW_COMMAND { self.gates_done_at = frame; }
        self.prev_me_status = p.status;

        {
            let special = [*FIGHTER_STATUS_KIND_SPECIAL_N, *FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_HI, *FIGHTER_STATUS_KIND_SPECIAL_LW].contains(&o.status) || play::own_special(o.status);
            if !special || o.in_hitstun() { self.opp_special = (0, false); }
            else {
                let fresh = self.opp_special.0 == 0 || frame > self.opp_special.0 + 2;
                let mut out = if fresh { false } else { self.opp_special.1 };
                if let Some(m) = crate::brain::movedb::lookup(crate::brain::movedb::moves_of(&self.opp_name), o.motion) {
                    if o.motion_frame >= m.first as f32 { out = true; }
                }
                self.opp_special = (frame, out);
            }
        }
        self.opp_pct_now = o.percent;

        self.opp_pct_eff = o.percent;

        {

            self.net_memory(self.lat.measured() && self.lat_extra() >= 2, frame);

            let on = !cfg!(test) && play::NET_RULES && self.lat.measured() && self.lat_extra() >= 2;
            if on != cmd::ONLINE.load(std::sync::atomic::Ordering::Relaxed) {
                cmd::ONLINE.store(on, std::sync::atomic::Ordering::Relaxed);
                crate::log!("[kazuyabot] f{} {}", frame, if on { "EN LIGNE (délai des inputs de 3 frames et plus) : commandes aux directions tenues 2 frames, bouclier levé d'avance à sa portée, marges plus larges" } else { "hors ligne : inputs habituels" });
            }
        }

        if let Some(at) = self.nair_spike_at {
            if frame > at + 30 { self.nair_spike_at = None; }
            else if frame > at && !o.in_hitlag && !o.frozen {
                let sp = if o.speed_y < -0.4 || (o.grounded && o.speed_y <= 0.1) { Some(true) } else if o.speed_y > 0.4 { Some(false) } else { None };
                if let Some(sp) = sp {
                    self.last_spike = Some((frame, sp));
                    self.nair_spike_at = None;
                    crate::log!("[kazuyabot] f{} nair : {} (sa vitesse {:+.2} à la sortie du hitlag)", frame, if sp { "SPIKE (pointe du pied)" } else { "PAS de spike (poing, vers le haut)" }, o.speed_y);
                }
            }
        }

        if let Some((at, di)) = self.ferps_try {
            let nair_fist = self.last_spike.map_or(false, |(f, sp)| f > at && !sp);
            let follow = self.last_hit_at > at + 30 && self.last_hit_mv.map_or(false, |m| m != K::Nair);
            let verdict = if nair_fist { Some((false, "le nair l'a touché sans le plaquer (poing) : éjecté")) }
                          else if follow { Some((true, "la suite l'a touché")) }
                          else if frame > at + 150 { Some((false, "rien ne l'a touché ensuite")) } else { None };
            if let Some((ok, why)) = verdict {
                self.ferps_try = None;
                let b = [40u32, 60, 80, 100].iter().copied().min_by_key(|x| ((*x as f32 - self.opp_pct_now).abs() * 10.0) as i32).unwrap_or(60);
                self.ferps_note(self.stage_id, 10000 + b, di, ok);
                let (t, h) = self.ferps_get(self.stage_id, 10000 + b, di);
                crate::log!("[kazuyabot] f{} Ferps en match : {} ({}) | sur cette map à ce % et cette DI : {} réussies / {} tentées", frame, if ok { "RÉUSSIE" } else { "RATÉE" }, why, h, t);
            }
        }

        if let Some((at, v)) = self.nair_ab_pending {
            let spiked = self.last_spike.filter(|(f, _)| *f > at).map(|(_, s)| s);
            if spiked.is_some() || frame > at + 110 {
                self.nair_ab_pending = None;
                let ok = self.nair_hit_at > at && spiked == Some(true);
                let r = &mut self.nair_ab[v as usize & 1];
                if r.1 >= 40 { r.0 = (r.0 as f32 * 39.0 / 40.0).round() as u32; r.1 = 39; }
                r.1 += 1; if ok { r.0 += 1; }
                crate::log!("[kazuyabot] f{} nair après l'EWGF ({}) : {} | timing fixe {}/{}, boucle fermée {}/{}", frame, if v == 1 { "boucle fermée" } else { "timing fixe" },
                            if ok { "SPIKE" } else if self.nair_hit_at > at { "touché sans spike" } else { "raté" }, self.nair_ab[0].0, self.nair_ab[0].1, self.nair_ab[1].0, self.nair_ab[1].1);
                self.save();
            }
        }

        if let Some((at, cat, offs)) = self.aim_pending {

            let spiked = self.last_spike.filter(|(f, _)| *f > at).map(|(_, s)| s);
            let ok = self.nair_hit_at > at && spiked == Some(true);

            let on_plat = (!ok && self.nair_hit_at <= at && o.grounded && o.pos_y > p.pos_y + 10.0)
                || (self.ferps_skip_at > 0 && at >= self.ferps_skip_at && at <= self.ferps_skip_at + 90);
            if on_plat && (spiked.is_some() || frame > at + 75) {
                self.aim_pending = None;
                crate::log!("[kazuyabot] f{} nair après un EWGF qui l'envoyait sur une plateforme (c'était une Ferps) : pas compté dans la distance du nair", frame);
            } else if spiked.is_some() || frame > at + 75 {
                self.aim_pending = None;
                if (1..=3).contains(&self.di_seen) {
                    let di = if self.di_seen == 3 && self.di_strong { 4 } else { self.di_seen };
                    let off = offs[di as usize - 1];
                    self.aim_note(cat, di, off, ok);
                    crate::log!("[kazuyabot] f{} nair ({}, DI {}) à distance {:.0} : {} | appris pour ce cas : {}", frame, cat_name(cat), di_name(di),
                                AIM_OFFS[off as usize], if ok { "SPIKE" } else if self.nair_hit_at > at { "touché SANS spike (poing, vers le haut) : raté" } else { "raté" }, self.aim_table(cat, di));
                    self.save();
                }
            }
        }
        if crate::input::bot_in_control() { self.lat.observe(p.stick_x, p.stick_y, frame); }
        self.crouch_frames = if [*FIGHTER_STATUS_KIND_SQUAT, *FIGHTER_STATUS_KIND_SQUAT_WAIT].contains(&p.status) { self.crouch_frames + 1 } else { 0 };
        self.ctx = cmd::ctx_of(p);
        self.jump.observe(p, frame);
        self.opp_low_h = self.low_states.iter().filter(|l| l.1 == o.status && l.0 == self.opp_name).map(|l| l.2).fold(f32::MAX, f32::min);
        if flags.cmd_lr != 0.0 { self.cmd_lr = flags.cmd_lr; }
        self.flags = flags;

        if self.prev_opp_invuln && !o.invuln && o.motion == self.prev_opp_motion && o.motion_frame > 0.5 {
            match self.invuln_end.iter_mut().find(|e| e.0 == o.motion) {
                Some(e) => { e.1 = e.1.min(o.motion_frame); }
                None => if self.invuln_end.len() < 256 { self.invuln_end.push((o.motion, o.motion_frame)); },
            }
        }
        self.prev_opp_invuln = o.invuln;
        self.prev_opp_motion = o.motion;

        if o.status == *FIGHTER_STATUS_KIND_CLIFF_ESCAPE { if self.ledge_roll_from.is_none() { self.ledge_roll_from = Some(0); } }
        else if self.ledge_roll_from.take().is_some() && o.grounded {
            let d = (o.pos_x - self.stage_edges.0).abs().min((o.pos_x - self.stage_edges.1).abs());
            if d > 5.0 && d < 60.0 {
                self.ledge_roll_d = if self.ledge_roll_d > 5.0 { self.ledge_roll_d * 0.6 + d * 0.4 } else { d };
                crate::log!("[kazuyabot] roll du rebord mesuré : il finit à {:.0} du bord (ledgetrap à {:.0}-{:.0})", d, self.ledge_roll_d + 2.0, self.ledge_roll_d + 6.0);
            }
        }

        let rolling = [*FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_DOWN_STAND_FB, *FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B].contains(&o.status);
        match self.tech_track {
            Some((m, x0, f)) if !(rolling && o.motion == m) => {
                let d = (o.pos_x - x0) * f;
                if d.abs() > 3.0 && d.abs() < 60.0 {

                    let d = d.abs();
                    match self.tech_dx.iter_mut().find(|e| e.0 == m) { Some(e) => e.1 = e.1 * 0.5 + d * 0.5, None => self.tech_dx.push((m, d)) }
                    crate::log!("[kazuyabot] roll de tech / relevé mesuré : {:+.1} (dans le sens où il regardait)", d);
                }
                self.tech_track = None;
            }
            None if rolling => self.tech_track = Some((o.motion, o.pos_x, o.facing)),
            _ => {}
        }

        if let Some(mut fw) = self.foot_watch {
            let tread = [*FIGHTER_STATUS_KIND_TREAD_DAMAGE, *FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR, *FIGHTER_STATUS_KIND_TREAD_DAMAGE_RV, *FIGHTER_STATUS_KIND_TREAD_FALL].contains(&o.status)
                || p.status == *FIGHTER_STATUS_KIND_TREAD_JUMP;
            if tread { fw.seen = true; }
            if fw.gap.is_none() && frame >= fw.at { fw.gap = Some(p.pos_y - (o.pos_y + self.opp_size.1 * 0.8)); }
            if frame >= fw.at + 6 {
                let gap = fw.gap.unwrap_or(0.0);
                if fw.seen { self.foot.ok += 1; self.foot.gap_sum += gap; } else { self.foot.miss += 1; }
                crate::log!("[kazuyabot] f{} footstool {} (écart pieds / tête {:+.1} ; réussis {}, ratés {}, hauteur visée {:+.1})",
                            frame, if fw.seen { "RÉUSSI" } else { "raté" }, gap, self.foot.ok, self.foot.miss, self.foot.dy());
                self.foot_watch = None;
            } else { self.foot_watch = Some(fw); }
        }
        self.observe_cd(p, frame, flags);

        let mv = current_move(p);
        let same = mv.is_some() && mv == self.clock.map(|c| c.0);
        if !same || p.motion_frame + 0.5 < self.clock_motion { self.clock = mv.map(|m| (m, frame, 0)); }
        if let Some(c) = self.clock.as_mut() { if p.in_hitlag { c.2 += 1; } }
        self.clock_motion = p.motion_frame;

        if p.percent + 1.0 < self.prev_pct { self.reset_stock(); }
        if self.rage && p.percent > self.prev_pct { self.rage_meter += (p.percent - self.prev_pct) * 17.6; }

        if p.percent > self.prev_pct + 0.3 && o.motion != 0 {
            if let Some((ma, fa)) = self.took_last {
                let gap = frame.saturating_sub(fa);
                if ma != o.motion && (8..=50).contains(&gap) && !self.opp_name.is_empty() {
                    let name = self.opp_name.clone();
                    match self.hit_chains.iter_mut().find(|x| x.0 == name && x.1 == ma) {
                        Some(x) => { x.2 = x.2.min(gap as u32); x.3 += 1; }
                        None => {
                            if self.hit_chains.len() < 200 { self.hit_chains.push((name, ma, gap as u32, 1)); }
                            crate::log!("[kazuyabot] f{} coup en deux temps appris : après son coup 0x{:x}, le suivant (0x{:x}) arrive {} frames plus tard : la prochaine fois, esquive en l'air entre les deux", frame, ma, o.motion, gap);
                        }
                    }
                    SAVE_DUE.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            self.took_last = Some((o.motion, frame));
        }
        if p.percent > self.prev_pct + 0.3 && self.hits_logged < 150 {
            let near = self.projectiles.iter().filter(|q| q.owner == self.opp_object)
                .map(|q| (*q, ((q.x - p.pos_x).powi(2) + (q.y - p.pos_y - 9.0).powi(2)).sqrt()))
                .filter(|(_, d)| *d < 18.0)
                .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            if let Some((q, d)) = near {
                self.hits_logged += 1;
                let seen = match self.proj_last { Some((id, f, what)) if id == q.id && frame <= f + 60 => format!("décision : {} (f{})", what, f), _ => "jamais vu comme une menace".to_string() };
                crate::log!("[kazuyabot] f{} touché par son PROJECTILE (type {}, hitbox {}, vitesse {:+.1},{:+.1}, à {:.0}) pendant {} | {}",
                            frame, q.kind, if q.hitbox { "vue" } else { "pas vue" }, q.vx, q.vy, d, cmd::status_name(p.status), seen);
            } else {

                self.hits_logged += 1;
                crate::log!("[kazuyabot] f{} TOUCHÉ par son coup 0x{:x} (frame {:.0}, +{:.1} %) à {:.0},{:+.0} pendant {} | dernière décision : {}",
                            frame, o.motion, o.motion_frame, p.percent - self.prev_pct, o.pos_x - p.pos_x, o.pos_y - p.pos_y,
                            cmd::status_name(self.prev_status), self.last_reason.unwrap_or("?"));
            }
        }
        self.prev_pct = p.percent;
        if [*FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE, *FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_GROUND, *FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_CATCH].contains(&p.status) && !self.rage_spent {
            self.rage_spent = true;
            crate::log!("[kazuyabot] f{} RAGE DRIVE lancée à {:.0} % (lui)", frame, o.percent);
        }
        if self.rage && self.rage_meter >= 650.0 && !self.rage_spent {
            self.rage_spent = true;
            crate::log!("[kazuyabot] f{} Rage perdue : jauge {:.0} / 650 (dégâts reçus en Rage, grabs ratés)", frame, self.rage_meter);
        }
        let rage_now = p.percent >= 100.0 && !self.rage_spent;
        if rage_now != self.rage {
            crate::log!("[kazuyabot] f{} Rage {} ({:.0} %, drapeau du jeu : {})", frame, if rage_now { "ACTIVE : grab = Rage Drive, dégâts x1.1" } else { "terminée" }, p.percent, flags.rage);
        }
        self.rage = rage_now;
        self.wings_ok = !flags.no_air_hi;
        self.fist_ok = !flags.no_air_s;
        if o.at_ledge { self.last_ledge_seen = frame; }
        if p.grounded || p.at_ledge || p.in_hitstun() { self.my_airdodge_used = false; self.dj_at = None; }
        else if p.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR { self.my_airdodge_used = true; }

        if o.grounded || o.at_ledge || o.in_hitstun() { self.opp_used_upb = false; self.opp_used_airdodge = false; }
        else {
            if o.status == *FIGHTER_STATUS_KIND_SPECIAL_HI || o.status == *FIGHTER_STATUS_KIND_FALL_SPECIAL { self.opp_used_upb = true; }
            if o.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR || o.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE { self.opp_used_airdodge = true; }
        }

        if let Some((m, at)) = self.wave_watch {
            let in_cd = p.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
            if in_cd || frame >= at || p.in_hitstun() {
                self.wave_watch = None;
                if !p.in_hitstun() {
                    self.wave.record(m, in_cd);
                    if self.wave_logged < 12 || !in_cd {
                        self.wave_logged += 1;
                        crate::log!("[kazuyabot] f{} wavedash : crouch dash relancé depuis le dash ({}) : {} ({} réussis / {} ratés){}", frame, WaveLearn::NAMES[m.min(1)],
                                    if in_cd { "parti".to_string() } else { format!("RATÉ : sorti {}", cmd::status_name(p.status)) }, self.wave.ok[m.min(1)], self.wave.fail[m.min(1)],
                                    if !self.wave.usable() { " -> wavedash abandonné (crouch dashs complets rechaînés)" } else { "" });
                    }
                }
            }
        }

        if o.grounded || !o.in_hitstun() || o.in_hitlag { self.fly_on = false; }
        else {
            let r = if o.speed_up > 1.01 && o.speed_up < 8.0 { o.speed_up } else { 1.0 };

            let m = if r > 1.0 { let x = r * 0.905; if x < 1.2 { 1.0 } else { x } } else { 1.0 };
            if !self.fly_on || o.hitstun_left > self.prev_hs + 1.0 {

                self.fly_on = true;

                self.fly_s = if r > 1.0 { 0.0 } else { 1.0 };
                self.fly_vert = crate::brain::physics::is_vertical(o.speed_x, o.speed_y);
                self.fly_tumble = r > 1.0;
            } else {
                self.fly_s += if m > 1.0 { m * crate::brain::physics::SPEED_UP_TICK } else { 1.0 };
            }
        }

        if o.in_hitstun() && (self.prev_hs <= 0.0 || o.hitstun_left > self.prev_hs + 1.0) { self.hs_start = frame; }
        self.prev_hs = o.hitstun_left;

        if crate::input::bot_in_control() && !self.in_bench { self.rew_tick(p, o, frame); }

        if o.percent > self.prev_opp_pct + 0.5 {
            if let Some(id) = current_move(p) {
                self.stale.push(id);

                let chain = self.chain_active.filter(|(cm, at, _)| data::chain_base(*cm) == id && frame <= *at + data::get(*cm).faf as u64 + 30);
                let counted = chain.map_or(false, |c| c.2);
                if !counted {
                    if self.combo_hist.len() >= 8 { self.combo_hist.remove(0); }
                    self.combo_hist.push(chain.map_or(id, |c| c.0));
                    if id == K::Nair { self.nair_hit_at = frame; self.nair_spike_at = Some(frame); }
                    self.last_hit_at = frame;
                    self.last_hit_mv = Some(chain.map_or(id, |c| c.0));

                    self.last_hit_oy = o.pos_y - p.pos_y;
                }
                if chain.is_some() { if let Some(c) = self.chain_active.as_mut() { c.2 = true; } }

                if self.traj.is_none() && crate::input::bot_in_control() {
                    self.traj = Some(TrajWatch { mv: id, hit: frame, pct: o.percent, grounded: o.grounded, release: None, pts: Vec::new(), last: (o.pos_x, o.pos_y),
                                                 ratios: Vec::new(), prev_kin: 0.0, mags: Vec::new(), esc0: -1, esc_free: None, inv: o.invalid_para });
                }

                let immune = self.prev_invalid_para > 1 && self.prev_invalid_para < 300;
                if id == K::Ewgf && immune {
                    crate::log!("[kazuyabot] f{} EWGF sans paralysie (le jeu la bloque encore {} frames)", frame, self.prev_invalid_para);
                }
                if id == K::Ewgf && self.para_watch.is_none() && !immune {
                    self.para_watch = Some(ParaWatch { hit: frame, release: None, act: None, y0: o.pos_y - p.pos_y, dy12: None,
                                                       grounded: o.grounded, facing: p.facing, planned: false,
                                                       prev_oy: o.pos_y, rise: 0, rise_from: frame });
                }
                if id == K::CrouchJab {
                    self.cj_hits += 1;
                    self.loop_hits += 1;
                    if self.loop_hits > self.loop_best && self.loop_hits >= 4 {
                        self.loop_best = self.loop_hits;
                        crate::log!("[kazuyabot] f{} infini crouch jab : {} coups ({:.0} %)", frame, self.loop_hits, o.percent);
                    }
                } else if self.loop_hits > 0 && id != K::CrouchJab {
                    if self.loop_hits >= 3 { crate::log!("[kazuyabot] f{} infini crouch jab terminé par {} après {} coups ({:.0} %)", frame, data::get(id).name, self.loop_hits, o.percent); }
                    self.loop_hits = 0;
                }
            }
        }
        if p.status != *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2 { self.cj_hits = 0; }
        self.observe_para(p, o, frame);
        self.observe_traj(o, frame);

        if let Some((px, py, pvx, pvy)) = self.opp_prev {
            self.opp_disp = (o.pos_x - px, o.pos_y - py);
            let kin = (pvx * pvx + pvy * pvy).sqrt();
            let d = (self.opp_disp.0.powi(2) + self.opp_disp.1.powi(2)).sqrt();
            self.opp_ratio_prev = self.opp_ratio;
            self.opp_ratio = if !o.grounded && o.in_hitstun() && !o.in_hitlag && kin > 0.4 && d < 20.0 { (d / kin).clamp(0.5, 6.0) } else { 1.0 };
        }

        self.opp_ay = self.opp_prev.map_or(0.0, |pv| o.speed_y - pv.3);
        self.opp_prev = Some((o.pos_x, o.pos_y, o.speed_x, o.speed_y));
        self.observe_dj(p, frame);

        self.smash_ok = o.is_shield_broken() || ((o.in_hitstun() || o.in_hitlag) && !self.combo_hist.is_empty()) || self.para_watch.is_some();

        let free = !o.in_hitstun() && o.lag_left == 0 && !o.frozen && !o.is_lying() && !o.is_held()
            && !o.in_hitlag && self.paralysis_elapsed(frame).is_none();
        self.opp_free_frames = if free { self.opp_free_frames + 1 } else { 0 };
        if self.opp_free_frames >= 8 {
            if self.loop_hits >= 3 { crate::log!("[kazuyabot] f{} infini crouch jab cassé après {} coups ({:.0} %) : il a pu agir", frame, self.loop_hits, o.percent); }
            self.combo_hist.clear();
            self.loop_hits = 0;
        }

        let air_hs = !o.grounded && o.in_hitstun() && !o.is_tumbling() && o.hitstun_left > 4.0;
        if self.prev_opp_air_hs && o.grounded && self.land_check.is_none() { self.land_check = Some(frame + 2); }
        if let Some(at) = self.land_check {
            if frame >= at {
                self.land_check = None;
                let before = self.landing_keeps();
                if o.in_hitstun() { self.land_kept += 1; } else { self.land_cut += 1; }
                if before != self.landing_keeps() || self.land_kept + self.land_cut == 1 {
                    crate::log!("[kazuyabot] règle observée : atterrir pendant un hitstun sans tumble {} le hitstun ({} gardé / {} coupé)",
                                if self.landing_keeps() { "garde" } else { "coupe" }, self.land_kept, self.land_cut);
                }
            }
        }
        self.prev_opp_air_hs = air_hs;

        if self.cdc_watch.is_some() && p.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP { self.cdc_cd_seen = true; }
        if let Some(at) = self.cdc_watch {
            if frame >= at + 3 {
                self.cdc_watch = None;

                let cj = p.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2;
                if self.cdc_from_cj && self.cdc_cd_seen { self.cdc.cd_ok += 1; }
                if cj {
                    self.cdc.ok += 1;
                    if self.cdc.ok == 1 || self.cdc.ok % 10 == 0 {
                        crate::log!("[kazuyabot] f{} CDC -> crouch jab : marche ({} frame(s) accroupi après l'annulation{})", frame, self.cdc.wait,
                                    if self.cdc_from_cj { format!(", crouch dash parti à la frame {} du crouch jab", 16 + self.cdc.from_cj) } else { String::new() });
                    }
                } else if self.cdc.pairs {

                    self.cdc.fail += 1;
                } else if self.cdc_from_cj && !self.cdc_cd_seen && self.cdc.cd_ok == 0 && self.cdc.from_cj < 11 {

                    self.cdc.fail += 1;
                    let old = self.cdc.from_cj;
                    self.cdc.from_cj = (self.cdc.from_cj + 2).min(11);
                    crate::log!("[kazuyabot] f{} infini : le crouch dash ne part pas à la frame {} du crouch jab (sorti : {}) -> essai frame {}", frame, 16 + old,
                                cmd::status_name(p.status), 16 + self.cdc.from_cj);
                } else {
                    self.cdc.fail += 1;
                    let old = self.cdc.wait;
                    let what = self.cdc.adapt(p.status);
                    crate::log!("[kazuyabot] f{} CDC -> crouch jab raté (sorti : {}) -> {} (attente accroupie {} -> {}, bas {})", frame, cmd::status_name(p.status), what, old, self.cdc.wait, self.cdc.down());
                }
                self.cdc_cd_seen = false;
            }
        }
        if o.percent < self.prev_opp_pct - 1.0 { self.stale = Stale::default(); }

        let wings = [*FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_RISE, *FIGHTER_STATUS_KIND_SPECIAL_HI, *FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_FALL].contains(&p.status);
        if !wings { self.wings_start = None; self.wings_measured = false; }
        else if self.wings_start.is_none() && !self.wings_measured { self.wings_start = Some(p.pos_y); }
        if let Some(y0) = self.wings_start {
            if p.speed_y <= 0.0 && p.pos_y > y0 + 5.0 && !p.grounded {
                let rise = p.pos_y - y0;
                self.wings_samples += 1;
                let k = 1.0 / (self.wings_samples.min(10) as f32);
                self.wings_rise += k * (rise - self.wings_rise);
                crate::log!("[kazuyabot] devil wings : {:.0} unités de montée (moyenne {:.0})", rise, self.wings_rise);
                self.wings_start = None;
                self.wings_measured = true;
            }
        }
        self.observe_reflect(p, frame);

        if let Some((d, until, pct)) = self.spike_watch {
            if frame > until || p.in_hitstun() { self.spike_watch = None; }
            else if !o.in_hitlag && !o.frozen {

                self.spike_watch = Some((d, until.min(frame + 4), pct));
                let spiked = if o.speed_y < -0.4 || (o.grounded && o.speed_y <= 0.1) { Some(true) } else if o.speed_y > 0.4 { Some(false) } else { None };
                if let Some(sp) = spiked {
                    self.last_spike = Some((frame, sp));
                    let before = self.spike_margin_now();
                    self.spike.note(d, sp);

                    if (1..=3).contains(&self.di_seen) { self.spike_di[self.di_seen as usize - 1].note(d, sp); }
                    let after = self.spike_margin_now();
                    crate::log!("[kazuyabot] f{} nair à {:.0} % : {} | recouvrement prévu du poing {:.1} | spikes par recouvrement : {}{}",
                                frame, pct, if sp { "SPIKE (pointe du pied, vers le bas)" } else { "pas de spike (il part vers le haut)" }, d,
                                if (1..=3).contains(&self.di_seen) { format!("DI {} : {}", di_name(self.di_seen), self.spike_di[self.di_seen as usize - 1].summary()) } else { self.spike.summary() },
                                if (after - before).abs() > 0.01 { format!(" -> recouvrement visé {:.1} (avant {:.1})", after, before) } else { String::new() });
                    self.spike_watch = None;
                }
            }
        }

        if let Some(mut w) = self.watch {
            if frame == w.press_at { w.press_x = Some(p.pos_x); }
            if current_move(p).map_or(false, |m| m == w.mv || m == data::chain_base(w.mv)) { w.came_out = true; }

            if frame == w.hit_at + 1 && w.real.is_none() {
                let real = [p.pos_x, p.pos_y, o.pos_x, o.pos_y];
                w.real = Some(real);
                if let (Some(pr), true) = (w.pred, w.came_out) {
                    let st = &mut self.stats;
                    st.pred_n += 1;
                    let (mx, my, ox, oy) = ((real[0] - pr[0]).abs(), (real[1] - pr[1]).abs(), (real[2] - pr[2]).abs(), (real[3] - pr[3]).abs());
                    st.pred_me[0] += mx; st.pred_me[1] += my;
                    st.pred_opp[0] += ox; st.pred_opp[1] += oy;
                    if mx > PRED_FAR || my > PRED_FAR { st.pred_me_far += 1; }
                    if ox > PRED_FAR || oy > PRED_FAR { st.pred_opp_far += 1; }

                    if data::get(w.mv).kind == data::Kind::Air && !p.grounded {
                        let e = ((real[2] - real[0]) - (pr[2] - pr[0])) * w.facing;
                        if e.abs() < 25.0 {
                            self.air_gap = self.air_gap * 0.7 + e * 0.3;
                            crate::log!("[kazuyabot] f{} {} : écart horizontal réel - prévu {:+.1} -> correction de portée des aerials {:+.1}", frame, data::get(w.mv).name, e, -self.air_gap.clamp(0.0, 10.0) * 0.8);
                        }
                    }
                }
            }
            let startup = data::get(w.mv).startup as u64;
            if !w.measured && frame == w.press_at + startup.saturating_sub(1) {
                if let Some(x0) = w.press_x {
                    if !p.in_hitstun() && p.grounded && data::get(w.mv).kind == data::Kind::Ground {
                        let d = (p.pos_x - x0) * w.facing;
                        self.learn_dx(w.mv, d);
                    }
                }
                w.measured = true;
            }

            let caught = matches!(w.mv, K::Grab | K::HeavensDoor | K::RageDrive) && (o.is_held() || p.is_grabbing()
                || o.status == *FIGHTER_STATUS_KIND_THROWN || o.status == *FIGHTER_STATUS_KIND_DEMON_DIVED
                || [*FIGHTER_STATUS_KIND_THROW, *FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_CATCH, *FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_GROUND].contains(&p.status));
            let loop_cj = self.loop_watch && w.mv == K::CrouchJab;
            if o.percent > w.opp_pct + 0.3 || caught {
                self.stats.planned_hit += 1;

                let dt = frame as i64 - (w.hit_at as i64 + 1);
                self.stats.contact_dt[(dt + 3).clamp(0, 6) as usize] += 1;

                if self.lat.measured() { self.delay_fix = 0; }
                else if dt >= 2 && self.delay_fix < 8 {
                    self.delay_fix += 1;
                    self.delay_fix_at = frame;
                    crate::log!("[kazuyabot] f{} contact {} frames en retard : délai caché (en ligne ?) +{} frame(s)", frame, dt, self.delay_fix);
                } else if dt <= -2 && self.delay_fix > 0 {
                    self.delay_fix -= 1;
                    self.delay_fix_at = frame;
                    crate::log!("[kazuyabot] f{} contact {} frames en avance : délai caché ramené à +{} frame(s)", frame, -dt, self.delay_fix);
                }
                let n: u32 = self.stats.contact_dt.iter().sum();
                if n <= 12 && dt != 0 {
                    crate::log!("[kazuyabot] f{} {} : contact {} frame(s) {} que prévu", frame, data::get(w.mv).name, dt.abs(), if dt < 0 { "plus tôt" } else { "plus tard" });
                }
                if loop_cj { self.loops.tries += 1; self.loops.links += 1; self.loop_watch = false; }
                if w.mv == K::Nair { if let Some(d) = w.sweet_d { self.spike_watch = Some((d, frame + 40, o.percent)); } }
                if caught && matches!(w.mv, K::HeavensDoor) { crate::log!("[kazuyabot] f{} heaven's door : il est attrapé ({:.0} %)", frame, o.percent); }
                if let Some(pv) = w.prev { self.learn_link(pv, w.mv, true, frame); }
                self.watch = None;
            } else if frame > w.hit_at + 3 {
                if loop_cj {
                    self.loops.tries += 1;
                    self.loop_watch = false;
                    crate::log!("[kazuyabot] f{} infini crouch jab : le crouch jab suivant a raté (lien {:.0} % sur {} essais)", frame, self.loops.link() * 100.0, self.loops.tries);
                }

                let shield = o.in_shield || o.shield_stun;
                let rx = (o.pos_x - p.pos_x) * w.facing;
                let ry = o.pos_y - p.pos_y;

                if let Some(pv) = w.prev { if w.came_out && !p.in_hitstun() { self.learn_link(pv, w.mv, false, frame); } }
                if shield {
                    crate::log!("[kazuyabot] f{} {} sur son bouclier", frame, data::get(w.mv).name);
                    self.on_shield_at = frame;
                    SHIELD_HIT_AT.store(frame, std::sync::atomic::Ordering::Relaxed);
                } else if p.in_hitstun() {
                    crate::log!("[kazuyabot] f{} {} interrompu : le bot a été touché avant", frame, data::get(w.mv).name);
                } else {
                    self.stats.whiffs += 1;
                    let m = data::get(w.mv);

                    let cmp = match (w.pred, w.real) {
                        (Some(a), Some(b)) => format!(" | au contact, prévu : Kazuya x{:.1} y{:.1}, lui x{:.1} y{:.1} ; réel : Kazuya x{:.1} y{:.1}, lui x{:.1} y{:.1} -> écart Kazuya {:+.1} / {:+.1}, lui {:+.1} / {:+.1}",
                                                      a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3], b[0] - a[0], b[1] - a[1], b[2] - a[2], b[3] - a[3]),
                        _ => String::new(),
                    };
                    crate::log!("[kazuyabot] f{} COUP DANS LE VIDE : {} (il était à x{:+.0} y{:+.0} de Kazuya, {}{}) | Kazuya x{:.0} y{:.0} {} : {}{}{}",
                                frame, m.name, rx, ry, cmd::status_name(o.status), if o.invuln { ", INTANGIBLE" } else { "" },
                                p.pos_x, p.pos_y, if p.grounded { "au sol" } else { "en l'air" }, cmd::status_name(p.status),
                                if w.came_out { "" } else { " (le coup prévu n'est PAS sorti)" }, cmp);

                    let (ow, _) = self.opp_size;
                    let in_x = rx >= m.reach.x0 - ow / 2.0 + 1.0 && rx <= m.reach.x1 + ow / 2.0 - 2.5;

                    let squats = [*FIGHTER_STATUS_KIND_SQUAT, *FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_STATUS_KIND_SQUAT_F, *FIGHTER_STATUS_KIND_SQUAT_B];
                    let squat = squats.contains(&o.status);

                    if w.came_out && !o.in_hitstun() && frame > self.last_hit_at + 90 && m.kind == data::Kind::Ground && m.reach.y0 >= 4.0 && o.grounded && p.grounded && ry.abs() < 3.0 && in_x && !o.invuln
                        && o.speed_x.abs() < if squat { 1.5 } else { 0.3 } && !o.is_lying() && !self.opp_name.is_empty() {
                        let h = m.reach.y0 - 0.5;
                        let name = self.opp_name.clone();
                        let states: Vec<i32> = if squat { squats.to_vec() } else { vec![o.status] };
                        for st in states {
                            match self.low_states.iter_mut().find(|l| l.0 == name && l.1 == st) {
                                Some(l) => l.2 = l.2.min(h),
                                None => {
                                    self.low_states.push((name.clone(), st, h));
                                    crate::log!("[kazuyabot] f{} appris : {} pendant « {} » est plus bas que {:.1} : {} passe au-dessus, les coups hauts ne sont plus tentés là",
                                                frame, name, cmd::status_name(st), h, m.name);
                                }
                            }
                        }
                        while self.low_states.len() > 200 { self.low_states.remove(0); }
                    }
                }

                if self.rage && matches!(w.mv, K::Grab | K::HeavensDoor | K::RageDrive) { self.rage_meter += 110.0; }
                self.watch = None;
            } else { self.watch = Some(w); }
        }
        self.prev_opp_pct = o.percent;
        self.prev_status = p.status;
        self.prev_invalid_para = o.invalid_para;
        self.opp_mag_prev = o.speed_up;
    }

    fn observe_para(&mut self, p: &FighterSnapshot, o: &FighterSnapshot, frame: u64) {
        let Some(mut w) = self.para_watch else { return };
        if frame > w.hit + 120 || p.in_hitstun() { self.para_watch = None; return; }

        if w.release.is_none() {
            if o.pos_y - w.prev_oy <= 0.8 { self.di_x0 = o.pos_x; }
            if frame <= w.hit + 1 { self.di_seen = 0; crate::brain::phases::DI_NOW.store(0, std::sync::atomic::Ordering::Relaxed); }
        }
        let rise_start = w.release.or(if w.rise >= 1 { Some(w.rise_from) } else { None });
        if let Some(r) = rise_start {
            let n = frame.saturating_sub(r) + 1;

            if n >= 4 && frame <= r + 40 {
                let rate = (o.pos_x - self.di_x0) * w.facing.signum() / n as f32;
                let d = if rate > 0.3 { 3 } else if rate < -0.2 { 2 } else { 1 };
                self.di_strong = d == 3 && rate > 1.2;
                if d != self.di_seen {
                    crate::log!("[kazuyabot] f{} DI {} : {} ({:+.2} par frame vers l'extérieur, {} f après sa sortie)", frame,
                                if self.di_seen == 0 { "lue à la sortie de l'EWGF" } else { "changée" }, di_name(d), rate, n);
                    self.di_seen = d;
                }
                crate::brain::phases::DI_NOW.store(if self.di_strong { 4 } else { d }, std::sync::atomic::Ordering::Relaxed);
            }
        }
        if frame > w.hit {

            if w.release.is_none() {
                if o.pos_y - w.prev_oy > 0.8 { if w.rise == 0 { w.rise_from = frame; } w.rise += 1; } else { w.rise = 0; }
                if w.rise >= 2 { w.release = Some(w.rise_from); self.last_release = Some(w.rise_from); }

                else if o.can_act && frame > w.hit + 3 { self.para_watch = None; return; }
            }
            w.prev_oy = o.pos_y;
            if w.act.is_none() && !p.in_hitlag && (p.can_act || current_move(p) != Some(K::Ewgf)) { w.act = Some(frame); }
        }
        if let Some(a) = w.act { if w.dy12.is_none() && frame >= a + 12 { w.dy12 = Some(o.pos_y - p.pos_y); } }
        if let (Some(r), Some(a), Some(dy)) = (w.release, w.act, w.dy12) {
            let (rel, act) = ((r - w.hit) as u32, (a - w.hit) as u32);

            if (4..=90).contains(&rel) { self.para.add(rel, act); self.para_pct.push((self.opp_pct_eff, rel, act)); if self.para_pct.len() > 300 { self.para_pct.remove(0); } }
            {
                let at = self.para_learned_at(self.opp_pct_eff).map_or("?".to_string(), |(r, a)| format!("{} / {}", r, a));
                crate::log!("[kazuyabot] f{} EWGF à {:.0} % : paralysie {} f, Kazuya libre après {} f (avance {:+} f), lui {:+.0} au-dessus 12 f plus tard (à ce % : {} ; tous % : {:.0} / {:.0} sur {})",
                            frame, o.percent, rel, act, rel as i32 - act as i32, dy, at, self.para.release, self.para.act, self.para.n);
            }
            self.para_watch = None;
            return;
        }
        self.para_watch = Some(w);
    }

    fn observe_traj(&mut self, o: &FighterSnapshot, frame: u64) {
        let Some(mut w) = self.traj.take() else { return };
        if frame > w.hit + 160 { return; }
        let step = ((o.pos_x - w.last.0).powi(2) + (o.pos_y - w.last.1).powi(2)).sqrt();
        let moved = step > 0.3;
        let rose = o.pos_y - w.last.1 > 0.5;
        w.last = (o.pos_x, o.pos_y);
        if w.release.is_some() && w.ratios.len() < 8 && w.prev_kin > 0.2 { w.ratios.push(step / w.prev_kin); }
        if w.release.is_some() && w.mags.len() < 8 { w.mags.push(o.speed_up); }
        if o.escape_lock >= 0 {
            if w.esc0 < 0 { w.esc0 = o.escape_lock; }
            if o.escape_lock == 0 && w.esc_free.is_none() { w.esc_free = Some(frame); }
        }
        w.prev_kin = (o.speed_x * o.speed_x + o.speed_y * o.speed_y).sqrt();
        if w.release.is_none() {
            if frame > w.hit && moved && !o.in_hitlag {

                if o.grounded && !rose { return; }
                w.release = Some((frame, o.pos_x, o.pos_y, o.speed_x, o.speed_y, o.hitstun_left));

                if o.hitstun_left >= 4.0 && data::get(w.mv).kind != data::Kind::Grab && self.calib_pending.len() < 16 {
                    self.calib_pending.push((w.mv, w.grounded, w.pct, o.hitstun_left));
                }
            } else { self.traj = Some(w); return; }
        }
        let (rf, rx, ry, vx, vy, hs) = w.release.unwrap();
        let k = frame - rf;
        if k % 4 == 0 { w.pts.push((o.pos_x - rx, o.pos_y - ry)); }
        let ended = o.grounded && k > 2 || !o.in_hitstun() && k > 6 || k >= 60;
        if ended || o.is_held() {
            if self.traj_logged >= 10 { return; }
            self.traj_logged += 1;
            let pts: Vec<String> = w.pts.iter().enumerate().map(|(i, (x, y))| format!("+{} ({:.0},{:.0})", i * 4, x, y)).collect();
            let rs: Vec<String> = w.ratios.iter().map(|r| format!("{:.2}", r)).collect();
            let ms: Vec<String> = w.mags.iter().map(|r| format!("{:.2}", r)).collect();
            let esc = match w.esc_free { Some(f) => format!("airdodge permis {} f après le contact", f - w.hit), None => "airdodge pas vu".into() };
            crate::log!("[kazuyabot] f{} trace éjection : {} à {:.0} % ({}) : repart {} f après le contact, vitesse lue ({:.2}, {:.2}), hitstun lu {:.0}, déplacement / vitesse [{}], accélération du jeu [{}], compteur airdodge {} -> {}, blocage paralysie {} | {} | fin : {} à +{} f",
                        frame, data::get(w.mv).name, w.pct, if w.grounded { "au sol" } else { "en l'air" }, rf - w.hit, vx, vy, hs, rs.join(" "), ms.join(" "),
                        w.esc0, esc, w.inv, pts.join(" "),
                        if o.grounded { "posé" } else if !o.in_hitstun() { "hitstun fini" } else { "60 f" }, k);
            return;
        }
        self.traj = Some(w);
    }

    fn observe_dj(&mut self, p: &FighterSnapshot, frame: u64) {
        let dj = *FIGHTER_STATUS_KIND_JUMP_AERIAL;
        if p.status == dj && self.prev_status != dj && !p.grounded && crate::input::bot_in_control() {
            self.dj_watch = Some(DjWatch { start: frame, y0: p.pos_y, ys: Vec::with_capacity(48), aerial_at: None, x0: p.pos_x, xs: Vec::with_capacity(48), side: p.stick_x });
        }
        let Some(mut w) = self.dj_watch.take() else { return };
        let k = frame.saturating_sub(w.start) as u32;
        let flying = [dj, *FIGHTER_STATUS_KIND_ATTACK_AIR, *FIGHTER_STATUS_KIND_FALL, *FIGHTER_STATUS_KIND_FALL_AERIAL].contains(&p.status);
        if p.in_hitstun() || p.at_ledge || p.is_held() { return; }
        if p.status == *FIGHTER_STATUS_KIND_ATTACK_AIR && w.aerial_at.is_none() { w.aerial_at = Some(k); }
        let done = p.grounded || !flying || k > 44;
        if !done { w.ys.push(p.pos_y - w.y0); w.xs.push(p.pos_x - w.x0); self.dj_watch = Some(w); return; }
        if w.ys.len() < 12 { return; }

        let step = |i: usize| w.ys[i] - if i == 0 { 0.0 } else { w.ys[i - 1] };
        let delay = (2..w.ys.len()).find(|i| step(*i) - step(*i - 1) > 0.6 && step(*i) > 0.9)
            .or_else(|| (1..w.ys.len()).find(|i| step(*i) > 1.0)).unwrap_or(w.ys.len()) as u32;
        let height = w.ys.iter().cloned().fold(f32::MIN, f32::max);
        let djc = w.aerial_at.map_or(false, |a| a <= delay + 1);

        if djc && w.side.abs() > 0.7 && w.xs.len() >= 11 {
            let vx = (w.xs[10] - w.xs[2]).abs() / 8.0;
            self.dj.xn += 1;
            let k = 1.0 / self.dj.xn.min(8) as f32;
            self.dj.c_vx += k * (vx - self.dj.c_vx);
        }
        if w.aerial_at.map_or(true, |a| djc || a > delay + 6) {
            self.dj.add(djc, delay, height);
            let n = if djc { self.dj.cn } else { self.dj.n };
            if n <= 2 {
                let prof: Vec<String> = w.ys.iter().take(36).map(|y| format!("{:.0}", y)).collect();
                crate::log!("[kazuyabot] f{} double saut{} : montée après {} f, +{:.0} de haut (profil : {})", frame,
                            if djc { " + aerial (DJC)" } else { "" }, delay, height, prof.join(" "));
            }
        }
    }

    fn observe_cd(&mut self, p: &FighterSnapshot, frame: u64, flags: Flags) {
        let in_cd = p.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
        let was_cd = self.prev_status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
        let restarted = in_cd && was_cd && p.motion_frame + 0.5 < self.prev_motion;
        if in_cd && (!was_cd || restarted) {

            if let Some(w) = self.cd_watch.take() {
                self.cd.chain_ok += 1;
                if self.cd.best_ok == 0 || w.at_frame < self.cd.best_ok { self.cd.best_ok = w.at_frame; }

                if self.cd.chain_ok % 6 == 0 && self.cd.worst_fail >= 13 { self.cd.worst_fail -= 1; }

                let target = self.cd.fastest_chain().max(self.cd.worst_fail + 1).clamp(13, 19);
                if self.cd.chain_ok % 3 == 0 && self.cd.chain_at != target {
                    let next = if self.cd.chain_at > target { self.cd.chain_at - 1 } else { self.cd.chain_at + 1 };
                    crate::log!("[kazuyabot] f{} crouch dash : rechaîné à la frame {} -> frame {} (la plus rapide : {})", frame, w.at_frame, next, target);
                    self.cd.chain_at = next;
                } else if self.cd.chain_ok == 1 {
                    crate::log!("[kazuyabot] f{} crouch dash : rechaînage accepté à la frame {} (intangibilité du haut du corps continue)", frame, w.at_frame);
                }
            }
            if !self.cd_trace.is_empty() { self.flush_cd_trace("rechaîné", frame); }
            self.step_frame = 1;
            self.stats.cds += 1;
        } else if in_cd {
            self.step_frame += 1;

            let f = self.step_frame as usize;
            if f < self.cd.disp.len() && p.grounded && !p.in_hitstun() {
                let d = (p.pos_x - self.prev_x) * if p.facing >= 0.0 { 1.0 } else { -1.0 };
                if d.abs() < 6.0 {
                    let n = self.cd.disp_n[f].min(9) + 1;
                    self.cd.disp[f] += (d - self.cd.disp[f]) / n as f32;
                    self.cd.disp_n[f] = self.cd.disp_n[f].saturating_add(1);
                }
            }
        } else {
            if was_cd && !self.cd_trace.is_empty() { self.flush_cd_trace(&cmd::status_name(p.status), frame); }
            if self.step_frame > 0 { self.step_frame_last = self.step_frame; }
            self.step_frame = 0;
        }

        if in_cd && (self.cd_traced < 8 || (self.cancel_trace.is_some() && self.cancel_traced < 30) || self.cd_run.is_some()) {
            let v = |a: f32| (a * 10.0).round() as i32;
            self.cd_trace.push_str(&format!(" f{}({},{}){}{}{}{}", self.step_frame, v(p.stick_x), v(p.stick_y),
                if flags.step_can { "c" } else { "" }, if flags.step_neutral { "n" } else { "" },
                if flags.step_cancel >= 0 { format!(" k{}", flags.step_cancel) } else { String::new() },
                if flags.step_hold > 0 { format!(" h{}", flags.step_hold) } else { String::new() }));
        }

        if in_cd && flags.step_cancel > 0 && flags.step_cancel < 40 && flags.step_cancel != self.cd.game_cancel {
            self.cd.game_cancel = flags.step_cancel;
            if !self.cd_logged {
                crate::log!("[kazuyabot] crouch dash : le jeu le déclare annulable à la frame {}", flags.step_cancel);
                self.cd_logged = true;
            }
        }

        if let Some(w) = self.cd_watch {
            if frame > w.deadline {
                self.cd_watch = None;
                self.cd.chain_fail += 1;
                if self.cd.worst_fail < w.at_frame { self.cd.worst_fail = w.at_frame; }
                if self.cd.chain_at < 19 {
                    self.cd.chain_at = (w.at_frame + 1).clamp(13, 19);
                    crate::log!("[kazuyabot] f{} crouch dash : rechaînage refusé à la frame {} (statut {}) -> essai frame {}", frame, w.at_frame,
                                cmd::status_name(p.status), self.cd.chain_at);
                }
            }
        }

        if let Some(w) = self.early_watch {
            if frame >= w.at {
                self.early_watch = None;
                let s = p.status;
                let squat = [*FIGHTER_STATUS_KIND_SQUAT, *FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_STATUS_KIND_SQUAT_F, *FIGHTER_STATUS_KIND_SQUAT_B,
                             *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO].contains(&s);
                let crouch_attack = [*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_1, *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2, *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_3,
                                     *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_4, *FIGHTER_STATUS_KIND_ATTACK_LW3].contains(&s);
                let back = [*FIGHTER_DEMON_STATUS_KIND_DASH_BACK, *FIGHTER_DEMON_STATUS_KIND_WALK_BACK, *FIGHTER_STATUS_KIND_TURN_DASH].contains(&s);
                let dash = [*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_TURN_DASH].contains(&s);
                let disturbed = p.in_hitstun() || !p.grounded || p.is_held();

                let from_cd = [*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F,
                               *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2L, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S].contains(&s);
                let turned = [*FIGHTER_STATUS_KIND_TURN, *FIGHTER_DEMON_STATUS_KIND_TURN_AUTO].contains(&s);

                let guard = [*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_OFF, *FIGHTER_STATUS_KIND_GUARD_DAMAGE].contains(&s);
                if !disturbed {
                    let got = if in_cd || from_cd || guard { None }
                        else if squat || crouch_attack { Some(EarlyKind::Crouch) }
                        else if back { Some(EarlyKind::Back) }
                        else if dash { Some(EarlyKind::Dash) }
                        else { Some(EarlyKind::Stand) };
                    self.early.record(w.m, w.fi, got, turned, w.want, s, frame);
                }
            }
        }
        self.prev_motion = p.motion_frame;
        self.prev_x = p.pos_x;
    }

    fn observe_ferps_demo(&mut self, p: &FighterSnapshot, o: &FighterSnapshot, frame: u64, hit_now: bool) {
        if self.ferps_rec.is_none() {
            if hit_now && current_move(p) == Some(K::Ewgf) { self.ferps_rec = Some((frame, Vec::new(), 0)); }
            return;
        }
        let Some((t0, mut lines, mut landed)) = self.ferps_rec.take() else { return };
        let rel = frame.saturating_sub(t0);
        let raw = crate::input::raw_input_of_bot_controller();
        let b = raw.buttons;
        use crate::input::buttons::*;
        let mut btn = String::new();
        if b & ATTACK != 0 { btn.push('A'); }
        if b & SPECIAL != 0 { btn.push('B'); }
        if b & JUMP != 0 { btn.push('J'); }
        if b & (GUARD | GUARD_HOLD) != 0 { btn.push('S'); }
        if b & CSTICK_ON != 0 { btn.push('C'); }
        if btn.is_empty() { btn.push('-'); }
        let st = p.status;
        let name = if st == *FIGHTER_STATUS_KIND_JUMP_SQUAT { "jumpsquat" } else if st == *FIGHTER_STATUS_KIND_JUMP { "saut" }
            else if st == *FIGHTER_STATUS_KIND_JUMP_AERIAL { "double saut" } else if st == *FIGHTER_STATUS_KIND_ATTACK_AIR { "aerial" }
            else if st == *FIGHTER_STATUS_KIND_LANDING || st == *FIGHTER_STATUS_KIND_LANDING_LIGHT { "atterrit" }
            else if st == *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR { "atterrit (aerial)" } else if st == *FIGHTER_STATUS_KIND_DASH { "dash" }
            else if st == *FIGHTER_STATUS_KIND_TURN_DASH { "demi-tour dash" } else if st == *FIGHTER_STATUS_KIND_RUN { "course" }
            else if st == *FIGHTER_STATUS_KIND_TURN_RUN { "demi-tour course" } else if st == *FIGHTER_STATUS_KIND_TURN { "demi-tour" }
            else if st == *FIGHTER_STATUS_KIND_FALL || st == *FIGHTER_STATUS_KIND_FALL_AERIAL { "chute" } else if st == *FIGHTER_STATUS_KIND_WAIT { "attente" }
            else if st == *FIGHTER_STATUS_KIND_SQUAT || st == *FIGHTER_STATUS_KIND_SQUAT_WAIT { "accroupi" } else { "" };
        let mv = current_move(p).map_or(String::new(), |k| format!(" {}", data::get(k).name));
        lines.push(format!("+{:02} stick {:+4},{:+4} {:<4} | {}{}{} | K {:+.1},{:+.1} vy{:+.2} face{:+.0} | lui {:+.1},{:+.1}",
            rel, raw.lstick_x, raw.lstick_y, btn, if name.is_empty() { format!("statut {}", st) } else { name.to_string() }, mv,
            if p.grounded { " (sol)" } else { "" }, p.pos_x, p.pos_y, p.speed_y, p.facing, o.pos_x - p.pos_x, o.pos_y - p.pos_y));
        if landed == 0 && p.grounded && p.pos_y > 8.0 && rel > 10 { landed = rel; }
        if rel < 75 && !(landed > 0 && rel >= landed + 12) { self.ferps_rec = Some((t0, lines, landed)); return; }
        let near = (o.pos_y - p.pos_y).abs() < 14.0 && (o.pos_x - p.pos_x).abs() < 30.0;
        let verdict = if landed > 0 { format!("posé sur la plateforme (y{:.0}) {} frames après le contact{}", p.pos_y, landed, if near { ", lui à côté" } else { ", mais lui loin" }) }
                      else { "PAS posé sur une plateforme (raté)".to_string() };
        crate::log!("[kazuyabot] f{} ta Ferps tech (EWGF à {:.0} %) : {}", frame, o.percent, verdict);
        let mut txt = format!("== EWGF à {:.0} %, stage {} : {}\n", o.percent, self.stage_id, verdict);
        for l in &lines { crate::log!("[kazuyabot]   ferps {}", l); txt.push_str(l); txt.push('\n'); }
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("sd:/ultimate/kazuyabot/ferps_demos.txt") { let _ = f.write_all(txt.as_bytes()); }
    }

    pub fn observe_demo(&mut self, p: &FighterSnapshot, o: &FighterSnapshot, frame: u64) {
        let hit_now = o.percent > self.demo_prev_pct + 0.5;
        let pct_before = self.demo_prev_pct;
        self.demo_prev_pct = o.percent;
        let was_hs = self.demo_prev_hs;

        self.demo_prev_hs = o.in_hitstun() || o.frozen || o.in_hitlag || !o.can_act;
        if crate::input::bot_in_control() { self.demo_watch = None; self.combo_rec = None; self.ferps_rec = None; return; }
        self.observe_ferps_demo(p, o, frame, hit_now);
        self.observe_combo_demo(p, o, frame, hit_now, pct_before, was_hs);

        if hit_now && self.demo_watch.is_some() && current_move(p) != Some(K::Ewgf) { if let Some(k) = current_move(p) { self.demo_last_hit = Some((k, frame)); } }
        if self.demo_watch.is_none() {
            if hit_now && current_move(p) == Some(K::Ewgf) {
                let after = self.demo_last_hit.filter(|(_, f)| frame <= f + 90).map(|(k, _)| k);
                self.demo_watch = Some(DemoWatch { hit: frame, pct: self.opp_pct_eff, prev_oy: o.pos_y, after, ..Default::default() });
                crate::log!("[kazuyabot] f{} ta démo : EWGF à {:.0} %{}, je regarde ta suite", frame, o.percent,
                            after.map_or(String::new(), |k| format!(" (après {})", data::get(k).name)));
            }
            if hit_now { if let Some(k) = current_move(p) { self.demo_last_hit = Some((k, frame)); } }
            return;
        }
        let Some(mut d) = self.demo_watch else { return };
        if d.release.is_none() { d.di_x0 = o.pos_x; }
        if let Some(r) = d.release { if frame == r + 6 { d.di = di_class((o.pos_x - d.di_x0) * p.facing.signum()); } }
        if d.release.is_none() && frame > d.hit {
            if o.pos_y - d.prev_oy > 0.8 { if d.rise == 0 { d.rise_from = frame; } d.rise += 1; } else { d.rise = 0; }
            if d.rise >= 2 { d.release = Some(d.rise_from); }
        }
        d.prev_oy = o.pos_y;
        if d.takeoff.is_none() {
            if [*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_TURN_DASH].contains(&p.status) { d.dash += 1; }
            if !p.grounded && frame > d.hit + 2 { d.takeoff = Some(frame); }
        } else if d.press.is_none() {
            if p.status == *FIGHTER_STATUS_KIND_ATTACK_AIR && current_move(p) == Some(K::Nair) {
                d.press = Some(frame); d.pct_nair = o.percent;
                d.dx_press = (o.pos_x - p.pos_x) * p.facing.signum();
                d.dy_press = o.pos_y - p.pos_y;
            }
        } else {
            if d.ff.is_none() && p.speed_y < -2.3 { d.ff = Some(frame); }
            if !d.touched && o.percent > d.pct_nair + 0.5 { d.touched = true; d.hit_at = Some(frame); }
            if d.land_at.is_none() && p.grounded { d.land_at = Some(frame); }
            if d.touched && d.spike.is_none() && !o.in_hitlag {
                if o.speed_y < -0.4 || (o.grounded && o.speed_y <= 0.1) { d.spike = Some(true); } else if o.speed_y > 0.4 { d.spike = Some(false); }
            }
        }
        let landed = d.press.map_or(false, |pr| frame > pr + 3 && p.grounded);
        if frame > d.hit + 150 || landed || p.in_hitstun() || (d.takeoff.is_none() && frame > d.hit + 90) {
            let release = d.release;
            match (d.takeoff, d.press, release) {
                (Some(t), Some(pr), Some(r)) => {
                    let demo = NairDemo { pct: d.pct, takeoff: t as i64 as i32 - r as i64 as i32, dash: d.dash, press_air: (pr - t + 1) as u32,
                                          ff: d.ff.map_or(-1, |f| (f - pr) as i32), touched: d.touched, spiked: d.spike.unwrap_or(false),
                                          after: d.after.map_or(String::new(), |k| data::get(k).name.to_string()),
                                          dx_press: d.dx_press, dy_press: d.dy_press,
                                          land_after: match (d.hit_at, d.land_at) { (Some(h), Some(l)) if l >= h => (l - h) as i32, _ => -1 }, di: d.di };
                    if d.touched && demo_sane(&demo) { self.demos.push(demo.clone()); if self.demos.len() > 40 { self.demos.remove(0); } self.save(); }
                    crate::log!("[kazuyabot] f{} TA DÉMO EWGF > nair (DI {}) à {:.0} % : dash {} f, saut {:+} f après sa sortie de paralysie, nair à la frame {} du saut (il était à {:+.1} devant, {:+.1} au-dessus), posé {} f après le contact, fastfall {} | nair {}{} | modèle tiré de tes démos : {}",
                                frame, di_name(demo.di), d.pct, demo.dash, demo.takeoff, demo.press_air, demo.dx_press, demo.dy_press, demo.land_after,
                                if demo.ff < 0 { "non".to_string() } else { format!("{} f après", demo.ff) },
                                if d.touched { "TOUCHÉ" } else { "raté (pas gardé)" }, if demo.spiked { ", SPIKE" } else { "" },
                                demo_template(&self.demos).map_or(format!("pas encore (2 démos qui touchent au moins, {} pour l'instant)", self.demos.len()), |(a, b2, c2)| format!("saut {:+} f, nair frame {}, dash {} f ({} démos)", a, b2, c2, self.demos.len())));
                }
                _ => crate::log!("[kazuyabot] f{} ta démo EWGF > nair : pas de saut ou pas de nair après l'EWGF (pas gardée)", frame),
            }
            self.demo_watch = None;
            return;
        }
        self.demo_watch = Some(d);
    }

    fn observe_combo_demo(&mut self, p: &FighterSnapshot, o: &FighterSnapshot, frame: u64, hit_now: bool, pct_before: f32, was_hs: bool) {
        let Some(mut r) = self.combo_rec.take() else {
            if hit_now && current_move(p).is_some() {
                let first = current_move(p).unwrap_or(K::Ewgf);
                self.combo_rec = Some(ComboRec { pct: pct_before, moves: vec![(first, 0, 0, false, pct_before)], last_hit: frame, land: None, prev_ground: p.grounded, free: 0, acted: false });
            }
            return;
        };

        if !hit_now && [*FIGHTER_STATUS_KIND_ESCAPE_AIR, *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE, *FIGHTER_STATUS_KIND_ESCAPE, *FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B,
                        *FIGHTER_STATUS_KIND_JUMP_SQUAT, *FIGHTER_STATUS_KIND_JUMP, *FIGHTER_STATUS_KIND_JUMP_AERIAL, *FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD].contains(&o.status) { r.acted = true; }
        if hit_now {
            if let Some(id) = current_move(p) {
                let last = r.moves.last().map(|m| m.0);

                if !(last == Some(id) && frame < r.last_hit + 4) && r.moves.len() < 14 {
                    let since_land = if p.grounded { r.land.map_or(0, |l| frame.saturating_sub(l) as u32) } else { 0 };
                    r.moves.push((id, frame.saturating_sub(r.last_hit) as u32, since_land, was_hs && !r.acted, pct_before));
                }
                r.last_hit = frame;
                r.acted = false;
            }
        }
        if p.grounded && !r.prev_ground { r.land = Some(frame); }
        r.prev_ground = p.grounded;
        let free = !o.in_hitstun() && !o.in_hitlag && !o.frozen && o.can_act;
        r.free = if free { r.free + 1 } else { 0 };
        let dead = o.percent < r.pct - 1.0;
        if r.free >= 10 || dead || frame > r.last_hit + 240 || p.in_hitstun() {
            if r.moves.len() >= 3 {
                let opp = self.opp_name.clone();

                for w in r.moves.windows(2) { if w[1].3 { self.book.learn(&opp, w[0].0, w[1].0, w[1].4, true); } }
                let txt: Vec<String> = r.moves.iter().enumerate().map(|(i, m)| if i == 0 { format!("{} ({:.0} %)", data::get(m.0).name, m.4) }
                    else { format!("{} (+{} f{}, {})", data::get(m.0).name, m.1, if m.2 > 0 { format!(", posé depuis {} f", m.2) } else { String::new() }, if m.3 { "vrai" } else { "PAS vrai" }) }).collect();
                crate::log!("[kazuyabot] f{} TA DÉMO COMBO ({} coups{}) : {}", frame, r.moves.len(), if dead { ", KILL" } else { "" }, txt.join(" > "));
                self.combo_demos.push(ComboDemo { pct: r.pct, moves: r.moves.iter().map(|m| (data::get(m.0).name.to_string(), m.1, m.2, m.3, m.4)).collect() });
                if self.combo_demos.len() > 60 { self.combo_demos.remove(0); }
                self.save();
            }
            return;
        }
        self.combo_rec = Some(r);
    }

    fn observe_reflect(&mut self, p: &FighterSnapshot, frame: u64) {
        let Some(w) = self.ref_watch else { return };
        let proj = self.projectiles.iter().find(|q| q.id == w.id).copied();
        let reflected = proj.map_or(false, |q| q.vx * w.side > 0.3 && (q.x - p.pos_x).abs() < 40.0);
        let hurt = p.percent > w.my_pct + 0.5;
        if reflected {
            self.stats.reflects += 1;
            self.reflect.record(w.kind, true);
            crate::log!("[kazuyabot] f{} REFLECT : projectile renvoyé (type {}, {} frames après le LSK)", frame, w.kind, frame.saturating_sub(w.start));
            self.ref_watch = None;
        } else if hurt {
            self.reflect.record(w.kind, false);

            let early = frame.saturating_sub(w.start) < data::LSK_REFLECT.0 as u64 + 3;
            if early && self.reflect.early < 4 { self.reflect.early += 1; }
            crate::log!("[kazuyabot] f{} reflect raté (type {}) : touché {} frames après le LSK{}", frame, w.kind, frame.saturating_sub(w.start),
                        if early { " -> le bot lancera le LSK une frame plus tôt" } else { "" });
            self.ref_watch = None;
        } else if frame > w.start + 30 || proj.is_none() && frame > w.start + 20 {
            self.ref_watch = None;
        }
    }

    fn learn_dx(&mut self, id: K, d: f32) {
        if d.abs() > 40.0 { return; }
        match self.learned_dx.iter_mut().find(|(m, _, _)| *m == id) {
            Some(e) => {
                e.2 += 1;
                let k = 1.0 / (e.2.min(8) as f32);
                e.1 += k * (d - e.1);
                if e.2 == 3 { crate::log!("[kazuyabot] {} : déplacement réel mesuré {:.1} (table {:.1})", data::get(id).name, e.1, data::get(id).dx); }
            }
            None => self.learned_dx.push((id, d, 1)),
        }
    }

    fn flush_cd_trace(&mut self, end: &str, frame: u64) {
        if let Some((m, fi)) = self.cancel_trace {
            self.cancel_traced += 1;
            let what = format!("{} f{}", early_name(m), EARLY_AT[fi.min(EARLY_FRAMES - 1)]);
            crate::log!("[kazuyabot] f{} trace annulation #{} ({}) :{} -> {}", frame, self.cancel_traced, what, self.cd_trace, end);
        } else {
            self.cd_traced += 1;
            crate::log!("[kazuyabot] f{} trace crouch dash #{} :{} -> {}", frame, self.cd_traced, self.cd_trace, end);
        }
        self.cancel_trace = None;
        self.cd_trace_last = std::mem::take(&mut self.cd_trace);
    }

    pub fn summary(&self) -> String {
        let dt = &self.stats.contact_dt;
        let st = &self.stats;
        let n = st.pred_n.max(1) as f32;

        let seen = if st.pred_n == 0 { "positions au contact : pas encore de mesure".to_string() } else {
            format!("positions au contact, prévu contre réel sur {} coups sortis : Kazuya à côté de {:.1} (x) / {:.1} (y) en moyenne, plus de {:.0} unités {} fois ; lui {:.1} (x) / {:.1} (y), plus de {:.0} unités {} fois",
                    st.pred_n, st.pred_me[0] / n, st.pred_me[1] / n, PRED_FAR, st.pred_me_far, st.pred_opp[0] / n, st.pred_opp[1] / n, PRED_FAR, st.pred_opp_far)
        };
        let timing = format!("contact réel - prévu : -3+:{} -2:{} -1:{} 0:{} +1:{} +2:{} +3+:{} | {} | {}", dt[0], dt[1], dt[2], dt[3], dt[4], dt[5], dt[6], seen, self.cd_loop.summary());
        format!("{} | coups prévus qui ont touché {}/{} | dans le vide {} | annulés avant de frapper {} | risques évités {} | crouch dash {} (rechaînage frame {}, {}/{} ; annulations immédiates : {}) | infini crouch jab record {} coups, lien {:.0} % sur {} essais (CDC {}/{}) | reflects {}/{} | edgeguards hors scène {} | entraînement {} | wavedash : relance « bas, bas-avant » {}/{}, « C-stick bas, avant » {}/{} | EWGF bouton sur crouch dash vu : à la frame prévue {}, avancé {}, retardé {}, abandonné sans bouton {} | inputs [{}]",
                timing, self.stats.planned_hit, self.stats.planned, self.stats.whiffs, self.stats.cancelled, self.stats.risky_skipped, self.stats.cds,
                self.cd.chain_at, self.cd.chain_ok, self.cd.chain_ok + self.cd.chain_fail, self.early.summary(),
                self.loop_best, self.loops.link() * 100.0, self.loops.tries, self.cdc.ok, self.cdc.ok + self.cdc.fail,
                self.stats.reflects, self.stats.reflect_tries, self.stats.offstage, self.stats.practice,
                self.wave.ok[0], self.wave.ok[0] + self.wave.fail[0], self.wave.ok[1], self.wave.ok[1] + self.wave.fail[1],
                self.gate_stats[0], self.gate_stats[1], self.gate_stats[2], self.gate_stats[3], self.cmd.summary())
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Flags {
    pub rage: bool, pub no_air_hi: bool, pub no_air_s: bool,

    pub cmd_lr: f32,

    pub step_cancel: i32,

    pub step_hold: i32,
    pub step_can: bool,
    pub step_neutral: bool,
}

pub unsafe fn read_flags(boma: *mut smash::app::BattleObjectModuleAccessor, status: i32) -> Flags {
    use smash::app::lua_bind::WorkModule;
    Flags {
        rage: WorkModule::is_flag(boma, *FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_ENABLE_RAGE_SYSTEM),
        no_air_hi: WorkModule::is_flag(boma, *FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_DISABLE_AIR_SPECIAL_HI),
        no_air_s: WorkModule::is_flag(boma, *FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_DISABLE_AIR_SPECIAL_S),
        cmd_lr: WorkModule::get_float(boma, *FIGHTER_SPECIAL_COMMAND_USER_INSTANCE_WORK_ID_FLOAT_OPPONENT_LR_1ON1),
        step_cancel: if status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP {
            WorkModule::get_int(boma, *FIGHTER_DEMON_STATUS_ATTACK_STEP_WORK_INT_CANCEL_FRAME)
        } else { -1 },
        step_hold: if status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP {
            WorkModule::get_int(boma, *FIGHTER_DEMON_STATUS_ATTACK_STEP_WORK_INT_HOLD_FRAME)
        } else { 0 },
        step_can: status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP && WorkModule::is_flag(boma, *FIGHTER_DEMON_STATUS_ATTACK_STEP_FLAG_CANCEL),
        step_neutral: status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP && WorkModule::is_flag(boma, *FIGHTER_DEMON_STATUS_ATTACK_STEP_FLAG_NEUTRAL),
    }
}

pub fn current_move(p: &FighterSnapshot) -> Option<K> {
    let s = p.status;
    Some(if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F { K::Ewgf }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2 { K::Wgf }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2L { K::Du }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S { K::SpinDemon }
        else if [*FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE, *FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_CATCH, *FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_GROUND,
                 *FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_FALL].contains(&s) { K::RageDrive }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_1 { K::Tombstone }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2 { K::CrouchJab }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_3 { K::Csk }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_4 { K::Dgf }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_1 { K::Lsk }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_2 { K::UFtilt1 }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_3 { K::DFtilt1 }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_4 { K::DBtilt }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_5 { K::Btilt }
        else if s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_6 { K::UBtilt }
        else if s == *FIGHTER_STATUS_KIND_ATTACK || s == *FIGHTER_DEMON_STATUS_KIND_FLASH_PUNCH || s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_COMBO { K::Jab1 }
        else if s == *FIGHTER_DEMON_STATUS_KIND_CATCH_COMMAND || s == *FIGHTER_DEMON_STATUS_KIND_THROW_COMMAND { K::Gates }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_S3 { K::Ftilt }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_HI3 { K::Utilt1 }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_LW3 { K::Dtilt }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_DASH { K::DashAttack }
        else if s == *FIGHTER_STATUS_KIND_THROW { K::Grab }
        else if [*FIGHTER_STATUS_KIND_ATTACK_S4_START, *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_S4].contains(&s) { K::Fsmash }
        else if [*FIGHTER_STATUS_KIND_ATTACK_HI4_START, *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_HI4].contains(&s) { K::Usmash }
        else if [*FIGHTER_STATUS_KIND_ATTACK_LW4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_LW4].contains(&s) { K::Dsmash }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_AIR {
            let k = p.air_kind;
            if k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_F { K::Fair } else if k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_B { K::Bair }
            else if k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_HI { K::Uair } else if k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_LW { K::Dair } else { K::Nair }
        }
        else if s == *FIGHTER_STATUS_KIND_SPECIAL_LW || [*FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_CATCH, *FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_GROUND,
                 *FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_FALL].contains(&s) { K::HeavensDoor }
        else if s == *FIGHTER_STATUS_KIND_SPECIAL_S || s == *FIGHTER_DEMON_STATUS_KIND_SPECIAL_S_HIT { K::DevilFist }
        else if s == *FIGHTER_STATUS_KIND_SPECIAL_HI || s == *FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_RISE { K::Wings }
        else if s == *FIGHTER_STATUS_KIND_SPECIAL_N || s == *FIGHTER_DEMON_STATUS_KIND_SPECIAL_N_GROUND_SHOOT || s == *FIGHTER_DEMON_STATUS_KIND_SPECIAL_N_AIR_SHOOT { K::Blaster }
        else { return None })
}

pub fn body(attacker_percent: f32) -> crate::brain::physics::Body {
    crate::brain::physics::Body { weight: data::stats::WEIGHT, gravity: data::stats::GRAVITY, fall_speed: data::stats::FALL_SPEED,
        rage: crate::brain::physics::rage(attacker_percent), can_tech_footstool: true, weak_hit_armor: false, escape: 3 }
}

#[cfg(test)]
mod link_tests {
    use super::*;
    #[test]
    fn combo_history_survives_the_ewgf_paralysis() {

        let mut kz = KzBrain::new();
        let me = FighterSnapshot { status: *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F, grounded: true, valid: true, facing: 1.0, ..Default::default() };
        let mut o = FighterSnapshot { pos_x: 10.0, grounded: true, valid: true, percent: 0.0, ..Default::default() };
        let mut f = crate::game_state::Frame { me, opponent: o, frame_count: 100 };
        kz.observe(&f, Flags::default());
        o.percent = 17.4;
        f.opponent = o;
        f.frame_count = 101;
        kz.observe(&f, Flags::default());
        assert_eq!(kz.combo_hist.last(), Some(&K::Ewgf));
        for k in 0..20u64 {
            f.frame_count = 102 + k;
            kz.observe(&f, Flags::default());
        }
        assert_eq!(kz.combo_hist.last(), Some(&K::Ewgf), "toujours en combo pendant la paralysie");
    }
    #[test]
    fn real_links_veto_the_simulation() {
        let mut l = LinkLearn::default();
        assert_eq!(l.factor("snake", K::Grab, K::Ewgf), 1.0, "sans mesure : la simulation décide");
        l.learn("snake", K::Grab, K::Ewgf, true);
        assert!(l.factor("snake", K::Grab, K::Ewgf) > 0.9);
        for _ in 0..4 { l.learn("pikachu", K::Grab, K::Ewgf, false); }
        assert_eq!(l.factor("pikachu", K::Grab, K::Ewgf), 0.0, "raté 4 fois en vrai : abandonné");
        assert!(l.factor("snake", K::Grab, K::Ewgf) > 0.9, "par adversaire");

        for _ in 0..12 { l.learn("pikachu", K::Grab, K::Ewgf, true); }
        assert!(l.factor("pikachu", K::Grab, K::Ewgf) > 0.5, "{:?}", l.rows);
    }
}
