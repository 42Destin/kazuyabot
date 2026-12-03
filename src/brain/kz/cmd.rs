
use crate::brain::phases::Step;
use crate::brain::kz::data::{self, How, K};
use crate::game_state::FighterSnapshot;
use crate::input::BotInput;
use serde::{Deserialize, Serialize};
use smash::lib::lua_const::*;

fn n() -> BotInput { BotInput::neutral() }
fn s(x: i8, y: i8) -> BotInput { BotInput { stick_x: x, stick_y: y, ..n() } }
fn a(x: i8, y: i8) -> BotInput { BotInput { stick_x: x, stick_y: y, attack: true, ..n() } }
fn b(x: i8, y: i8) -> BotInput { BotInput { stick_x: x, stick_y: y, special: true, ..n() } }

const SIX: (i8, i8) = (64, 0);
const TWO: (i8, i8) = (0, -127);
const THREE: (i8, i8) = (90, -90);

fn six() -> BotInput { s(SIX.0, SIX.1) }
fn two() -> BotInput { s(TWO.0, TWO.1) }
fn three() -> BotInput { s(THREE.0, THREE.1) }

const STEEP: (i8, i8) = (53, -114);
fn steep() -> BotInput { s(STEEP.0, STEEP.1) }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Ctx { Stand, Walk, Crouch, Step }
pub const CTXS: [Ctx; 4] = [Ctx::Stand, Ctx::Walk, Ctx::Crouch, Ctx::Step];

impl Ctx {
    pub fn name(self) -> &'static str {
        match self { Ctx::Stand => "debout", Ctx::Walk => "en marche", Ctx::Crouch => "accroupi", Ctx::Step => "en crouch dash" }
    }
    fn idx(self) -> usize { self as usize }
    fn key(self) -> &'static str {
        match self { Ctx::Stand => "", Ctx::Walk => "@marche", Ctx::Crouch => "@accroupi", Ctx::Step => "@cd" }
    }
}

pub fn ctx_of(p: &FighterSnapshot) -> Option<Ctx> {
    let st = p.status;
    if !p.grounded { return None; }
    if st == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP { return Some(Ctx::Step); }
    if st == *FIGHTER_STATUS_KIND_SQUAT || st == *FIGHTER_STATUS_KIND_SQUAT_WAIT { return Some(Ctx::Crouch); }
    if [*FIGHTER_STATUS_KIND_WALK, *FIGHTER_STATUS_KIND_WALK_BRAKE, *FIGHTER_DEMON_STATUS_KIND_WALK_BACK,
        *FIGHTER_DEMON_STATUS_KIND_WALK_BRAKE_BACK].contains(&st) { return Some(Ctx::Walk); }

    if [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_OTTOTTO, *FIGHTER_STATUS_KIND_OTTOTTO_WAIT].contains(&st) { return Some(Ctx::Stand); }
    if (st == *FIGHTER_STATUS_KIND_LANDING || st == *FIGHTER_STATUS_KIND_LANDING_LIGHT) && p.can_act { return Some(Ctx::Stand); }
    None
}

pub static ONLINE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static TOL_OK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub static TOL_KO: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub fn tolerant_on() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    ONLINE.load(Relaxed) && !(TOL_KO.load(Relaxed) >= 4 && TOL_OK.load(Relaxed) * 2 < TOL_KO.load(Relaxed))
}

pub const READ_T1: u64 = 9;
pub const READ_T2: u64 = 10;

#[derive(Clone, Copy, Debug)]
pub struct Reader623 { hist: [(u64, i8, i8); 24], n: usize }

impl Default for Reader623 { fn default() -> Self { Self::new() } }

impl Reader623 {
    pub const fn new() -> Self { Self { hist: [(0, 0, 0); 24], n: 0 } }

    pub fn push(&mut self, frame: u64, x: i8, y: i8) {
        if self.n > 0 && frame != self.hist[self.n - 1].0 + 1 { self.n = 0; }
        if self.n == self.hist.len() { self.hist.copy_within(1.., 0); self.n -= 1; }
        self.hist[self.n] = (frame, x, y);
        self.n += 1;
    }

    pub fn dir(x: i32, y: i8) -> (bool, bool) { (x >= 50 && y < 50, y <= -50 && x.abs() < 50) }

    pub fn armed(&self, facing: f32, at: u64) -> Option<u64> {
        let sg = if facing >= 0.0 { 1 } else { -1 };
        let (mut t1, mut t2): (Option<u64>, Option<u64>) = (None, None);
        for &(f, x, y) in &self.hist[..self.n] {
            let (fwd, down) = Self::dir(x as i32 * sg, y);
            if t2.map_or(false, |a| f - a > READ_T2) { t2 = None; }
            if fwd { t2 = None; t1 = Some(f); }
            else if down && t2.is_none() && t1.map_or(false, |a| f - a <= READ_T1) { t2 = Some(f); }
        }
        t2.filter(|a| at >= *a && at - *a <= READ_T2)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmd { Ewgf, Wgf, Du, SpinDemon, Cd, Gates, CrouchJab, Tombstone, Csk, Dgf, Lsk, DFtilt, DBtilt, Btilt, UBtilt, UFtilt, Utilt, Ftilt, Dtilt, RageDrive }

pub const ALL: [Cmd; 20] = [Cmd::Ewgf, Cmd::Wgf, Cmd::Du, Cmd::SpinDemon, Cmd::Cd, Cmd::Gates, Cmd::CrouchJab, Cmd::Tombstone, Cmd::Csk,
    Cmd::Dgf, Cmd::Lsk, Cmd::DFtilt, Cmd::DBtilt, Cmd::Btilt, Cmd::UBtilt, Cmd::UFtilt, Cmd::Utilt, Cmd::Ftilt, Cmd::Dtilt, Cmd::RageDrive];

fn is_623(c: Cmd) -> bool { matches!(c, Cmd::Ewgf | Cmd::Wgf | Cmd::Du | Cmd::SpinDemon | Cmd::Cd | Cmd::RageDrive) }

impl Cmd {
    pub fn name(self) -> &'static str {
        match self {
            Cmd::Ewgf => "EWGF", Cmd::Wgf => "WGF", Cmd::Du => "dragon uppercut", Cmd::SpinDemon => "spinning demon",
            Cmd::Cd => "crouch dash", Cmd::Gates => "gates of hell", Cmd::CrouchJab => "crouch jab", Cmd::Tombstone => "tombstone",
            Cmd::Csk => "crouch spin kick", Cmd::Dgf => "demon god fist", Cmd::Lsk => "left splits kick", Cmd::DFtilt => "dftilt",
            Cmd::DBtilt => "dbtilt", Cmd::Btilt => "btilt", Cmd::UBtilt => "ubtilt", Cmd::UFtilt => "uftilt", Cmd::Utilt => "utilt",
            Cmd::Ftilt => "ftilt", Cmd::Dtilt => "dtilt", Cmd::RageDrive => "rage drive",
        }
    }
    fn idx(self) -> usize { ALL.iter().position(|c| *c == self).unwrap() }

    pub fn of(id: K) -> Option<Cmd> {
        Some(match id {
            K::Ewgf => Cmd::Ewgf, K::Wgf => Cmd::Wgf, K::Du => Cmd::Du, K::SpinDemon => Cmd::SpinDemon,
            K::CrouchJab => Cmd::CrouchJab, K::Tombstone => Cmd::Tombstone, K::Csk => Cmd::Csk, K::Dgf => Cmd::Dgf,
            K::Lsk => Cmd::Lsk, K::DFtilt1 => Cmd::DFtilt, K::DBtilt => Cmd::DBtilt, K::Btilt => Cmd::Btilt,
            K::UBtilt => Cmd::UBtilt, K::UFtilt1 => Cmd::UFtilt, K::Utilt1 => Cmd::Utilt, K::Ftilt => Cmd::Ftilt, K::Dtilt => Cmd::Dtilt,
            K::RageDrive => Cmd::RageDrive,

            K::DFtilt12 => Cmd::DFtilt, K::Utilt12 => Cmd::Utilt, K::UFtiltFull => Cmd::UFtilt,
            K::Gates => Cmd::Gates,
            _ => return None,
        })
    }

    pub fn expected(self) -> Vec<i32> {
        match self {
            Cmd::Ewgf => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F],
            Cmd::Wgf => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F],
            Cmd::Du => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2L],
            Cmd::SpinDemon => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S],
            Cmd::Cd => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP],
            Cmd::Gates => vec![*FIGHTER_DEMON_STATUS_KIND_CATCH_COMMAND, *FIGHTER_DEMON_STATUS_KIND_THROW_COMMAND],
            Cmd::CrouchJab => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2],
            Cmd::Tombstone => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_1],
            Cmd::Csk => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_3],
            Cmd::Dgf => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_4],
            Cmd::Lsk => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_1],
            Cmd::UFtilt => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_2],
            Cmd::DFtilt => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_3],
            Cmd::DBtilt => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_4],
            Cmd::Btilt => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_5],
            Cmd::UBtilt => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_6],
            Cmd::Utilt => vec![*FIGHTER_STATUS_KIND_ATTACK_HI3],
            Cmd::Ftilt => vec![*FIGHTER_STATUS_KIND_ATTACK_S3],
            Cmd::Dtilt => vec![*FIGHTER_STATUS_KIND_ATTACK_LW3],
            Cmd::RageDrive => vec![*FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE, *FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_CATCH,
                                   *FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_GROUND, *FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_FALL],
        }
    }

    pub fn window(self) -> u64 { if matches!(self, Cmd::Du | Cmd::RageDrive) { 16 } else { WINDOW } }

    pub fn n_variants(self, ctx: Ctx) -> usize { self.n_synth(ctx) + if crate::brain::kz::macros::exists(self, ctx) { 1 } else { 0 } }

    pub fn n_synth(self, ctx: Ctx) -> usize { (0..8).take_while(|v| self.synth_frames(*v, ctx).is_some()).count() }

    pub fn macro_variant(self, ctx: Ctx) -> Option<usize> { crate::brain::kz::macros::exists(self, ctx).then(|| self.n_synth(ctx)) }

    pub fn gated_shape(self, v: usize, ctx: Ctx) -> bool {
        if self != Cmd::Ewgf || ctx == Ctx::Step || v >= self.n_synth(ctx) { return false; }
        let Some((f, k)) = self.synth_frames(v, ctx) else { return false };
        k >= 1 && k < f.len() && f[k].attack && !f[k - 1].attack && f[k - 1].stick_x == f[k].stick_x && f[k - 1].stick_y == f[k].stick_y && f[k].stick_y < -60
    }

    pub fn macro_is_fast(self, ctx: Ctx) -> bool {
        let Some((_, press)) = crate::brain::kz::macros::get(self, ctx) else { return false };
        let fastest = (0..self.n_synth(ctx)).filter_map(|v| self.synth_frames(v, ctx)).map(|f| f.1).min().unwrap_or(press);
        press <= fastest + 2
    }

    pub fn frames(self, v: usize, ctx: Ctx) -> Option<(Vec<BotInput>, usize)> {

        if tolerant_on() && ctx != Ctx::Step {
            match self {
                Cmd::Ewgf => return Some((vec![three(), three(), two(), two(), a(THREE.0, THREE.1)], 4)),
                Cmd::Cd => return Some((vec![three(), three(), two(), two(), three()], 4)),
                _ => {}
            }
        }
        if let Some(f) = self.synth_frames(v, ctx) { return Some(f); }
        if v == self.n_synth(ctx) { return crate::brain::kz::macros::get(self, ctx); }
        None
    }

    fn synth_frames(self, v: usize, ctx: Ctx) -> Option<(Vec<BotInput>, usize)> {
        use Ctx::*;
        let last = |seq: Vec<BotInput>| { let k = seq.len() - 1; Some((seq, k)) };
        let at = |seq: Vec<BotInput>, k: usize| Some((seq, k));
        let three_a = a(THREE.0, THREE.1);
        let three_b = b(THREE.0, THREE.1);

        if !is_623(self) && !matches!(self, Cmd::CrouchJab | Cmd::Tombstone | Cmd::Csk | Cmd::Dgf | Cmd::Gates) {
            return match ctx {
                Stand => self.stand_frames(v),

                Walk if self == Cmd::Ftilt || self == Cmd::Lsk => self.stand_frames(v),
                Walk => {
                    if v == 0 { self.stand_frames(0).map(|(mut seq, k)| { seq.insert(0, n()); (seq, k + 1) }) }
                    else { self.stand_frames(v - 1) }
                }
                Crouch | Step => None,
            };
        }

        let pre = |rest: &[BotInput], k: usize| -> Option<(Vec<BotInput>, usize)> {
            let mut q = vec![two(); CROUCH_PRE];
            q.extend_from_slice(rest);
            Some((q, CROUCH_PRE + k))
        };
        let a2 = a(TWO.0, TWO.1);
        let b2 = b(TWO.0, TWO.1);
        let steep_a = a(STEEP.0, STEEP.1);
        let steep_b = b(STEEP.0, STEEP.1);
        match self {

            Cmd::Ewgf => match (ctx, v) {
                (Stand | Walk, 0) => last(vec![three(), two(), three_a]),
                (Stand | Walk, 1) => last(vec![six(), two(), three_a]),
                (Stand | Walk, 2) => pre(&[three(), two(), three_a], 2),
                (Stand | Walk, 3) => last(vec![three(), two(), three(), three_a]),
                (Stand | Walk, 4) => last(vec![six(), two(), three(), three_a]),
                (Stand | Walk, 5) => at(vec![three(), a2, three()], 2),
                (Stand | Walk, 6) => last(vec![steep(), two(), steep_a]),
                (Crouch, 0) => last(vec![three(), two(), three_a]),
                (Crouch, 1) => last(vec![three(), two(), three(), three_a]),
                (Crouch, 2) => at(vec![three(), a2, three()], 2),
                (Crouch, 3) => last(vec![three(), three(), two(), two(), three_a]),
                (Crouch, 4) => last(vec![steep(), two(), steep_a]),

                (Crouch, 5) => last(vec![six(), two(), three_a]),
                _ => None,
            },

            Cmd::Wgf => match (ctx, v) {
                (Stand | Walk, 0) => last(vec![three(), two(), three(), three(), three_a]),
                (Stand | Walk, 1) => last(vec![six(), two(), three(), three(), three_a]),
                (Stand | Walk, 2) => pre(&[three(), two(), three(), three(), three_a], 4),
                (Stand | Walk, 3) => last(vec![steep(), two(), steep(), steep(), steep_a]),
                (Crouch, 0) => last(vec![three(), two(), three(), three(), three_a]),
                (Crouch, 1) => last(vec![steep(), two(), steep(), steep(), steep_a]),
                (Step, 0) => last(vec![three_a]),
                (Step, 1) => last(vec![steep_a]),
                _ => None,
            },

            Cmd::Du | Cmd::RageDrive => match (ctx, v) {
                (Stand | Walk, 0) => last(vec![three(), two(), three(), three(), three_a]),
                (Stand | Walk, 1) => last(vec![six(), two(), three(), three(), three_a]),
                (Stand | Walk, 2) => pre(&[three(), two(), three(), three(), three_a], 4),
                (Stand | Walk, 3) => last(vec![steep(), two(), steep(), steep(), steep_a]),
                (Crouch, 0) => last(vec![three(), two(), three(), three(), three_a]),
                (Crouch, 1) => last(vec![three(), two(), three(), three(), three(), three_a]),
                (Crouch, 2) => last(vec![steep(), two(), steep(), steep(), steep_a]),
                (Step, 0) => last(vec![three_a]),
                (Step, 1) => last(vec![steep_a]),
                _ => None,
            },

            Cmd::SpinDemon => match (ctx, v) {
                (Stand | Walk, 0) => last(vec![three(), two(), three_b]),
                (Stand | Walk, 1) => last(vec![six(), two(), three_b]),
                (Stand | Walk, 2) => pre(&[three(), two(), three_b], 2),
                (Stand | Walk, 3) => last(vec![steep(), two(), steep_b]),
                (Crouch, 0) => last(vec![three(), two(), three_b]),
                (Crouch, 1) => at(vec![three(), b2, three()], 2),
                (Crouch, 2) => last(vec![steep(), two(), steep_b]),
                (Step, 0) => last(vec![three_b]),
                (Step, 1) => last(vec![steep_b]),
                _ => None,
            },

            Cmd::Cd => match (ctx, v) {
                (Stand | Walk, 0) => last(vec![three(), two(), three()]),
                (Stand | Walk, 1) => last(vec![six(), two(), three()]),
                (Stand | Walk, 2) => last(vec![steep(), two(), steep()]),
                (Crouch, 0) => last(vec![three(), two(), three()]),
                (Crouch, 1) => last(vec![six(), two(), three()]),
                (Crouch, 2) => last(vec![steep(), two(), steep()]),
                (Step, 0) => last(vec![two(), three()]),
                (Step, 1) => last(vec![six(), two(), three()]),
                (Step, 2) => last(vec![two(), steep()]),
                _ => None,
            },

            Cmd::Gates => match (ctx, v) {
                (Stand | Walk, 0) => last(vec![three(), two(), BotInput { grab: true, ..three() }]),
                (Stand | Walk, 1) => last(vec![steep(), two(), BotInput { grab: true, ..steep() }]),
                _ => None,
            },

            Cmd::CrouchJab => crouch_move(ctx, v, &[a(0, -127), a(0, -90)]),
            Cmd::Tombstone => crouch_move(ctx, v, &[a(90, -90), a(64, -110)]),
            Cmd::Csk => crouch_move(ctx, v, &[a(-90, -90), a(-64, -110)]),

            Cmd::Dgf => match (ctx, v) {
                (Stand | Walk, 0) => { let mut q = vec![two(); 6]; q.push(n()); q.push(a(0, 0)); last(q) }
                (Stand | Walk, 1) => { let mut q = vec![two(); 7]; q.push(n()); q.push(n()); q.push(a(0, 0)); last(q) }
                (Crouch, 0) => last(vec![n(), a(0, 0)]),
                (Crouch, 1) => last(vec![n(), n(), a(0, 0)]),
                _ => None,
            },
            _ => None,
        }
    }

    fn stand_frames(self, v: usize) -> Option<(Vec<BotInput>, usize)> {
        let last = |seq: Vec<BotInput>| { let k = seq.len() - 1; Some((seq, k)) };

        let diag = |x: i8, y: i8, v: usize| -> Option<(Vec<BotInput>, usize)> {
            match v {
                0 => last(vec![s(40 * x, 40 * y), a(54 * x, 54 * y)]),
                1 => last(vec![s(40 * x, 40 * y), s(54 * x, 54 * y), a(64 * x, 64 * y)]),
                2 => last(vec![a(54 * x, 54 * y)]),
                3 if y < 0 => last(vec![s(30 * x, 30 * y), s(50 * x, 50 * y), s(64 * x, 64 * y), a(76 * x, 76 * y)]),
                _ => None,
            }
        };
        match self {
            Cmd::DFtilt => diag(1, -1, v),
            Cmd::DBtilt => diag(-1, -1, v),
            Cmd::UFtilt => diag(1, 1, v),
            Cmd::UBtilt => diag(-1, 1, v),
            Cmd::Btilt => match v { 0 => last(vec![a(-data::T, 0)]), 1 => last(vec![s(-40, 0), a(-64, 0)]), _ => None },
            Cmd::Utilt => match v { 0 => last(vec![a(0, data::T)]), 1 => last(vec![s(0, 40), a(0, 64)]), _ => None },
            Cmd::Ftilt => match v { 0 => last(vec![a(data::T, 0)]), 1 => last(vec![s(40, 0), a(64, 0)]), _ => None },
            Cmd::Dtilt => match v { 0 => last(vec![a(0, -data::T)]), 1 => last(vec![s(0, -40), a(0, -64)]), _ => None },

            Cmd::Lsk => match v {
                0 => last(vec![s(127, 0), n(), a(127, 0)]),
                1 => last(vec![s(127, 0), s(127, 0), n(), n(), a(127, 0)]),
                2 => last(vec![s(127, 0), n(), s(127, 0), a(127, 0)]),
                _ => None,
            },
            _ => None,
        }
    }
}

const CROUCH_PRE: usize = 5;

fn crouch_move(ctx: Ctx, v: usize, presses: &[BotInput]) -> Option<(Vec<BotInput>, usize)> {
    let p = *presses.get(v)?;
    match ctx {

        Ctx::Stand | Ctx::Walk => { let mut q = vec![two(); 8]; q.push(p); let k = q.len() - 1; Some((q, k)) }
        Ctx::Crouch => Some((vec![p], 0)),
        Ctx::Step => None,
    }
}

pub fn lead_of(id: K, variant: usize, ctx: Ctx) -> Option<u32> {
    let c = Cmd::of(id)?;
    let nv = c.n_variants(ctx);
    if nv == 0 { return None; }
    c.frames(variant.min(nv - 1), ctx).map(|(_, k)| k as u32)
}

pub fn steps_for(id: K, variant: usize, ctx: Ctx, crouch_frames: u32, tail: u32) -> (Vec<Step>, u32) {
    let m = data::get(id);
    let mut seq: Vec<BotInput> = Vec::new();
    let mut press_at = 0usize;
    if let Some(c) = Cmd::of(id) {
        let nv = c.n_variants(ctx);
        if nv > 0 {
            if let Some((mut frames, k)) = c.frames(variant.min(nv - 1), ctx) {
                press_at = k;

                if ctx == Ctx::Crouch && matches!(m.how, How::Crouch(..)) && crouch_frames < 6 {
                    let extra = (6 - crouch_frames) as usize;
                    for _ in 0..extra { frames.insert(0, two()); }
                    press_at += extra;
                }
                seq = frames;
            }
        }
    }
    if seq.is_empty() {
        let press = match m.how {
            How::Jab => a(0, 0),
            How::Tilt(x, y) => a(x, y),
            How::Smash(x, y) => BotInput { cstick_x: x, cstick_y: y, ..n() },
            How::Aerial(0, 0) => a(0, 0),
            How::Aerial(x, y) => BotInput { cstick_x: x, cstick_y: y, ..n() },
            How::Special(x, y) => BotInput { special: true, ..s(x, y) },
            How::Grab => BotInput { grab: true, ..n() },

            How::DashA => a(crate::brain::kz::plan::DASH_HOLD, 0),
            _ => a(0, 0),
        };
        seq.push(press);
        press_at = 0;
    }
    let mut steps: Vec<Step> = seq.iter().map(|i| Step::Hold(1, *i)).collect();
    let pressed = seq[press_at];
    let tail_dir = BotInput { attack: false, special: false, grab: false, ..*seq.last().unwrap() };
    match id {

        K::Du | K::RageDrive => steps.push(Step::Hold(14, a(THREE.0, THREE.1))),

        K::Ewgf | K::Wgf | K::SpinDemon => { steps.push(Step::Hold(1, pressed)); steps.push(Step::Hold(1, tail_dir)); }
        K::Nair => {}

        _ if press_at + 1 == seq.len() => steps.push(Step::Hold(1, pressed)),
        _ => {}
    }

    if let Some(ch) = data::chain(id) {
        let mut at = 2u32;
        for &p in ch.presses {
            if p > at { steps.push(Step::Hold(p - at, n())); at = p; }
            steps.push(Step::Hold(2, a(0, 0)));
            at += 2;
        }
    }
    if tail > 0 { steps.push(Step::Hold(tail, n())); }
    (steps, press_at as u32)
}

pub fn cd_frames(variant: usize, ctx: Ctx) -> Option<(Vec<BotInput>, usize)> {
    let nv = Cmd::Cd.n_variants(ctx);
    if nv == 0 { return None; }
    Cmd::Cd.frames(variant.min(nv - 1), ctx)
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct Counts { pub ok: u32, pub fail: u32 }

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct CmdFile { pub variants: Vec<(String, u32)>, pub counts: Vec<(String, Vec<Counts>)>, #[serde(default)] pub buffered: Counts }

#[derive(Clone, Copy, Debug)]
struct Pending { cmd: Cmd, ctx: Ctx, at: u64, variant: usize, before: i32, flags: i32, buffered: bool }

pub const GATE_BONUS: f32 = 0.1;

const WINDOW: u64 = 5;

pub struct CmdCheck {

    variant: Vec<[usize; 4]>,

    counts: Vec<Vec<Vec<Counts>>>,
    fails_in_row: Vec<[u32; 4]>,
    pending: Option<Pending>,

    buffered: Counts,

    pub lat: u64,
}

impl Default for CmdCheck { fn default() -> Self { Self::new() } }

impl CmdCheck {
    pub fn new() -> Self {
        Self {
            variant: vec![[0; 4]; ALL.len()],
            counts: ALL.iter().map(|c| CTXS.iter().map(|x| vec![Counts::default(); c.n_variants(*x)]).collect()).collect(),
            fails_in_row: vec![[0; 4]; ALL.len()],
            pending: None,
            buffered: Counts::default(),
            lat: 0,
        }
    }

    fn path() -> &'static str { "sd:/ultimate/kazuyabot/learned/kazuya_inputs_v36.toml" }

    fn find(name: &str) -> Option<(Cmd, Ctx)> {
        for c in ALL { for x in CTXS { if format!("{}{}", c.name(), x.key()) == name { return Some((c, x)); } } }
        None
    }

    pub fn load() -> Self {
        let mut s = Self::new();
        if let Some(f) = std::fs::read_to_string(Self::path()).ok().and_then(|t| toml::from_str::<CmdFile>(&t).ok()) {
            s.buffered = f.buffered;
            for (name, v) in &f.variants {
                if let Some((c, x)) = Self::find(name) {
                    let nv = c.n_variants(x);
                    if nv > 0 { s.variant[c.idx()][x.idx()] = (*v as usize).min(nv - 1); }
                }
            }
            for (name, row) in &f.counts {
                if let Some((c, x)) = Self::find(name) {
                    let dst = &mut s.counts[c.idx()][x.idx()];
                    for (i, k) in row.iter().enumerate() { if i < dst.len() { dst[i] = *k; } }
                }
            }
        }
        for c in ALL { for x in CTXS { if c.n_variants(x) > 0 { s.variant[c.idx()][x.idx()] = s.best_variant(c, x); } } }
        s
    }

    pub fn save(&self) {
        let mut f = CmdFile { buffered: self.buffered, ..CmdFile::default() };
        for c in ALL {
            for x in CTXS {
                if c.n_variants(x) == 0 { continue; }
                let row = &self.counts[c.idx()][x.idx()];
                if row.iter().all(|k| k.ok + k.fail == 0) && self.variant[c.idx()][x.idx()] == 0 { continue; }
                let key = format!("{}{}", c.name(), x.key());
                f.variants.push((key.clone(), self.variant[c.idx()][x.idx()] as u32));
                f.counts.push((key, row.clone()));
            }
        }

        let path = Self::path().to_string();
        crate::log::run_async(Box::new(move || { if let Ok(t) = toml::to_string(&f) { crate::log::write_async(path, t); } }));
    }

    pub fn variant(&self, c: Cmd, ctx: Ctx) -> usize { self.variant[c.idx()][ctx.idx()] }

    pub fn force_variant(&mut self, c: Cmd, ctx: Ctx, v: usize) { self.variant[c.idx()][ctx.idx()] = v; }

    pub fn expect(&mut self, id: K, at: u64, status_now: i32, ctx: Ctx) {
        if let Some(c) = Cmd::of(id) { self.expect_cmd(c, at, status_now, ctx); }
    }
    pub fn expect_cmd(&mut self, c: Cmd, at: u64, status_now: i32, ctx: Ctx) {
        if c.n_variants(ctx) == 0 { return; }
        self.pending = Some(Pending { cmd: c, ctx, at, variant: self.variant[c.idx()][ctx.idx()], before: status_now, flags: 0, buffered: false });
    }

    pub fn expect_buffered(&mut self, id: K, at: u64, status_now: i32, ctx: Ctx) {
        self.expect(id, at, status_now, ctx);
        if let Some(p) = self.pending.as_mut() { p.buffered = true; }
    }

    pub fn buffer_reliability(&self) -> f32 {
        let k = self.buffered;
        (k.ok as f32 + 1.8) / ((k.ok + k.fail) as f32 + 2.0)
    }

    pub fn note_buffered(&mut self, ok: bool) { if ok { self.buffered.ok += 1 } else { self.buffered.fail += 1 } }

    pub fn cancel(&mut self) { self.pending = None; }
    pub fn pending_cmd(&self) -> Option<Cmd> { self.pending.map(|p| p.cmd) }

    pub fn pending_info(&self) -> Option<(Cmd, u64, bool)> { self.pending.map(|p| (p.cmd, p.at, p.buffered)) }

    pub fn fail_now(&mut self, status: i32, frame: u64) {
        if let Some(p) = self.pending.take() { self.record(p, false, status, frame); }
    }

    pub fn tick(&mut self, status: i32, frame: u64, disturbed: bool, cat4: i32) {
        let Some(mut p) = self.pending else { return };

        let win = p.cmd.window() + self.lat;
        if frame + 4 >= p.at && frame <= p.at + win { p.flags |= cat4; self.pending = Some(p); }
        if frame < p.at { if disturbed { self.pending = None; } return; }
        if p.cmd.expected().contains(&status) { self.record(p, true, status, frame); self.pending = None; return; }
        if disturbed { self.pending = None; return; }
        if frame >= p.at + win { self.record(p, false, status, frame); self.pending = None; }
    }

    fn record(&mut self, p: Pending, ok: bool, got: i32, frame: u64) {

        if tolerant_on() && matches!(p.cmd, Cmd::Ewgf | Cmd::Cd) && p.ctx != Ctx::Step {
            use std::sync::atomic::Ordering::Relaxed;
            if ok { TOL_OK.fetch_add(1, Relaxed); } else { TOL_KO.fetch_add(1, Relaxed); }
            let (o, k) = (TOL_OK.load(Relaxed), TOL_KO.load(Relaxed));
            if !ok || o + k <= 3 || (o + k) % 20 == 0 {
                crate::log!("[kazuyabot] f{} EN LIGNE : input {} ({}{}, directions tenues 2 frames) : {}{} | en ligne : {} réussis / {} essais", frame, p.cmd.name(), p.ctx.name(),
                            if p.buffered { ", bufferisé" } else { "" }, if ok { "sorti".to_string() } else { format!("RATÉ, sorti {} (avant : {}), le jeu a lu : {}", status_name(got), status_name(p.before), cat4_names(p.flags)) },
                            if !tolerant_on() { " -> cette forme rate trop : retour aux inputs habituels" } else { "" }, o, o + k);
            }
            return;
        }
        if p.buffered {
            if ok { self.buffered.ok += 1 } else { self.buffered.fail += 1 }
            let k = self.buffered;
            if ok && k.ok == 1 {
                crate::log!("[kazuyabot] f{} {} bufferisé (stick pendant le lag, bouton sur la première frame libre) : marche", frame, p.cmd.name());
            } else if !ok {
                crate::log!("[kazuyabot] f{} {} bufferisé RATÉ : sorti {} (avant : {}) | le jeu a lu : {} ({} / {} bufferisés réussis)", frame, p.cmd.name(),
                            status_name(got), status_name(p.before), cat4_names(p.flags), k.ok, k.ok + k.fail);
            }
            return;
        }
        let (i, x) = (p.cmd.idx(), p.ctx.idx());
        if p.variant != self.variant[i][x] { return; }
        if self.counts[i][x].len() <= p.variant { self.counts[i][x].resize(p.variant + 1, Counts::default()); }
        let is_macro = p.cmd.macro_variant(p.ctx) == Some(p.variant);
        let Some(c) = self.counts[i][x].get_mut(p.variant) else { return };
        if ok { c.ok += 1; self.fails_in_row[i][x] = 0; } else { c.fail += 1; self.fails_in_row[i][x] += 1; }
        let total = *c;
        if ok && total.ok == 1 {
            crate::log!("[kazuyabot] f{} input {} ({}) : la variante {} marche", frame, p.cmd.name(), p.ctx.name(), p.variant);
        }
        if is_macro && (total.ok + total.fail <= 3 || !ok) {
            crate::log!("[kazuyabot] f{} TA MACRO {} ({}) : {} ({} / {})", frame, p.cmd.name(), p.ctx.name(), if ok { "sortie" } else { "RATÉE" }, total.ok, total.ok + total.fail);
        }
        if !ok {
            crate::log!("[kazuyabot] f{} input {} RATÉ ({}, variante {}) : sorti {} (avant : {}) | le jeu a lu : {}", frame, p.cmd.name(),
                        p.ctx.name(), p.variant, status_name(got), status_name(p.before), cat4_names(p.flags));
            if p.cmd == Cmd::Ewgf && got == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2 {
                crate::log!("[kazuyabot]   -> WGF au lieu d'EWGF : {}", if p.flags & 0x2000 != 0 {
                    "le jeu a vu le 623 strict, mais le coup est parti plus tard (état de départ)"
                } else if p.flags & 0x10000 != 0 {
                    "le jeu a vu 623+A mais pas strict : A hors de la fenêtre de 3 frames du bas-avant"
                } else { "le jeu n'a pas associé A à la commande (crouch dash parti, puis A)" });
            }
        }

        let best = self.best_variant(p.cmd, p.ctx);
        if best != self.variant[i][x] {
            crate::log!("[kazuyabot] input {} ({}) : variante {} ({:.0} %) -> variante {} ({:.0} %)", p.cmd.name(), p.ctx.name(), self.variant[i][x],
                        self.mean(p.cmd, p.ctx, self.variant[i][x]) * 100.0, best, self.mean(p.cmd, p.ctx, best) * 100.0);
            self.variant[i][x] = best;
            self.fails_in_row[i][x] = 0;
        }
    }

    fn mean(&self, c: Cmd, ctx: Ctx, v: usize) -> f32 {

        let prior = if c.macro_variant(ctx) == Some(v) { if c.macro_is_fast(ctx) { 0.9 } else { 0.5 } } else { 0.6 };
        let k = self.counts[c.idx()][ctx.idx()].get(v).copied().unwrap_or_default();
        (k.ok as f32 + prior) / ((k.ok + k.fail) as f32 + 1.0)
    }

    pub fn macro_installed(&mut self, c: Cmd, ctx: Ctx) {
        let Some(v) = c.macro_variant(ctx) else { return };
        let row = &mut self.counts[c.idx()][ctx.idx()];
        if row.len() <= v { row.resize(v + 1, Counts::default()); }
        row[v] = Counts::default();
        self.variant[c.idx()][ctx.idx()] = v;
        self.fails_in_row[c.idx()][ctx.idx()] = 0;
    }

    fn best_variant(&self, c: Cmd, ctx: Ctx) -> usize {
        let nv = c.n_variants(ctx);
        let cur = self.variant[c.idx()][ctx.idx()];

        let tried = |v: usize| self.counts[c.idx()][ctx.idx()].get(v).map_or(false, |k| k.ok + k.fail > 0);
        let proven_gated = (0..nv).any(|v| c.gated_shape(v, ctx) && tried(v) && self.mean(c, ctx, v) >= 0.6);

        let never_failed = |v: usize| self.counts[c.idx()][ctx.idx()].get(v).map_or(false, |k| k.ok > 0 && k.fail == 0);
        let _ = (proven_gated, never_failed);

        let score = |v: usize| {
            let m = self.mean(c, ctx, v);
            if c == Cmd::Ewgf && ctx == Ctx::Crouch && v == 5 && !tried(v) { return 0.95; }
            if c.gated_shape(v, ctx) { m - 0.25 } else { m }
        };
        let mut best = (cur, score(cur));
        for v in 0..nv {
            let m = score(v);
            if m > best.1 + 1e-4 || (v < best.0 && (m - best.1).abs() <= 1e-4) { best = (v, m); }
        }
        best.0
    }

    pub fn reliability(&self, id: K, ctx: Ctx) -> f32 {
        match Cmd::of(id) {
            None => 1.0,

            Some(Cmd::RageDrive) => {
                let own = self.cmd_reliability(Cmd::RageDrive, ctx);
                let v = self.variant[Cmd::RageDrive.idx()][ctx.idx()];
                let n = self.counts[Cmd::RageDrive.idx()][ctx.idx()].get(v).map_or(0, |k| k.ok + k.fail);
                if n < 5 { own.max(self.cmd_reliability(Cmd::Du, ctx)) } else { own }
            }
            Some(c) => self.cmd_reliability(c, ctx),
        }
    }
    pub fn cmd_reliability(&self, c: Cmd, ctx: Ctx) -> f32 {
        let row = &self.counts[c.idx()][ctx.idx()];
        let v = self.variant[c.idx()][ctx.idx()];
        let Some(k) = row.get(v) else { return 0.0 };
        let rel = |k: &Counts| (k.ok as f32 + 1.0) / (k.ok as f32 + k.fail as f32 + 1.5);

        if k.ok + k.fail == 0 && c.gated_shape(v, ctx) {
            let other = [Ctx::Stand, Ctx::Walk].iter().filter(|x| **x != ctx)
                .filter_map(|x| self.counts[c.idx()][x.idx()].get(v)).filter(|k| k.ok + k.fail > 0).map(rel).fold(0.0f32, f32::max);
            return other.max(0.8);
        }
        rel(k)
    }

    pub fn attempts(&self, c: Cmd, ctx: Ctx) -> (u32, u32) {
        let row = &self.counts[c.idx()][ctx.idx()];
        let tries = row.iter().map(|k| k.ok + k.fail).sum();
        let ok = row.get(self.variant[c.idx()][ctx.idx()]).map_or(0, |k| k.ok);
        (tries, ok)
    }

    pub fn summary(&self) -> String {
        let mut out = Vec::new();
        for c in ALL {
            for x in CTXS {
                let row = &self.counts[c.idx()][x.idx()];
                let Some(k) = row.get(self.variant[c.idx()][x.idx()]) else { continue };
                if k.ok + k.fail == 0 { continue; }
                out.push(format!("{}{} {}/{}", c.name(), if x == Ctx::Stand { "".to_string() } else { format!(" ({})", x.name()) }, k.ok, k.ok + k.fail));
            }
        }
        out.join(", ")
    }
}

pub fn cat4_names(f: i32) -> String {
    let named: [(i32, &str); 17] = [
        (0x2000, "623 strict (EWGF)"), (0x10000, "623+A"), (0x4000, "623+A tenu"), (0x8000, "623+bouton tenu"), (0x1000, "623 (sans bouton)"),
        (0x2000000, "6N6+A"), (0x10, "6N6"), (0x20, "4N4"), (0x4000000, "323+grab"),
        (0x80000, "1"), (0x20000, "2"), (0x40000, "3"), (0x200000, "4"), (0x100000, "6"), (0x1000000, "7"), (0x400000, "8"), (0x800000, "9"),
    ];
    let v: Vec<&str> = named.iter().filter(|(k, _)| f & k != 0).map(|(_, n)| *n).collect();
    if v.is_empty() { "rien".to_string() } else { v.join(" ") }
}

pub fn status_name(s: i32) -> String {
    let more: [(i32, &str); 26] = [
        (*FIGHTER_STATUS_KIND_ESCAPE_AIR, "airdodge"), (*FIGHTER_STATUS_KIND_THROWN, "lancé (grab)"), (*FIGHTER_STATUS_KIND_DAMAGE_FLY, "éjecté"),
        (*FIGHTER_STATUS_KIND_DAMAGE_AIR, "touché en l'air"), (*FIGHTER_STATUS_KIND_DAMAGE, "touché"), (*FIGHTER_STATUS_KIND_PASSIVE_FB, "tech roll"),
        (*FIGHTER_STATUS_KIND_PASSIVE, "tech"), (*FIGHTER_STATUS_KIND_CLIFF_ATTACK, "attaque du rebord"), (*FIGHTER_STATUS_KIND_CLIFF_CLIMB, "relevé du rebord"),
        (*FIGHTER_STATUS_KIND_CAPTURE_PULLED, "attrapé"), (*FIGHTER_STATUS_KIND_CAPTURE_WAIT, "attrapé"), (*FIGHTER_STATUS_KIND_DEMON_DIVED, "attrapé (Kazuya)"),
        (*FIGHTER_STATUS_KIND_THROW, "lancer"), (*FIGHTER_STATUS_KIND_SPECIAL_N, "spécial neutre"), (*FIGHTER_STATUS_KIND_SPECIAL_S, "spécial côté"),
        (*FIGHTER_STATUS_KIND_SPECIAL_HI, "up B"), (*FIGHTER_STATUS_KIND_SPECIAL_LW, "bas B"), (*FIGHTER_STATUS_KIND_FALL_SPECIAL, "chute spéciale"),
        (*FIGHTER_STATUS_KIND_JUMP, "saut"), (*FIGHTER_STATUS_KIND_JUMP_AERIAL, "double saut"), (*FIGHTER_STATUS_KIND_FALL, "chute"),
        (*FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_CATCH, "heaven's door (prise)"), (*FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_GROUND, "heaven's door (plaqué)"),
        (*FIGHTER_STATUS_KIND_CATCH_PULL, "grab (tient)"),
        (*FIGHTER_STATUS_KIND_SQUAT_F, "accroupi (rampe en avant)"), (*FIGHTER_STATUS_KIND_SQUAT_B, "accroupi (rampe en arrière)"),
    ];
    if let Some((_, n)) = more.iter().find(|(k, _)| *k == s) { return n.to_string(); }
    let named: [(i32, &str); 53] = [
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP, "crouch dash"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, "WGF"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F, "EWGF"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2L, "dragon uppercut"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S, "spinning demon"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_1, "tombstone"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2, "crouch jab"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_3, "crouch spin kick"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_4, "demon god fist"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_1, "left splits kick"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_2, "uftilt"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_3, "dftilt"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_4, "dbtilt"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_5, "btilt"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_6, "ubtilt"), (*FIGHTER_DEMON_STATUS_KIND_CATCH_COMMAND, "gates of hell"),
        (*FIGHTER_DEMON_STATUS_KIND_WALK_BACK, "marche arrière"), (*FIGHTER_DEMON_STATUS_KIND_WALK_BRAKE_BACK, "fin de marche arrière"),
        (*FIGHTER_DEMON_STATUS_KIND_DASH_BACK, "backdash"), (*FIGHTER_DEMON_STATUS_KIND_TURN_AUTO, "demi-tour auto"),
        (*FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO, "demi-tour accroupi"), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_COMBO, "10-hit combo"),
        (*FIGHTER_DEMON_STATUS_KIND_ATTACK_LW3_CANCEL, "dtilt annulé"),
        (*FIGHTER_STATUS_KIND_ATTACK_HI3, "utilt"), (*FIGHTER_STATUS_KIND_ATTACK_S3, "ftilt"), (*FIGHTER_STATUS_KIND_ATTACK_LW3, "dtilt"),
        (*FIGHTER_STATUS_KIND_ATTACK, "jab"), (*FIGHTER_STATUS_KIND_ATTACK_DASH, "dash attack"),
        (*FIGHTER_STATUS_KIND_ATTACK_LW4_START, "dsmash"), (*FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, "dsmash (charge)"),
        (*FIGHTER_STATUS_KIND_ATTACK_HI4_START, "usmash"), (*FIGHTER_STATUS_KIND_ATTACK_S4_START, "fsmash"),
        (*FIGHTER_STATUS_KIND_SQUAT, "accroupi"), (*FIGHTER_STATUS_KIND_SQUAT_WAIT, "accroupi"), (*FIGHTER_STATUS_KIND_SQUAT_RV, "relevé d'accroupi"),
        (*FIGHTER_STATUS_KIND_WAIT, "attente"), (*FIGHTER_STATUS_KIND_OTTOTTO, "vacille au bord"), (*FIGHTER_STATUS_KIND_OTTOTTO_WAIT, "vacille au bord"), (*FIGHTER_STATUS_KIND_WALK, "marche"), (*FIGHTER_STATUS_KIND_WALK_BRAKE, "fin de marche"),
        (*FIGHTER_STATUS_KIND_DASH, "dash"), (*FIGHTER_STATUS_KIND_RUN, "course"), (*FIGHTER_STATUS_KIND_TURN_DASH, "dash retourné"),
        (*FIGHTER_STATUS_KIND_TURN, "demi-tour"), (*FIGHTER_STATUS_KIND_JUMP_SQUAT, "jumpsquat"),
        (*FIGHTER_STATUS_KIND_ESCAPE, "esquive sur place"), (*FIGHTER_STATUS_KIND_ESCAPE_F, "roll avant"), (*FIGHTER_STATUS_KIND_ESCAPE_B, "roll arrière"),
        (*FIGHTER_STATUS_KIND_GUARD, "bouclier"), (*FIGHTER_STATUS_KIND_GUARD_ON, "bouclier"), (*FIGHTER_STATUS_KIND_LANDING, "atterrissage"),
        (*FIGHTER_STATUS_KIND_CATCH, "grab"), (*FIGHTER_STATUS_KIND_ATTACK_AIR, "aerial"),
    ];
    named.iter().find(|(k, _)| *k == s).map(|(_, n)| n.to_string()).unwrap_or_else(|| format!("statut {s:#x}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ewgf_presses_a_on_the_down_forward_frame() {

        let (frames, k) = Cmd::Ewgf.frames(0, Ctx::Stand).unwrap();
        assert_eq!(k, 2);
        assert!(frames[k].attack && frames[k].stick_x > 0 && frames[k].stick_y < 0, "A + bas-avant");
        assert!(frames[0].stick_x > 0 && frames[0].stick_y < 0, "bas-avant d'abord (323)");
        assert!(frames[1].stick_y < -100 && frames[1].stick_x == 0, "puis bas");

        for (c, x) in [(Cmd::Ewgf, Ctx::Stand), (Cmd::Ewgf, Ctx::Crouch), (Cmd::Wgf, Ctx::Stand), (Cmd::Du, Ctx::Stand), (Cmd::SpinDemon, Ctx::Stand), (Cmd::Cd, Ctx::Stand), (Cmd::Cd, Ctx::Crouch), (Cmd::Gates, Ctx::Stand)] {
            let (f0, k0) = c.frames(0, x).unwrap();
            assert!(f0[k0].stick_x == 90 && f0[k0].stick_y == -90, "{} ({}) : variante 0 en pleine diagonale", c.name(), x.name());

            let last = if (c, x) == (Cmd::Ewgf, Ctx::Crouch) { c.n_synth(x) - 2 } else { c.n_synth(x) - 1 };
            let (f, k) = c.frames(last, x).unwrap();
            assert!(f[k].stick_x == 53 && f[k].stick_y == -114, "{} ({}) : dernière variante = ton bas-avant", c.name(), x.name());
            assert_eq!(k, k0, "{} : même vitesse que la variante 0", c.name());
        }

        let (f1, _) = Cmd::Ewgf.frames(1, Ctx::Stand).unwrap();
        assert!(f1[0].stick_x > 0 && f1[0].stick_x < 100 && f1[0].stick_y == 0);

        assert_eq!(Cmd::Ewgf.n_variants(Ctx::Step), 0);
        assert!(Cmd::Wgf.n_variants(Ctx::Step) > 0 && Cmd::Du.n_variants(Ctx::Step) > 0 && Cmd::RageDrive.n_variants(Ctx::Step) > 0);
    }
    #[test]
    fn ewgf_variants_cover_the_timing_window() {

        let (f1, k1) = Cmd::Ewgf.frames(2, Ctx::Stand).unwrap();
        assert_eq!(k1, CROUCH_PRE + 2);
        assert!(f1[..CROUCH_PRE].iter().all(|i| i.stick_y < -100 && i.stick_x == 0 && !i.attack));
        assert!(f1[k1].attack && f1[k1].stick_x > 0 && f1[k1].stick_y < 0, "A sur le bas-avant final");

        let (f3, k3) = Cmd::Ewgf.frames(3, Ctx::Stand).unwrap();
        assert!(!f3[k3 - 1].attack && f3[k3 - 1].stick_x > 0 && f3[k3].attack);

        let (f5, k5) = Cmd::Ewgf.frames(5, Ctx::Stand).unwrap();
        assert!(f5[k5 - 1].attack && f5[k5 - 1].stick_y < -100 && !f5[k5].attack && f5[k5].stick_x > 0);

        let (fc, kc) = Cmd::Ewgf.frames(0, Ctx::Crouch).unwrap();
        assert_eq!(kc, 2);
        assert!(fc[0].stick_x > 0 && fc[1].stick_x == 0 && fc[2].attack);
        assert!(Cmd::Ewgf.n_variants(Ctx::Stand) >= 7 && Cmd::Ewgf.n_variants(Ctx::Crouch) >= 5);

        let (fd, kd) = Cmd::Du.frames(0, Ctx::Stand).unwrap();
        assert!(fd[kd].attack && !fd[kd - 1].attack && fd[kd - 2].stick_x > 0 && fd[kd - 3].stick_x == 0, "A deux frames après le bas-avant");
        let (steps, _) = steps_for(K::RageDrive, 0, Ctx::Stand, 0, 0);
        let held = steps.iter().map(|s| match s { Step::Hold(n, i) if i.attack => *n, _ => 0 }).sum::<u32>();
        assert!(held >= 10, "A tenu : {held}");
    }
    #[test]
    fn ftilt_from_walk_never_makes_a_6n6() {

        let (f, k) = Cmd::Ftilt.frames(0, Ctx::Walk).unwrap();
        assert!(f.iter().take(k).all(|i| i.stick_x != 0 || i.stick_y != 0), "pas de neutre avant le ftilt");
    }
    #[test]
    fn crouch_moves_wait_for_six_frames() {
        let (steps, press) = steps_for(K::CrouchJab, 0, Ctx::Stand, 0, 0);
        assert!(press >= 6, "6 frames d'accroupi avant le coup");
        let (_, press2) = steps_for(K::CrouchJab, 0, Ctx::Crouch, 8, 0);
        assert_eq!(press2, 0, "déjà accroupi : coup tout de suite");
        let (_, press3) = steps_for(K::CrouchJab, 0, Ctx::Crouch, 2, 0);
        assert_eq!(press3, 4, "accroupi depuis 2 frames : on complète jusqu'à 6");
        assert!(matches!(steps[0], Step::Hold(1, i) if i.stick_y == -127 && !i.attack));
    }
    #[test]
    fn no_standing_tilt_from_crouch_or_crouch_dash() {
        assert_eq!(Cmd::DFtilt.n_variants(Ctx::Crouch), 0);
        assert_eq!(Cmd::Btilt.n_variants(Ctx::Step), 0);
        assert_eq!(Cmd::Ewgf.n_variants(Ctx::Step), 0);

        let (f, k) = Cmd::Btilt.frames(0, Ctx::Walk).unwrap();
        assert!(f[0] == n() && f[k].attack);
    }
    #[test]
    fn keeps_the_variant_that_works_best() {
        let mut c = CmdCheck::new();

        c.expect(K::Ewgf, 0, 0, Ctx::Stand);
        for f in 0..=WINDOW { c.tick(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, f, false, 0x10000); }

        assert_eq!(c.variant(Cmd::Ewgf, Ctx::Stand), 1, "raté -> variante suivante");
        assert_eq!(c.variant(Cmd::Ewgf, Ctx::Crouch), 0, "les autres contextes ne bougent pas");

        for k in 1..4u64 {
            c.expect(K::Ewgf, k * 20, 0, Ctx::Stand);
            c.tick(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F, k * 20 + 1, false, 0x2000);
        }
        assert_eq!(c.variant(Cmd::Ewgf, Ctx::Stand), 1);
        assert!(c.reliability(K::Ewgf, Ctx::Stand) > 0.6);

        c.expect(K::Ewgf, 200, 0, Ctx::Stand);
        for f in 0..=WINDOW { c.tick(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, 200 + f, false, 0x10000); }
        assert_eq!(c.variant(Cmd::Ewgf, Ctx::Stand), 1);
        assert_eq!(c.reliability(K::DFtilt1, Ctx::Crouch), 0.0, "impossible accroupi");

        c.expect(K::Du, 300, 0, Ctx::Stand);
        for f in 0..6 { c.tick(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, 300 + f, false, 0x10000); }
        c.tick(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2L, 307, false, 0x4000);
        assert!(c.reliability(K::Du, Ctx::Stand) > 0.6);
    }
    #[test]
    fn v368_online_the_verdict_waits_for_the_input_delay() {

        let mut c = CmdCheck::new();
        c.lat = 5;
        c.expect(K::Ewgf, 100, 0, Ctx::Stand);
        for f in 100..107u64 { c.tick(*FIGHTER_STATUS_KIND_WAIT, f, false, 0); }
        assert!(c.pending_cmd().is_some(), "pas de verdict avant que le jeu ait pu lire l'input");
        c.tick(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F, 107, false, 0x2000);
        assert_eq!(c.variant(Cmd::Ewgf, Ctx::Stand), 0, "sorti avec le délai : réussi, la variante reste");
        assert!(c.reliability(K::Ewgf, Ctx::Stand) > 0.6);

        let mut c = CmdCheck::new();
        c.expect(K::Ewgf, 100, 0, Ctx::Stand);
        for f in 100..=100 + WINDOW { c.tick(*FIGHTER_STATUS_KIND_WAIT, f, false, 0); }
        assert!(c.pending_cmd().is_none(), "hors ligne : verdict à la fin de la fenêtre normale");
    }
    #[test]
    fn v50_gated_ewgf_input_comes_first_but_proven_inputs_stay() {

        let mut c = CmdCheck::new();
        let (e, st, wk) = (Cmd::Ewgf.idx(), Ctx::Stand.idx(), Ctx::Walk.idx());
        assert!(Cmd::Ewgf.gated_shape(3, Ctx::Stand) && Cmd::Ewgf.gated_shape(4, Ctx::Walk) && Cmd::Ewgf.gated_shape(1, Ctx::Crouch));
        assert!(!Cmd::Ewgf.gated_shape(0, Ctx::Stand) && !Cmd::Ewgf.gated_shape(6, Ctx::Stand) && !Cmd::Du.gated_shape(0, Ctx::Stand));
        c.counts[e][st][0] = Counts { ok: 20, fail: 2 };
        for v in 0..3 { c.counts[e][wk][v] = Counts { ok: 0, fail: 1 }; }
        c.counts[e][wk][3] = Counts { ok: 15, fail: 2 };

        assert_eq!(c.best_variant(Cmd::Ewgf, Ctx::Stand), 0);

        assert_eq!(c.best_variant(Cmd::Ewgf, Ctx::Walk), 3);

        c.counts[e][st][3] = Counts { ok: 1, fail: 0 };
        assert_eq!(c.best_variant(Cmd::Ewgf, Ctx::Stand), 0);

        assert_eq!(c.best_variant(Cmd::Ewgf, Ctx::Crouch), 5);
    }
}
