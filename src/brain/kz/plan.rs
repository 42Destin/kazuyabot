
use crate::brain::phases::Step;
use crate::brain::kz::cmd::{self, Ctx};
use crate::brain::kz::data::{self, stats as ks, How, K, KHit, KMove, Kind};
use crate::brain::kz::routes::{self, Spot};
use crate::brain::moves::{Hit, Rect};
use crate::brain::physics::{self, Body, Launch};
use crate::brain::planner::{self, OppState, World, HORIZON};
use crate::input::BotInput;

pub const MAX_PLAN_FRAMES: u32 = 66;

pub static DEADLINE_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);
pub const DECISION_BUDGET_US: u64 = 4000;
pub fn now_us() -> u64 { (unsafe { skyline::nn::os::GetSystemTick() }) / 19 }
pub fn over_budget() -> bool { now_us() > DEADLINE_US.load(std::sync::atomic::Ordering::Relaxed) }

pub fn start_budget() { DEADLINE_US.store(now_us().saturating_add(DECISION_BUDGET_US), std::sync::atomic::Ordering::Relaxed); }
const KILL_VALUE: f32 = 1000.0;

pub const LIKELY_KILL_VALUE: f32 = 300.0;
const FOLLOWUP_DISCOUNT: f32 = 0.85;

pub const CRUMPLE_FRAMES: u32 = 30;

pub const MIN_DEPTH: f32 = 1.5;

#[derive(Clone, Copy, Debug)]
pub struct Halt { pub stand_at: u32, pub stand_rel: f32, pub stand_m: usize, pub crouch_at: u32, pub crouch_rel: f32, pub crouch_m: usize,

    pub stand_n: u32, pub crouch_n: u32,

    pub cdc_down: i8,

    pub inf: Option<(u32, u32, i8, i8)> }
impl Default for Halt {
    fn default() -> Self { Self { stand_at: 4, stand_rel: 0.5, stand_m: 2, crouch_at: 4, crouch_rel: 0.6, crouch_m: 0, stand_n: 1, crouch_n: 1, cdc_down: -127, inf: None } }
}

pub const HALT_MIN_REL: f32 = 0.45;
impl Halt {

    pub fn stop_at(&self, s: u32, crouch: bool) -> Option<u32> {
        let (at, rel, nn) = if crouch { (self.crouch_at, self.crouch_rel, self.crouch_n) } else { (self.stand_at, self.stand_rel, self.stand_n) };
        (s + 1 + nn <= at && rel >= HALT_MIN_REL).then_some(at)
    }
    fn neutral(&self, crouch: bool) -> u32 { if crouch { self.crouch_n } else { self.stand_n } }

    pub fn cdc_at(&self) -> u32 { match self.inf { Some((lag, nn, _, _)) => 1 + lag + nn, None => self.crouch_at } }

    pub fn cdc_pre(&self) -> u32 { match self.inf { Some((lag, nn, _, _)) => 3 + lag + nn, None => self.crouch_at + crate::brain::kz::early_hold(self.crouch_m) } }
}

#[derive(Clone, Copy, Debug)]
pub struct DjModel { pub delay: u32, pub vy: f32, pub c_delay: u32, pub c_vy: f32,

    pub c_vx: f32 }
impl Default for DjModel {
    fn default() -> Self {
        Self { delay: ks::DJ_DELAY, vy: ks::DOUBLE_JUMP_VY, c_delay: ks::DJC_DELAY, c_vy: (2.0 * ks::GRAVITY * ks::DJC_HEIGHT).sqrt(), c_vx: ks::AIR_SPEED }
    }
}
impl DjModel {

    pub fn c_apex(&self) -> u32 { self.c_delay + (self.c_vy / ks::GRAVITY).ceil() as u32 }
}

pub fn step_free_in(s: u32, h: &Halt, crouch: bool) -> u32 {
    match h.stop_at(s, crouch) { Some(at) => at - s, None => (data::cd::END - 1).saturating_sub(s) }
}

#[derive(Clone, Copy, Debug)]
pub struct KBot {
    pub x: f32, pub y: f32, pub vx: f32, pub vy: f32,
    pub facing: f32,
    pub grounded: bool,
    pub has_dj: bool,

    pub busy: u32,
    pub in_shield: bool,

    pub crouch_frames: u32,

    pub rage: bool,

    pub wings_ok: bool,

    pub ctx: Option<Ctx>,

    pub step_frame: u32,

    pub dashing: bool,

    pub cj_reps: u32,

    pub repeat_in: u32,

    pub smash_ok: bool,

    pub buffer_ok: bool,

    pub early_ok: bool,

    pub jump_k: u32,

    pub jump_held: bool,

    pub lsk_risk: bool,

    pub air_k: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ap { Wait, Walk, Dash, ShortHop, FullHop, DoubleJump, Drift, Cd, Ferps,

    Djc,

    Rep,

    Cdc,

    DashJump(u8),

    Idj,

    JumpLate(u8, bool),

    DashFull(u8),

    Rar(u8),

    TurnJump(u8),

    FullFF(u8) }

pub fn ff_parts(d: u8) -> (u32, u32) { if d >= 100 { (0, (d - 100) as u32) } else { (d as u32, 0) } }

impl Ap {
    pub fn name(self) -> &'static str {
        match self {
            Ap::Wait => "sur place", Ap::Walk => "en marchant", Ap::Dash => "en dash", Ap::ShortHop => "short hop",
            Ap::FullHop => "saut complet", Ap::DoubleJump => "double saut", Ap::Drift => "en l'air", Ap::Cd => "crouch dash",
            Ap::Ferps => "Ferps tech", Ap::Rep => "crouch jab répété", Ap::Cdc => "crouch dash cancel",
            Ap::DashJump(_) => "dash puis saut", Ap::Idj => "IDJ (double saut instantané)", Ap::Djc => "double saut + aerial (DJC)",
            Ap::JumpLate(_, true) => "saut complet retardé", Ap::JumpLate(_, false) => "short hop retardé",
            Ap::DashFull(_) => "dash puis saut complet", Ap::Rar(_) => "RAR (demi-tour puis saut)",
            Ap::TurnJump(_) => "demi-tour sur place puis saut complet",
            Ap::FullFF(0) => "saut complet, fastfall, aerial", Ap::FullFF(d) if d >= 100 => "saut complet retardé, fastfall, aerial",
            Ap::FullFF(_) => "dash, saut complet, fastfall, aerial",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct KCand {
    pub ap: Ap,
    pub dir: f32,
    pub mv: K,
    pub facing: f32,

    pub wait: u32,

    pub press: u32,
    pub hit_frame: u32,
    pub value: f32,
    pub kills: bool,

    pub ctx: Ctx,

    pub aux: u32,

    pub land: u32,

    pub ff: u32,

    pub end: u32,

    pub gap: f32,

    pub pred: Option<[f32; 4]>,
}

pub struct Know<'a> {

    pub root_max_wait: u32,

    pub cj_pairs: bool,

    pub inf_min: f32,

    pub pct_links: &'a dyn Fn(K, K, f32) -> f32,

    pub reliab: &'a dyn Fn(K, Ctx) -> f32,

    pub links: &'a dyn Fn(K, K) -> f32,

    pub reach_fix: &'a dyn Fn(K) -> f32,
    pub stale: &'a dyn Fn(K) -> f32,
    pub dx: &'a dyn Fn(K) -> f32,

    pub lead: &'a dyn Fn(K, Ctx) -> u32,

    pub cd: &'a dyn Fn(u32) -> f32,

    pub size: (f32, f32),

    pub cdc_wait: u32,

    pub cdc_from: u32,
    pub cdc_rel: f32,

    pub landing_keeps: bool,

    pub halt: Halt,

    pub cj_link: f32,

    pub para: Option<(u32, u32)>,

    pub buffer_rel: f32,

    pub dj: DjModel,

    pub facts: crate::brain::matchup::ComboFacts,

    pub calib: &'a dyn Fn(K, bool) -> f32,

    pub fh_scale: f32,

    pub low_h: f32,

    pub lift: [f32; 5],

    pub sweet_margin: f32,

    pub dash_nair: bool,

    pub demo: Option<(i32, u32, u32)>,

    pub demo_ff: i32,

    pub ferps_ok: bool,
}

type Path = [(f32, f32, bool); HORIZON];

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Fp { pub nair: u32, pub ff: u32 }

fn ferps_target(b: &KBot, o: &OppState, w: &World) -> Option<f32> {
    if !b.grounded || !b.has_dj || b.ctx.is_none() { return None; }
    let mut best: Option<f32> = None;
    for &(py, x0, x1) in &w.plats[..w.n_plats.min(4)] {
        if py < b.y + 8.0 || py > b.y + 45.0 { continue; }
        if o.x < x0 - 6.0 || o.x > x1 + 6.0 || (o.y - py).abs() > 22.0 { continue; }
        if best.map_or(true, |y| py < y) { best = Some(py); }
    }
    best
}

fn bot_path(b: &KBot, ap: Ap, dir: f32, w: &World, k: &Know, ferps_y: f32) -> (Path, Fp) {
    let mut out = [(b.x, b.y, !b.grounded); HORIZON];
    let (mut x, mut y, mut vx, mut vy) = (b.x, b.y, b.vx, b.vy);
    let mut air = !b.grounded;
    let mut fp = Fp::default();
    let mut apex_seen = false;
    let mut fastfall = false;

    let mut hover = 0u32;
    let mut dj_vy = 0.0f32;

    let mut rise: Option<usize> = if !b.grounded && b.jump_k > 0 && (b.jump_k as usize) < ks::FULL_HOP_RISE.len() { Some(b.jump_k as usize) } else { None };

    let mut walk_v = if b.ctx == Some(Ctx::Walk) && b.vx * dir > 0.0 { b.vx.abs().min(ks::WALK_MAX) } else { 0.0 };

    let takeoff_vx = |carry: f32| -> f32 { (carry * 0.73).clamp(-1.3, 1.3) };
    let in_step = b.ctx == Some(Ctx::Step);

    let ferps_late = if ap == Ap::Ferps { ferps_late(b, k, ferps_y) } else { 0 };

    let ferps_rar = ap == Ap::Ferps && dir != 0.0;
    let dj_at = ks::JUMP_SQUAT + 1 + ferps_late + if ferps_rar { FERPS_RAR + 1 } else { 0 };

    let dash_ap = matches!(ap, Ap::Dash | Ap::DashJump(_) | Ap::DashFull(_) | Ap::Rar(_)) || matches!(ap, Ap::FullFF(d) if d > 0 && d < 100);
    let mut carry = if b.grounded && !in_step && !b.dashing && !dash_ap && (matches!(ap, Ap::Wait | Ap::TurnJump(_)) || b.vx * dir < 0.0 || dir == 0.0) { b.vx } else { 0.0 };

    let (mut gsp, mut last_gs) = (0.0f32, 0.0f32);
    for (t, slot) in out.iter_mut().enumerate() {
        let t = t as u32;
        if !air && carry.abs() > 0.01 {
            let nx = x + carry;
            if w.on_floor(nx, y) { x = nx; }
            carry = if carry > 0.0 { (carry - ks::TRACTION).max(0.0) } else { (carry + ks::TRACTION).min(0.0) };
        }

        let hold = b.busy + if b.in_shield && matches!(ap, Ap::Walk | Ap::Dash) { ks::SHIELD_DROP } else { 0 };
        let free = t >= hold;
        let k0 = t.saturating_sub(hold);

        let mut just_off = false;
        match ap {

            Ap::Wait | Ap::Cd if !air && in_step => {
                let f = b.step_frame + k0 + 1;
                let stop = if ap == Ap::Cd { data::cd::LEN } else { k.halt.stop_at(b.step_frame, false).unwrap_or(data::cd::LEN) };
                if f <= stop.min(data::cd::LEN) {
                    let nx = x + dir * (k.cd)(f);
                    if w.on_floor(nx, y) { x = nx; }
                }
            }
            Ap::Wait if !air => {}

            Ap::Rep if !air => { if b.cj_reps >= 2 { let nx = x - b.facing.signum() * 1.0; if w.on_floor(nx, y) { x = nx; } } }

            Ap::Cdc if !air => {
                let s0 = cdc_start(b, k).saturating_sub(2);
                let f = t as i64 - (s0 as i64 + 1);
                if f >= 1 && f as u32 <= k.halt.cdc_at() {
                    let nx = x + dir * (k.cd)(f as u32);
                    if w.on_floor(nx, y) { x = nx; }
                }
            }

            Ap::DashJump(d) | Ap::DashFull(d) | Ap::FullFF(d) if !air && free => {

                let (dn, wn) = if matches!(ap, Ap::FullFF(_)) { ff_parts(d) } else { (d as u32, 0) };
                let d = dn + wn;
                let full = matches!(ap, Ap::DashFull(_) | Ap::FullFF(_));
                if k0 < wn {}
                else if k0 < d { x += dir * ks::INITIAL_DASH; gsp = ks::INITIAL_DASH; }
                else if k0 < d + ks::JUMP_SQUAT { x += dir * gsp; last_gs = gsp; gsp = (gsp - JS_TRACTION).max(0.0); }
                else if k0 == d + ks::JUMP_SQUAT {
                    air = true;
                    if full { rise = Some(0); vy = 0.0; } else { vy = ks::SHORT_HOP_VY; }
                    vx = dir * (last_gs * 0.73).min(1.3);
                    just_off = true;
                }
                if !air && !w.on_floor(x, y) { air = true; vx = dir * ks::AIR_SPEED; vy = 0.0; }
            }

            Ap::Rar(d) if !air && free => {
                let d = d as u32;
                let v = if d > 0 { ks::INITIAL_DASH * 0.8 } else { 0.0 };
                if k0 < d { x += dir * ks::INITIAL_DASH; }
                else if k0 < d + 1 + ks::JUMP_SQUAT { x += dir * v; }
                else if k0 == d + 1 + ks::JUMP_SQUAT { air = true; rise = Some(0); vy = 0.0; vx = dir * v.min(1.3); }
                if !air && !w.on_floor(x, y) { air = true; vx = dir * ks::AIR_SPEED; vy = 0.0; }
            }

            Ap::TurnJump(d) if !air && free => {
                let d = d as u32;
                if k0 == d { x += dir * ks::INITIAL_DASH; }
                else if k0 > d && k0 < d + 1 + ks::JUMP_SQUAT { x += dir * 0.5; }
                if k0 == d + 1 + ks::JUMP_SQUAT { air = true; rise = Some(0); vy = 0.0; vx = dir * 0.3; }
                if !air && !w.on_floor(x, y) { air = true; vx = dir * ks::AIR_SPEED; vy = 0.0; }
            }

            Ap::Cd if !air && free => {
                if k0 >= 2 {
                    let f = k0 - 1;
                    if f <= data::cd::LEN {
                        let nx = x + dir * (k.cd)(f);
                        if w.on_floor(nx, y) { x = nx; }
                    }
                }
            }

            Ap::Walk if !air && free && b.ctx == Some(Ctx::Crouch) && k0 < STAND_UP => {}
            Ap::Walk if !air && free => {
                walk_v = ks::walk_next(walk_v);
                x += dir * walk_v;
                if !w.on_floor(x, y) { air = true; vx = dir * walk_v; vy = 0.0; }
            }
            Ap::Dash if !air && free => {
                x += dir * if k0 < ks::DASH_FRAMES { ks::INITIAL_DASH } else { ks::RUN };
                if !w.on_floor(x, y) { air = true; vx = dir * ks::AIR_SPEED; vy = 0.0; }
            }
            Ap::JumpLate(d, full) if !air && free => {
                if k0 == d as u32 + ks::JUMP_SQUAT {
                    air = true;
                    if full { rise = Some(0); vy = 0.0; } else { vy = ks::SHORT_HOP_VY; }
                    vx = takeoff_vx(carry);
                    just_off = true;
                }
            }
            Ap::Ferps if ferps_rar && !air && free => {
                let d = FERPS_RAR;
                let v = ks::INITIAL_DASH * 0.8;
                let step = if k0 < d { ks::INITIAL_DASH } else { v };
                if k0 < d + 1 + ks::JUMP_SQUAT { let nx = x + dir * step; if w.on_floor(nx, y) { x = nx; } }
                else if k0 == d + 1 + ks::JUMP_SQUAT { air = true; rise = Some(0); vy = 0.0; vx = dir * v.min(1.3); just_off = true; }
            }
            Ap::ShortHop | Ap::FullHop | Ap::Ferps | Ap::Idj if !air && free => {
                if k0 == ks::JUMP_SQUAT {
                    air = true;
                    if ap == Ap::ShortHop { vy = ks::SHORT_HOP_VY; } else { rise = Some(0); vy = 0.0; }
                    vx = takeoff_vx(carry);
                    just_off = true;
                }
            }

            Ap::DoubleJump if air && t == dj_start(b) && b.has_dj => { hover = dj_hover(k.dj.delay); dj_vy = k.dj.vy; vy = 0.0; rise = None; }

            Ap::Djc if air && t == dj_start(b) && b.has_dj => {
                hover = dj_hover(k.dj.c_delay); dj_vy = k.dj.c_vy; vy = 0.0; rise = None;
                if dir != 0.0 { vx = dir * k.dj.c_vx; }
                fp.nair = t + 1;
            }
            _ => {}
        }
        if ap == Ap::Idj && air {

            if k0 == ks::JUMP_SQUAT + 1 { hover = dj_hover(k.dj.c_delay); dj_vy = k.dj.c_vy; vy = 0.0; vx = dir * k.dj.c_vx; rise = None; }
            if fp.nair == 0 && k0 == ks::JUMP_SQUAT + 2 { fp.nair = t; }
        }

        if matches!(ap, Ap::FullFF(_)) && air && !just_off && rise.is_none() && hover == 0 && !apex_seen {
            apex_seen = true; fastfall = true; fp.ff = t;
        }
        if ap == Ap::Ferps && air {

            if k0 == dj_at { hover = dj_hover(k.dj.c_delay); dj_vy = k.dj.c_vy; vy = 0.0; rise = None; }
            if fp.nair == 0 && k0 == dj_at + 1 { fp.nair = t; }

            if fp.nair > 0 && hover == 0 && vy <= 0.0 && !apex_seen {
                apex_seen = true;
                if y - ferps_y > 4.0 * ks::FAST_FALL { fastfall = true; fp.ff = t; }
            }
        }
        if air {
            if free && !just_off {
                if vx.abs() > ks::AIR_SPEED { vx -= vx.signum() * 0.015; }
                else if dir == 0.0 { vx -= vx.signum() * 0.01f32.min(vx.abs()); }
                else { vx = (vx + dir * ks::AIR_ACCEL).clamp(-ks::AIR_SPEED, ks::AIR_SPEED); }
            }
            vy = if hover > 0 {

                hover -= 1;
                if hover == 0 { dj_vy } else { 0.0 }
            } else if fastfall { rise = None; -ks::FAST_FALL }
            else if let Some(i) = rise {

                rise = if i + 1 < ks::FULL_HOP_RISE.len() { Some(i + 1) } else { None };
                ks::FULL_HOP_RISE[i] * k.fh_scale
            } else { (vy - ks::GRAVITY).max(-ks::FALL_SPEED) };
            let (nx, ny) = (x + vx, y + vy);
            match w.floor_at(nx, y) {
                Some(fl) if vy < 0.0 && ny <= fl => { x = nx; y = fl; air = false; vy = 0.0; vx = 0.0; fastfall = false; }
                _ => { x = nx; y = ny; }
            }
        }
        *slot = (x, y, air);
    }
    (out, fp)
}

pub const FERPS_MARGIN: f32 = 4.0;

pub fn ferps_late(b: &KBot, k: &Know, py: f32) -> u32 {
    let g = ks::GRAVITY;

    let dj = { let (mut v, mut h, mut top) = (k.dj.c_vy, 0.0f32, 0.0f32); for _ in 0..60 { v -= g; h += v; top = top.max(h); if v < 0.0 { break; } } top };

    let need = py - b.y + FERPS_MARGIN;
    let mut first = 0.0f32;
    for late in 0..6u32 {

        first += ks::FULL_HOP_RISE[(late as usize).min(ks::FULL_HOP_RISE.len() - 1)] * k.fh_scale;
        if first + dj >= need { return late; }
    }
    5
}

fn landing_in(b: &KBot, p: &Path) -> Option<u32> {
    let mut prev = !b.grounded;
    for (i, q) in p.iter().enumerate() { if prev && !q.2 { return Some(i as u32); } prev = q.2; }
    None
}

pub const SWEET_MARGIN: f32 = 1.5;

pub fn depth(reach: &Rect, facing: f32, bx: f32, by: f32, ox: f32, oy: f32, w: f32, h: f32) -> f32 {
    let (hx0, hx1) = if facing >= 0.0 { (bx + reach.x0, bx + reach.x1) } else { (bx - reach.x1, bx - reach.x0) };
    let (hy0, hy1) = (by + reach.y0, by + reach.y1);
    let (ox0, ox1) = (ox - w / 2.0, ox + w / 2.0);
    let dxv = hx1.min(ox1) - hx0.max(ox0);
    let dyv = hy1.min(oy + h) - hy0.max(oy);
    dxv.min(dyv)
}

pub fn nair_sweet_depth(facing: f32, bx: f32, by: f32, ox: f32, oy: f32, w: f32, h: f32) -> Option<f32> {
    let (zone, _, _) = data::sweet(K::Nair)?;
    Some(depth(&zone, facing, bx, by, ox, oy, w, h * 0.8))
}

fn opp_box(o: &OppState, k: &Know) -> (f32, f32, f32) {
    let (w, h) = k.size;
    if o.lying { (w * 1.5, 5.0, -0.5) } else if !o.grounded && o.actionable_in > 0 && !o.in_move { (w, h * 0.8, 0.0) }

    else if o.grounded && (o.in_move || o.actionable_in == 0) && k.low_h < h { (w, k.low_h, 0.0) }
    else { (w, h, 0.0) }
}

pub const STAND_UP: u32 = 6;

const LATE_JUMPS: [u8; 8] = [3, 6, 9, 12, 15, 18, 21, 24];

fn approaches(b: &KBot, ferps: bool, k: &Know, late_jumps: bool) -> Vec<Ap> {
    if b.grounded {
        if b.ctx == Some(Ctx::Step) { return vec![Ap::Cd, Ap::Wait]; }
        let mut v = vec![Ap::Wait, Ap::Walk, Ap::Dash, Ap::ShortHop, Ap::FullHop, Ap::DashJump(3), Ap::DashJump(6)];
        if late_jumps && !b.dashing && !b.in_shield {
            for d in LATE_JUMPS { v.push(Ap::JumpLate(d, true)); v.push(Ap::JumpLate(d, false)); }

            for d in [2u8, 4, 6, 8, 10, 12, 14, 16] { v.push(Ap::DashFull(d)); }

            for d in [0u8, 3, 6, 9, 12] { v.push(Ap::FullFF(d)); }
            for wl in [3u8, 6, 9, 12] { v.push(Ap::FullFF(100 + wl)); }

            for d in [2u8, 4, 8] { v.push(Ap::Rar(d)); }
            for d in [0u8, 6, 12, 18] { v.push(Ap::TurnJump(d)); }
        }

        if late_jumps && b.dashing && !b.in_shield {
            for d in [0u8, 2, 4, 6, 8, 10, 12, 14, 16] { v.push(Ap::DashFull(d)); }
            for d in [3u8, 6, 9, 12] { v.push(Ap::FullFF(d)); }
        }
        if b.ctx.is_some() && !b.in_shield { v.push(Ap::Cd); }
        if ferps { v.push(Ap::Ferps); }
        if b.has_dj && !b.dashing { v.push(Ap::Idj); }

        if b.cj_reps > 0 && b.cj_reps < 2 { v.push(Ap::Rep); }

        if matches!(b.ctx, Some(Ctx::Crouch | Ctx::Stand | Ctx::Walk)) && !b.in_shield && k.cdc_rel >= 0.25 && k.halt.crouch_rel >= HALT_MIN_REL { v.push(Ap::Cdc); }

        if b.cj_reps == 1 && k.cj_pairs { v.retain(|a| *a != Ap::Cdc); }
        if b.dashing { v.retain(|a| !matches!(a, Ap::Walk | Ap::Cd | Ap::Rep | Ap::Cdc)); }

        if b.in_shield { v.retain(|a| !matches!(a, Ap::DashJump(_) | Ap::DashFull(_) | Ap::Rar(_) | Ap::TurnJump(_) | Ap::FullFF(_))); }
        v
    } else if b.has_dj { vec![Ap::Drift, Ap::DoubleJump, Ap::Djc] } else { vec![Ap::Drift] }
}

pub fn cdc_start(b: &KBot, _k: &Know) -> u32 { b.busy }

fn is_step_cmd(id: K) -> bool { matches!(id, K::Ewgf | K::Wgf | K::Du | K::SpinDemon | K::RageDrive) }

pub fn is_buffered(c: &KCand, b: &KBot) -> bool { c.ap == Ap::Wait && is_step_cmd(c.mv) && c.ctx != Ctx::Step && c.wait < b.busy }

pub fn has_followup(id: K) -> bool {
    matches!(data::chain_base(id), K::Jab1 | K::CrouchJab | K::DFtilt1 | K::Utilt1 | K::UFtilt1)
}

pub fn early_press(c: &KCand, b: &KBot) -> bool {
    use cmd::Cmd;

    let plain = match Cmd::of(c.mv) {
        None => matches!(data::get(c.mv).how, How::Jab | How::Tilt(..) | How::Smash(..) | How::Aerial(..) | How::Special(..) | How::Grab),
        Some(cm) => matches!(cm, Cmd::Utilt | Cmd::Ftilt | Cmd::Dtilt | Cmd::Btilt | Cmd::DFtilt | Cmd::DBtilt | Cmd::UFtilt | Cmd::UBtilt),
    };
    plain && matches!(c.ap, Ap::Wait | Ap::Drift) && b.busy > 0 && c.wait == b.busy && b.early_ok && !b.in_shield && b.ctx != Some(Ctx::Step)
        && data::chain(c.mv).is_none()
}

fn sweeps_from_down(m: &KMove) -> bool {
    matches!(m.how, How::Smash(..)) || matches!(m.how, How::Special(x, _) if x != 0)
}

pub(crate) fn allowed(m: &KMove, ap: Ap, dir: f32, toward: f32, b: &KBot) -> Option<Ctx> {
    let air_ap = matches!(ap, Ap::ShortHop | Ap::FullHop | Ap::DoubleJump | Ap::Drift | Ap::DashJump(_) | Ap::JumpLate(..) | Ap::DashFull(_) | Ap::Rar(_) | Ap::TurnJump(_) | Ap::FullFF(_));

    if matches!(ap, Ap::Rar(_) | Ap::TurnJump(_)) { return (m.id == K::Bair).then_some(Ctx::Stand); }

    if matches!(m.how, How::Smash(..)) && !b.smash_ok { return None; }

    if m.id == K::WingsAir && !b.wings_ok { return None; }

    if b.grounded && b.facing * toward < 0.0 && matches!(m.how, How::Crouch(..)) && !matches!(ap, Ap::Rep) { return None; }
    if ap == Ap::Rep { return (m.id == K::CrouchJab).then_some(Ctx::Crouch); }

    if ap == Ap::Cdc {
        let ok = m.id == K::CrouchJab || (matches!(m.id, K::Dgf | K::Ewgf) && cmd::Cmd::of(m.id).map_or(true, |c| c.n_variants(Ctx::Crouch) > 0));
        return ok.then_some(Ctx::Crouch);
    }

    if b.rage && matches!(m.id, K::Du | K::HeavensDoor) { return None; }
    if !b.rage && m.id == K::RageDrive { return None; }
    if ap == Ap::Djc { return (m.kind == Kind::Air && m.id != K::WingsAir).then_some(Ctx::Stand); }
    if ap == Ap::Idj {

        return (m.kind == Kind::Air && matches!(m.id, K::Nair | K::Fair | K::Uair)).then_some(Ctx::Stand);
    }
    if ap == Ap::Ferps {

        return match m.kind {
            Kind::Air => (m.id == K::Nair).then_some(Ctx::Stand),
            _ => (!matches!(m.id, K::DashAttack | K::Lsk | K::Wings | K::Blaster | K::DevilFist)
                  && !matches!(m.how, How::Crouch(..) | How::Uncrouch)).then_some(Ctx::Stand),
        };
    }
    if m.kind == Kind::Air { return air_ap.then_some(Ctx::Stand); }
    if air_ap { return None; }
    let cmd = cmd::Cmd::of(m.id);
    let usable = |c: Ctx| cmd.map_or(true, |cm| cm.n_variants(c) > 0);
    match ap {

        Ap::Dash => ((m.id == K::DashAttack && !b.lsk_risk || m.id == K::Grab) && dir == toward).then_some(Ctx::Stand),

        Ap::Cd => (is_step_cmd(m.id) && dir == toward).then_some(Ctx::Step),
        Ap::Walk => {
            if matches!(m.id, K::DashAttack | K::Lsk) || matches!(m.how, How::Crouch(..) | How::Uncrouch) { return None; }
            usable(Ctx::Walk).then_some(Ctx::Walk)
        }
        _ => {
            if m.id == K::DashAttack { return (b.dashing && !b.lsk_risk && dir == toward).then_some(Ctx::Stand); }

            if b.in_shield {
                return (m.id != K::Lsk && usable(Ctx::Stand)).then_some(Ctx::Stand);
            }
            match b.ctx {

                None => (m.id == K::Grab && b.dashing || matches!(m.how, How::Special(..))).then_some(Ctx::Stand),
                Some(Ctx::Step) => {

                    if matches!(m.how, How::Crouch(..) | How::Uncrouch) { return usable(Ctx::Crouch).then_some(Ctx::Crouch); }
                    (cmd.is_none() || usable(Ctx::Stand)).then_some(Ctx::Stand)
                }
                Some(Ctx::Crouch) => {

                    if matches!(m.id, K::Jab1 | K::Jab12 | K::FlashPunch) || sweeps_from_down(m) { return None; }
                    usable(Ctx::Crouch).then_some(Ctx::Crouch)
                }
                Some(c) => {
                    if c == Ctx::Walk && matches!(m.how, How::Crouch(..) | How::Uncrouch) { return usable(Ctx::Walk).then_some(Ctx::Walk); }
                    usable(c).then_some(c)
                }
            }
        }
    }
}

pub fn launch(hit: &KHit, pct_before: f32, body: &Body, facing: f32, grounded: bool, di: f32, stale: f32, rage: bool) -> Launch {
    let dmg = hit.damage * if rage { ks::RAGE_DAMAGE } else { 1.0 };

    let sm = hit.hs_mul.clamp(0.3, 1.6);
    let mut l = if hit.fkb > 0.0 {

        let kb = (((((1.0 + hit.fkb * 10.0 / 20.0) * 200.0 / (body.weight + 100.0) * 1.4) + 18.0) * hit.kbg / 100.0) + hit.bkb) * sm;
        let tumble = kb > physics::TUMBLE_KB;
        let mut a = hit.angle;
        let ar = a.rem_euclid(360.0);
        if grounded && ar > 180.0 { a = 360.0 - ar; }
        if tumble { a += di.clamp(-1.0, 1.0) * physics::MAX_DI_DEG; }
        let rad = a.to_radians();
        let speed = kb * 0.03;
        let vertical = (70.0..=110.0).contains(&a.rem_euclid(360.0));
        Launch { kb, angle_deg: a, hitstun: (kb * 0.4) as u32, vx: speed * rad.cos() * facing, vy: speed * rad.sin(),
                 fall_cap: if vertical { physics::VERTICAL_FALL_SPEED } else { body.fall_speed } }
    } else {
        physics::launch_full(&Hit { damage: dmg, angle: hit.angle, bkb: hit.bkb * sm, kbg: hit.kbg * sm }, pct_before, body, facing, grounded, di, 1.0, stale)
    };
    l.hitstun += (hit.extra as f32 * sm).round() as u32;
    l
}

pub fn actionable_after(l: &Launch) -> u32 {

    let real = physics::hitstun_frames(l.hitstun);
    if l.kb <= physics::TUMBLE_KB { return real; }

    let (rate, rate_t) = physics::speed_up(l.hitstun);
    let (mut v, mut slow) = (l.kb * 0.03, 0u32);
    while v > 2.5 && slow < 200 {
        let r = physics::rate_seq(rate, rate_t, slow);
        v -= physics::LAUNCH_DECAY * if r > 1.0 { r * physics::SPEED_UP_TICK } else { 1.0 };
        slow += 1;
    }
    real.min(physics::HITSTUN_CANCEL_AIRDODGE.max(slow)).max(1)
}

fn spike_over_stage(hit: &KHit, x: f32, grounded: bool, w: &World) -> bool {
    let a = hit.angle.rem_euclid(360.0);
    !grounded && a > 200.0 && a < 340.0 && x > w.edges.0 - 2.0 && x < w.edges.1 + 2.0
}

pub fn kills(hit: &KHit, pct: f32, body: &Body, x: f32, y: f32, facing: f32, grounded: bool, w: &World, stale: f32, rage: bool) -> bool {

    if hit.fkb > 0.0 || (hit.damage <= 0.0 && hit.bkb + hit.kbg <= 0.0) { return false; }
    if spike_over_stage(hit, x, grounded, w) { return false; }
    let dmg = hit.damage * if rage { ks::RAGE_DAMAGE } else { 1.0 };
    let sm = hit.hs_mul.clamp(0.3, 1.6);
    physics::kills_stale(&Hit { damage: dmg, angle: hit.angle, bkb: hit.bkb * sm, kbg: hit.kbg * sm }, pct, body, x, y, facing, grounded, &w.bz, stale)
}

pub fn wings_late_kills(b: &KBot, o: &OppState, w: &World, k: &Know, c: &KCand) -> bool {
    let (Some(p), Some(mut h3)) = (c.pred, data::late(c.mv, 3)) else { return true };
    h3.hs_mul = (k.calib)(c.mv, false);
    kills(&h3, o.percent, &o.body, p[2], p[3], c.facing, false, w, (k.stale)(c.mv), b.rage)
}

pub fn kills_nodi(hit: &KHit, pct: f32, body: &Body, x: f32, y: f32, facing: f32, grounded: bool, w: &World, stale: f32, rage: bool) -> bool {
    if hit.fkb > 0.0 || (hit.damage <= 0.0 && hit.bkb + hit.kbg <= 0.0) { return false; }
    if spike_over_stage(hit, x, grounded, w) { return false; }
    let dmg = hit.damage * if rage { ks::RAGE_DAMAGE } else { 1.0 };
    let sm = hit.hs_mul.clamp(0.3, 1.6);
    physics::kills_nodi(&Hit { damage: dmg, angle: hit.angle, bkb: hit.bkb * sm, kbg: hit.kbg * sm }, pct, body, x, y, facing, grounded, &w.bz, stale)
}

#[derive(Clone)]
struct Branch { c: KCand, nb: KBot, nos: [OppState; 2], immediate: f32 }

pub const ADV_PENALTY: f32 = 0.6;

pub const NAIR_MAX_DX: f32 = 13.5;

pub fn hit_limit(o: &OppState, oland: Option<u32>) -> u32 {
    let a = o.actionable_in;
    let free = if o.grounded || o.lying { a.saturating_sub(1) } else { (a + o.body.escape.max(1)).saturating_sub(2) };
    match oland { Some(l) if !o.lands_untechable => free.min(l.saturating_sub(1)), _ => free }
}

pub fn best(b: &KBot, o: &OppState, w: &World, k: &Know, depth: u32) -> Option<KCand> { best_from(b, o, w, k, depth, &[]) }

pub fn best_from(b: &KBot, o: &OppState, w: &World, k: &Know, depth: u32, hist: &[K]) -> Option<KCand> { best_root(b, o, w, k, depth, hist, None) }

pub fn best_root(b: &KBot, o: &OppState, w: &World, k: &Know, depth: u32, hist: &[K], root: Option<&[K]>) -> Option<KCand> {
    best_root_ext(b, o, w, k, depth, hist, root).map(|(c, _)| c)
}

pub fn plan_line(b: &KBot, o: &OppState, w: &World, k: &Know, depth: u32, hist: &[K]) -> Vec<KCand> {
    let mut out = Vec::new();
    let (mut b, mut o) = (*b, *o);
    let mut h: Vec<K> = hist.to_vec();
    for d in (1..=depth).rev() {
        let Some((c, next)) = best_root_ext(&b, &o, w, k, d, &h, None) else { break };

        if c.value <= 0.0 { break; }
        out.push(c);
        let Some((nb, no)) = next else { break };
        h.push(c.mv);
        b = nb;
        o = no;
    }
    out
}

#[cfg(test)] pub static N_ROOT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
#[cfg(test)] pub static N_PATH: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
#[cfg(test)] pub static N_TRY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

#[allow(clippy::too_many_arguments)]

fn scan(b: &KBot, o: &OppState, w: &World, k: &Know, hist: &[K], root: Option<&[K]>, nested: bool, branches: &mut Vec<Branch>, each: &mut dyn FnMut(KCand)) {
    #[cfg(test)] N_ROOT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (opath, oland) = planner::opp_path(o, w);

    let limit = hit_limit(o, oland).min(HORIZON as u32 - 1).min(b.busy + MAX_PLAN_FRAMES);
    let toward = if o.x >= b.x { 1.0 } else { -1.0 };

    let cd_dir = if b.ctx == Some(Ctx::Step) { if b.facing >= 0.0 { 1.0 } else { -1.0 } } else { toward };
    let ferps = if k.ferps_ok { ferps_target(b, o, w) } else { None };
    let root_max = if nested { u32::MAX } else { k.root_max_wait };

    let late_jumps = !o.grounded && o.actionable_in > 8 && !o.in_move;
    for ap in approaches(b, ferps.is_some(), k, late_jumps) {
        if nested && over_budget() { break; }

        let dirs: &[f32] = match ap {
            Ap::Ferps => if toward > 0.0 { &[1.0, 0.0] } else { &[-1.0, 0.0] },
            Ap::Drift | Ap::DoubleJump | Ap::Djc => &[-1.0, 1.0, 0.0],
            _ => &[-1.0, 1.0],
        };
        for &dir in dirs {
            if ap == Ap::Wait && dir != cd_dir { continue; }
            if matches!(ap, Ap::TurnJump(_)) && dir != toward { continue; }
            if ap == Ap::Cd && dir != cd_dir { continue; }
            if matches!(ap, Ap::Cdc | Ap::Rep) && dir != toward { continue; }

            let mut sim: Option<(Path, Fp, Option<u32>)> = None;
            for m in data::MOVES.iter() {
                if root.map_or(false, |r| !r.contains(&m.id)) { continue; }
                let Some(ctx) = allowed(m, ap, dir, toward, b) else { continue };
                let r = (k.reliab)(m.id, ctx);
                if r < 0.25 { continue; }
                if sim.is_none() {
                    #[cfg(test)] N_PATH.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let (path, fp) = bot_path(b, ap, dir, w, k, ferps.unwrap_or(0.0));
                    let land = landing_in(b, &path);
                    sim = Some((path, fp, land));
                }
                let Some((path, fp, land)) = sim.as_ref() else { break };
                let (fp, land) = (*fp, *land);

                if ap == Ap::Ferps && (fp.nair == 0 || land.map_or(true, |l| (path[l as usize].1 - ferps.unwrap_or(0.0)).abs() > 1.0)) { break; }
                if ap == Ap::Idj && fp.nair == 0 { break; }
                let n_br = branches.len();
                #[cfg(test)] N_TRY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if let Some(mut c) = try_move(b, o, w, k, m, ap, dir, toward, ctx, fp, path, &opath, limit, land, hist, branches) {
                    if c.wait > root_max { branches.truncate(n_br); continue; }

                    let r = if is_buffered(&c, b) { r * (k.buffer_rel / 0.9).min(1.0) } else { r };
                    c.value *= 0.5 + 0.5 * r;
                    each(c);
                }
            }
        }
    }
}

pub fn best_each(b: &KBot, o: &OppState, w: &World, k: &Know, root: &[K]) -> Vec<KCand> {
    let mut tops: Vec<KCand> = Vec::with_capacity(root.len());
    let mut branches: Vec<Branch> = Vec::new();
    scan(b, o, w, k, &[], Some(root), false, &mut branches, &mut |c: KCand| {
        match tops.iter_mut().find(|x| x.mv == c.mv) { Some(x) => { if c.value > x.value { *x = c; } } None => tops.push(c) }
    });
    tops
}

pub fn best_where(b: &KBot, o: &OppState, w: &World, k: &Know, hist: &[K], root: Option<&[K]>, keep: &dyn Fn(&KCand) -> bool) -> Option<KCand> {
    let mut top: Option<KCand> = None;
    let mut branches: Vec<Branch> = Vec::new();
    scan(b, o, w, k, hist, root, false, &mut branches, &mut |c: KCand| {
        if c.value > 0.0 && keep(&c) && top.as_ref().map_or(true, |x| c.value > x.value) { top = Some(c); }
    });
    top
}

fn best_root_ext(b: &KBot, o: &OppState, w: &World, k: &Know, depth: u32, hist: &[K], root: Option<&[K]>) -> Option<(KCand, Option<(KBot, OppState)>)> {
    best_root_in(b, o, w, k, depth, hist, root, false)
}
#[allow(clippy::too_many_arguments)]
fn best_root_in(b: &KBot, o: &OppState, w: &World, k: &Know, depth: u32, hist: &[K], root: Option<&[K]>, nested: bool) -> Option<(KCand, Option<(KBot, OppState)>)> {
    if depth == 0 { return None; }
    let mut top: Option<KCand> = None;
    let mut branches: Vec<Branch> = Vec::with_capacity(32);
    scan(b, o, w, k, hist, root, nested, &mut branches, &mut |c: KCand| { if top.as_ref().map_or(true, |x| c.value > x.value) { top = Some(c); } });
    if depth > 1 && !branches.is_empty() {
        let mut idx: Vec<usize> = (0..branches.len()).collect();
        idx.sort_by(|a, b2| branches[*b2].immediate.partial_cmp(&branches[*a].immediate).unwrap_or(std::cmp::Ordering::Equal));

        let adv = |e: &Branch| e.nos[0].actionable_in.min(e.nos[1].actionable_in) as i32 - e.nb.busy as i32;
        let mut picked: Vec<usize> = idx.iter().copied().take(4).collect();
        idx.sort_by_key(|i| -adv(&branches[*i]));
        for i in idx { if picked.len() >= 7 { break; } if !picked.contains(&i) { picked.push(i); } }
        for i in picked {

            if over_budget() { break; }
            let br = &branches[i];
            if br.c.kills { continue; }
            let mut h: Vec<K> = hist.iter().rev().take(6).rev().copied().collect();
            h.push(br.c.mv);
            let f0 = best_root_in(&br.nb, &br.nos[0], w, k, depth - 1, &h, None, true).map(|f| f.0.value).unwrap_or(0.0);
            let follow = if f0 <= 0.0 { 0.0 } else { f0.min(best_root_in(&br.nb, &br.nos[1], w, k, depth - 1, &h, None, true).map(|f| f.0.value).unwrap_or(0.0)) };
            let mut c = br.c;
            c.value = br.immediate + FOLLOWUP_DISCOUNT * follow;
            if top.as_ref().map_or(true, |x| c.value > x.value) { top = Some(c); }
        }
    }
    let top = top?;
    let same = |x: &KCand| x.mv == top.mv && x.ap == top.ap && x.dir == top.dir && x.wait == top.wait && x.hit_frame == top.hit_frame;
    let next = branches.iter().find(|br| same(&br.c)).map(|br| (br.nb, br.nos[0]));
    Some((top, next))
}

pub fn verify(b: &KBot, o: &OppState, w: &World, k: &Know, c: &KCand) -> Option<KCand> { verify_h(b, o, w, k, c, &[]) }
pub fn verify_h(b: &KBot, o: &OppState, w: &World, k: &Know, c: &KCand, hist: &[K]) -> Option<KCand> {
    let (opath, oland) = planner::opp_path(o, w);
    let limit = hit_limit(o, oland).min(HORIZON as u32 - 1).min(b.busy + MAX_PLAN_FRAMES);
    let toward = if o.x >= b.x { 1.0 } else { -1.0 };
    let ferps = ferps_target(b, o, w);
    let (path, fp) = bot_path(b, c.ap, c.dir, w, k, ferps.unwrap_or(0.0));
    let land = landing_in(b, &path);
    let m = data::get(c.mv);
    let ctx = allowed(m, c.ap, c.dir, toward, b)?;
    let mut branches = Vec::new();
    try_move_at(b, o, w, k, m, c.ap, c.dir, toward, ctx, fp, &path, &opath, limit, land, hist, &mut branches, Some(c.wait))
}

#[allow(clippy::too_many_arguments)]
fn try_move(b: &KBot, o: &OppState, w: &World, k: &Know, m: &KMove, ap: Ap, dir: f32, toward: f32, ctx: Ctx, fp: Fp,
            path: &Path, opath: &planner::OppPath, limit: u32, land: Option<u32>, hist: &[K], branches: &mut Vec<Branch>) -> Option<KCand> {
    try_move_at(b, o, w, k, m, ap, dir, toward, ctx, fp, path, opath, limit, land, hist, branches, None)
}

#[allow(clippy::too_many_arguments)]
fn try_move_at(b: &KBot, o: &OppState, w: &World, k: &Know, m: &KMove, ap: Ap, dir: f32, toward: f32, ctx: Ctx, fp: Fp,
            path: &Path, opath: &planner::OppPath, limit: u32, land: Option<u32>, hist: &[K], branches: &mut Vec<Branch>, only_wait: Option<u32>) -> Option<KCand> {

    if o.lying && (m.kind == Kind::Grab || m.reach.y0 > 4.0) { return None; }

    if m.id == K::Blaster && (o.x < w.edges.0 + 30.0 || o.x > w.edges.1 - 30.0 || !w.on_floor(o.x, o.y)) { return None; }
    let jump_ap = matches!(ap, Ap::ShortHop | Ap::FullHop | Ap::Ferps | Ap::Idj | Ap::JumpLate(..));
    let mut min_wait = b.busy + if jump_ap && !matches!(ap, Ap::Ferps | Ap::Idj) { ks::JUMP_SQUAT } else { 0 };
    if let Ap::DashJump(d) = ap { min_wait = b.busy + d as u32 + ks::JUMP_SQUAT; }
    if let Ap::DashFull(d) = ap { min_wait = b.busy + d as u32 + ks::JUMP_SQUAT; }
    if let Ap::FullFF(d) = ap { let (dn, wn) = ff_parts(d); min_wait = b.busy + dn + wn + ks::JUMP_SQUAT; }
    if let Ap::Rar(d) = ap { min_wait = b.busy + d as u32 + 1 + ks::JUMP_SQUAT; }
    if let Ap::TurnJump(d) = ap { min_wait = b.busy + d as u32 + 1 + ks::JUMP_SQUAT; }
    if let Ap::JumpLate(d, _) = ap { min_wait = b.busy + d as u32 + ks::JUMP_SQUAT; }

    let full_jump = matches!(ap, Ap::FullHop | Ap::DashFull(_) | Ap::Rar(_) | Ap::TurnJump(_) | Ap::JumpLate(_, true) | Ap::FullFF(_));
    if full_jump && m.kind == Kind::Air { min_wait += FULL_HOLD - ks::JUMP_SQUAT; }

    if matches!(ap, Ap::FullFF(_)) {
        if m.kind != Kind::Air || fp.ff == 0 { return None; }
        min_wait = min_wait.max(fp.ff + 3);
    }

    if matches!(ap, Ap::ShortHop | Ap::DashJump(_) | Ap::JumpLate(_, false)) && matches!(m.id, K::Fair | K::Bair) { min_wait += 1; }

    if m.id == K::WingsAir && min_wait > b.busy && !matches!(ap, Ap::Drift | Ap::DoubleJump | Ap::Djc) { min_wait += 2; }

    if ap == Ap::Rep { min_wait = b.repeat_in; }

    if ap == Ap::Cdc { min_wait = cdc_start(b, k).saturating_sub(2) + k.halt.cdc_pre() + k.cdc_wait; }
    if m.kind != Kind::Air {
        if let Some(l) = land {

            let lag = if ap == Ap::Ferps { data::aerial_landing(K::Nair, l.saturating_sub(fp.nair) + 1) } else { ks::LANDING_LAG };
            min_wait = min_wait.max(l + lag);
        }
        else if ap == Ap::Ferps { return None; }
    }
    if matches!(ap, Ap::Ferps | Ap::Idj | Ap::Djc) && m.kind == Kind::Air { min_wait = fp.nair; }

    if ap == Ap::DoubleJump && m.kind == Kind::Air { min_wait = min_wait.max(dj_start(b) + k.dj.delay + 2); }
    if m.id == K::DashAttack { min_wait = min_wait.max(b.busy + if b.dashing { 0 } else { 3 }); }

    if ap == Ap::Walk && b.ctx == Some(Ctx::Crouch) { min_wait = min_wait.max(b.busy + STAND_UP + 2); }

    if ap == Ap::Cd && b.ctx != Some(Ctx::Step) { min_wait = min_wait.max(b.busy + 3); }

    let step_free = if b.ctx == Some(Ctx::Step) && ctx != Ctx::Step { Some(step_free_in(b.step_frame, &k.halt, ctx == Ctx::Crouch)) } else { None };
    if let Some(f) = step_free { min_wait = min_wait.max(f); }

    if b.in_shield && matches!(ap, Ap::Wait | Ap::Walk | Ap::Dash) {
        min_wait += match m.id { K::Grab => ks::SHIELD_GRAB.saturating_sub(m.startup), K::Wings | K::Usmash => 1, _ => ks::SHIELD_DROP };
    }

    let lead = match m.how {
        _ if ap == Ap::Rep || (ap == Ap::Cdc && m.id == K::CrouchJab) => 0,
        How::Crouch(..) if ctx == Ctx::Crouch => 0,
        _ => if cmd::Cmd::of(m.id).is_some() { (k.lead)(m.id, ctx) } else { 0 },
    };

    if ap == Ap::Wait && b.buffer_ok && b.busy > 0 && lead > 0 && is_step_cmd(m.id) && ctx != Ctx::Step
        && k.buffer_rel >= 0.4 && min_wait == b.busy && b.ctx.is_some() {
        min_wait = b.busy.saturating_sub(lead);
    }

    if ap == Ap::Wait && matches!(m.how, How::Uncrouch) && b.buffer_ok && b.busy > 0 && lead > 3 && ctx != Ctx::Crouch && ctx != Ctx::Step
        && k.buffer_rel >= 0.4 && min_wait == b.busy && b.ctx.is_some() && !b.in_shield {

        min_wait = (b.busy + if lead >= 9 { 3 } else { 2 }).saturating_sub(lead);
    }

    if matches!(m.how, How::Crouch(..)) && ctx == Ctx::Crouch && !matches!(ap, Ap::Rep | Ap::Cdc) {
        let (start, have) = if let Some(f) = step_free { (f, 0) } else { (0, b.crouch_frames) };
        min_wait = min_wait.max(b.busy + start + 6u32.saturating_sub(have));
    }

    if limit + 1 < min_wait + lead + m.startup { return None; }

    let max_wait = if matches!(ap, Ap::Ferps | Ap::Idj | Ap::Djc) && m.kind == Kind::Air { fp.nair } else if ap == Ap::Rep { b.repeat_in + 10 }

        else if ap == Ap::Cdc { if b.cj_reps == 0 { min_wait + 40 } else { min_wait } }

        else if matches!(ap, Ap::JumpLate(..)) { min_wait + 14 }

        else if ctx == Ctx::Step {
            let last = data::cd::LEN.saturating_sub(2);
            let cd_frame0 = if b.ctx == Some(Ctx::Step) { b.step_frame + 1 } else { 0 };
            let start = if b.ctx == Some(Ctx::Step) { 0 } else { b.busy + 1 };

            (start + last.saturating_sub(cd_frame0)).saturating_sub(lead)
        }
        else { u32::MAX };
    if max_wait < min_wait { return None; }

    let dash_grab;
    let m = if m.id == K::Grab && (ap == Ap::Dash || b.dashing) {
        let (su, faf) = data::DASH_GRAB;
        dash_grab = KMove { startup: su, active_end: su + 1, faf, reach: Rect { x0: 3.0, x1: 16.0, y0: 5.0, y1: 13.0 }, ..*m };
        if limit + 1 < min_wait + dash_grab.startup { return None; }
        &dash_grab
    } else { m };

    let dthrow_ewgf;
    let m = if m.id == K::Ewgf && hist.last() == Some(&K::Grab) && k.facts.dthrow_ewgf == 1 && o.percent <= 40.0 {
        dthrow_ewgf = KMove { reach: Rect { x1: m.reach.x1 + 5.0, ..m.reach }, ..*m };
        &dthrow_ewgf
    } else { m };

    let fixed;
    let fix = (k.reach_fix)(m.id);
    let m = if fix.abs() > 0.05 { fixed = KMove { reach: Rect { x1: (m.reach.x1 + fix).max(m.reach.x0 + 1.0), ..m.reach }, ..*m }; &fixed } else { m };
    let dxm = (k.dx)(m.id);

    let dxm = if m.id == K::Ewgf && ctx != Ctx::Step && (k.lead)(m.id, ctx) <= 2 { dxm.min(3.5) } else { dxm };
    let (ow, oh, oyoff) = opp_box(o, k);

    let sweet = if m.kind == Kind::Air { data::sweet(m.id) } else { None };
    let want_more = only_wait.is_none() && (sweet.is_some() || data::late(m.id, 2).is_some()) && m.kind == Kind::Air && !o.grounded && !o.in_move && (o.actionable_in > 24 || (m.id == K::Nair && hist.last() == Some(&K::Ewgf))) && !branches_full(branches);
    type Hit9 = (u32, u32, u32, f32, f32, bool, f32, f32, bool, f32);
    let mut first: Option<KCand> = None;
    let mut first_hit: Option<(u32, u32)> = None;
    let (mut sweet_first, mut sweet_last, mut late_best): (Option<Hit9>, Option<Hit9>, Option<Hit9>) = (None, None, None);
    for wait in min_wait..=(limit + 1 - lead - m.startup).min(max_wait) {
        if only_wait.map_or(false, |ow| ow != wait) { continue; }

        if first_hit.map_or(false, |(w0, _)| wait > w0 + 36) { break; }

        if ap == Ap::Dash && !b.dashing && wait < 3 { continue; }
        let press = wait + lead;
        if (press as usize) >= HORIZON { break; }
        let air_at_press = path[press as usize].2;
        if (m.kind == Kind::Air) != air_at_press { continue; }

        let facing = if m.kind == Kind::Air { if b.grounded { if matches!(ap, Ap::Rar(_) | Ap::TurnJump(_)) || (ap == Ap::Ferps && dir != 0.0) { -toward } else { toward } } else { b.facing } } else {
            let px = path[press as usize].0;
            if opath[press as usize].0 >= px { 1.0 } else { -1.0 }
        };

        if ctx == Ctx::Step && facing != toward { continue; }

        let moved = if ap == Ap::Walk { wait } else { press };
        let start = if moved == 0 { (b.x, b.y) } else { (path[moved as usize - 1].0, path[moved as usize - 1].1) };
        let last = (press + m.active_end - 1).min(limit);

        let lift = lift_for(b, k, m, ap, path, press);
        for t in (press + m.startup - 1)..=last {
            let ti = t as usize;
            if ti >= HORIZON { break; }
            let (bx, by, air) = if m.kind == Kind::Air { lifted(path, press, ti, lift) } else {

                let ramp = ((t + 1 - press) as f32 / m.startup.max(1) as f32).min(1.0);
                let slide = if ap == Ap::Dash && m.id != K::DashAttack { 3.0 } else { 0.0 };
                (start.0 + facing * (dxm * ramp + slide * ramp), start.1, false)
            };
            if m.kind == Kind::Air && !air { break; }

            if m.id == K::Dair && !dair_safe(w, bx, by) { continue; }

            if m.kind != Kind::Air && !w.on_floor(bx, by) { break; }

            if m.kind == Kind::Air && (bx < w.edges.0 - 3.0 || bx > w.edges.1 + 3.0) {
                let out = if bx < w.edges.0 { w.edges.0 - bx } else { bx - w.edges.1 };

                if m.id == K::WingsAir {
                    let from_ground = b.grounded && matches!(ap, Ap::FullHop | Ap::DashFull(_) | Ap::JumpLate(..));
                    if !(from_ground && b.has_dj && by >= 12.0 && out <= 20.0) { continue; }
                }
                let dj_left = b.has_dj && !matches!(ap, Ap::DoubleJump | Ap::Ferps | Ap::Idj | Ap::Djc);
                let high = by >= 15.0 && dj_left;
                let edgeguard = b.wings_ok && dj_left && by > -25.0 && out < 45.0;
                if !(high || edgeguard) { continue; }
            }
            let (ox, oy) = opath[ti];
            if depth(&m.reach, facing, bx, by, ox, oy + oyoff, ow, oh) < MIN_DEPTH { continue; }

            if m.kind == Kind::Grab {
                if o.lying { continue; }
                if !matches!(m.id, K::HeavensDoor | K::RageDrive) && (!w.on_floor(ox, oy) || (oy - by).abs() > 3.0) { continue; }
            }

            let desc = ti >= 3 && (0..3).all(|j| opath[ti - j].1 < opath[ti - j - 1].1 - 0.05);

            if k.demo.is_none() && m.id == K::Nair && (hist.last() == Some(&K::Ewgf) || o.frozen > 0) && b.grounded && ox > w.edges.0 + 12.0 && ox < w.edges.1 - 12.0 {
                let apex = (1..HORIZON).find(|&i| opath[i].1 < opath[i - 1].1 - 0.05).unwrap_or(0);
                let takeoff = (0..HORIZON).find(|&i| path[i].2).unwrap_or(HORIZON);

                if takeoff + 12 < apex { continue; }
            }
            if first.is_none() {
                first = Some(resolve(b, o, w, k, m, ap, dir, facing, ctx, fp, wait, press, t, bx, by, air, ox, oy, desc, path, hist, branches));
                first_hit = Some((wait, t));
                if !want_more { return first; }
            }
            let ak = (t + 1).saturating_sub(press + m.startup);
            let h9: Hit9 = (wait, press, t, bx, by, air, ox, oy, desc, facing);
            let is_sweet = sweet.map_or(false, |(zone, _, frames)| ak < frames && depth(&zone, facing, bx, by, ox, oy + oyoff, ow, oh) > 0.5);
            if is_sweet {
                if sweet_first.is_none() { sweet_first = Some(h9); }
                sweet_last = Some(h9);
            } else if ak >= 2 && late_best.map_or(true, |l| t > l.2) { late_best = Some(h9); }
            break;
        }
    }

    let mut done: Vec<(u32, u32)> = first_hit.into_iter().collect();
    let mut first = first;
    for (i, h9) in [sweet_last, sweet_first, late_best].into_iter().enumerate() {
        let Some(h9) = h9 else { continue };
        let (wait, press, t, bx, by, air, ox, oy, desc, facing) = h9;
        if done.contains(&(wait, t)) { continue; }
        done.push((wait, t));
        let c = resolve(b, o, w, k, m, ap, dir, facing, ctx, fp, wait, press, t, bx, by, air, ox, oy, desc, path, hist, branches);

        if i < 2 && first.map_or(true, |f| f.value <= 0.0) && c.value > 0.0 { first = Some(c); }
    }
    first
}
fn branches_full(b: &[Branch]) -> bool { b.len() >= 160 }

pub const FULL_HOLD: u32 = ks::JUMP_SQUAT + 1;

pub const DASH_HOLD: i8 = 72;

pub const FERPS_RAR: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootPlan { pub ap: Ap, pub dir: f32, pub dj_at: Option<u32>, pub dir2: f32, pub t: u32 }

fn on_head(bx: f32, by: f32, ox: f32, oy: f32, ow: f32, oh: f32, dy: f32) -> bool {
    let head = oy + oh * 0.8 + dy;
    (bx - ox).abs() <= ow * 0.45 && by >= head - 2.5 && by <= head + 2.0
}

pub fn footstool_search(b: &KBot, o: &OppState, w: &World, k: &Know, dy: f32) -> Option<FootPlan> {
    if o.grounded || o.actionable_in < 4 { return None; }
    let (opath, oland) = planner::opp_path(o, w);
    let (ow, oh) = k.size;
    let limit = o.actionable_in.min(oland.unwrap_or(u32::MAX)).min(HORIZON as u32 - 2);
    let toward = if o.x >= b.x { 1.0 } else { -1.0 };
    let mut best: Option<FootPlan> = None;
    let mut keep = |p: FootPlan, best: &mut Option<FootPlan>| { if best.map_or(true, |x| p.t < x.t) { *best = Some(p); } };
    let aps: Vec<Ap> = if b.grounded {
        let mut v = vec![Ap::FullHop, Ap::ShortHop];
        for d in [3u8, 6, 9, 12] { v.push(Ap::JumpLate(d, true)); v.push(Ap::DashFull(d)); }
        v
    } else if b.has_dj { vec![Ap::Drift, Ap::DoubleJump] } else { vec![Ap::Drift] };
    for ap in aps {
        for dir in [toward, -toward, 0.0] {
            if dir == 0.0 && b.grounded { continue; }
            let (path, _) = bot_path(b, ap, dir, w, k, 0.0);
            let takeoff = if b.grounded { (0..HORIZON).find(|i| path[*i].2).unwrap_or(HORIZON) as u32 } else { 0 };
            let first = if b.grounded { takeoff + 2 } else { b.busy.max(1) + if ap == Ap::DoubleJump { 2 } else { 0 } };

            for t in first..limit {
                let (bx, by, air) = path[t as usize];
                if !air { break; }
                if on_head(bx, by, opath[t as usize].0, opath[t as usize].1, ow, oh, dy) { keep(FootPlan { ap, dir, dj_at: None, dir2: dir, t }, &mut best); break; }
            }

            if !b.grounded || takeoff as usize >= HORIZON || !b.has_dj { continue; }
            let mut j = takeoff + 2;
            while j + 4 < limit && j <= takeoff + 22 {
                let (x0, y0, a0) = path[j as usize];
                if !a0 { break; }
                let (xp, yp, _) = path[j as usize - 1];
                let b2 = KBot { x: x0, y: y0, vx: x0 - xp, vy: y0 - yp, grounded: false, has_dj: true, busy: 0, jump_k: 0, jump_held: false, air_k: 0, ..*b };
                for dir2 in [toward, 0.0, -toward] {
                    let (p2, _) = bot_path(&b2, Ap::DoubleJump, dir2, w, k, 0.0);
                    for t2 in 3..(limit - j) {
                        let (bx, by, air) = p2[t2 as usize];
                        if !air { break; }
                        let t = j + t2;
                        if on_head(bx, by, opath[t as usize].0, opath[t as usize].1, ow, oh, dy) { keep(FootPlan { ap, dir, dj_at: Some(j), dir2, t }, &mut best); break; }
                    }
                }
                j += 2;
            }
        }
    }
    best
}

pub fn footstool_steps(fp: &FootPlan, b: &KBot) -> Vec<Step> {
    let first_press = fp.dj_at.unwrap_or(fp.t);
    let toward = if fp.dir != 0.0 { fp.dir } else { b.facing };
    let c = KCand { ap: fp.ap, dir: fp.dir, mv: K::Nair, facing: toward, wait: first_press, press: first_press, hit_frame: first_press + 1, value: 1.0, kills: false, ctx: Ctx::Stand,
                    aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
    let none = |_: K, _: Ctx| 0usize;
    let cdv = |_: Ctx| 0usize;
    let (steps, _) = to_steps(&c, b, &none, &cdv, &Halt::default());
    let mut out: Vec<Step> = Vec::new();
    let mut done = false;
    for s0 in steps {
        match s0 {
            Step::Hold(_, i) | Step::Track(_, i) | Step::Aim(_, i, _) | Step::Chase(_, i, _, _) | Step::Under(_, i, _, _, _) if i.attack && !done => {
                out.push(Step::Hold(2, BotInput { jump: true, ..BotInput::stick(fp.dir, 0.0) }));
                done = true;
                break;
            }
            other => out.push(other),
        }
    }
    if !done { return out; }
    if fp.dj_at.is_some() {

        let gap = fp.t.saturating_sub(first_press + 2);
        if gap > 0 { out.push(Step::Hold(gap, BotInput::stick(fp.dir2, 0.0))); }
        out.push(Step::Hold(2, BotInput { jump: true, ..BotInput::stick(fp.dir2, 0.0) }));
    }
    out.push(Step::Hold(3, BotInput::stick(fp.dir2, 0.0)));
    out
}

pub const JS_TRACTION: f32 = 0.115;

pub fn dj_start(b: &KBot) -> u32 { b.busy.max(b.jump_held as u32) }

fn dj_hover(delay: u32) -> u32 { delay.max(1) + 1 }

fn lift_for(b: &KBot, k: &Know, m: &KMove, ap: Ap, path: &Path, press: u32) -> f32 {
    if m.kind != Kind::Air || !matches!(m.how, How::Aerial(..)) { return 0.0; }
    let n = if b.grounded {
        if !matches!(ap, Ap::ShortHop | Ap::FullHop | Ap::JumpLate(..) | Ap::DashJump(_) | Ap::DashFull(_) | Ap::Rar(_) | Ap::TurnJump(_) | Ap::FullFF(_)) { return 0.0; }

        ((0..=(press as usize).min(HORIZON - 1)).filter(|i| path[*i].2).count() as u32).max(1)
    } else {
        if ap != Ap::Drift || b.air_k == 0 { return 0.0; }
        b.air_k + press + 1
    };
    k.lift[crate::brain::kz::lift_bucket(n)]
}

pub const DAIR_EDGE_MARGIN: f32 = 12.0;

pub fn dair_safe(w: &World, bx: f32, by: f32) -> bool {
    [-DAIR_EDGE_MARGIN, 0.0, DAIR_EDGE_MARGIN].iter().all(|d| w.floor_at(bx + d, by).is_some())
}

fn landing_delay(path: &Path, l: usize, lift: f32) -> u32 {
    if lift <= 0.0 { return 0; }
    let v = if l >= 2 { (path[l - 2].1 - path[l - 1].1).max(0.5) } else { ks::FALL_SPEED };
    ((lift / v) - 0.5).ceil().max(0.0) as u32
}

fn lifted(path: &Path, press: u32, t: usize, lift: f32) -> (f32, f32, bool) {
    let (x, y, air) = path[t];
    if lift <= 0.0 || t < press as usize { return (x, y, air); }
    if air { return (x, y + lift, true); }
    let Some(l) = (press as usize..=t).find(|i| !path[*i].2) else { return (x, y, air) };
    let v = if l >= 2 { (path[l - 2].1 - path[l - 1].1).max(0.5) } else { ks::FALL_SPEED };
    let left = lift - v * ((t - l) as f32 + 0.5);
    if left > 0.0 { (x, y + left, true) } else { (x, y, false) }
}

#[allow(clippy::too_many_arguments)]
fn resolve(b: &KBot, o: &OppState, w: &World, k: &Know, m: &KMove, ap: Ap, dir: f32, facing: f32, ctx: Ctx, fp: Fp,
           wait: u32, press: u32, t: u32, bx: f32, by: f32, air: bool, ox: f32, oy: f32, desc: bool, path: &Path, hist: &[K],
           branches: &mut Vec<Branch>) -> KCand {

    let end = press + m.faf - 1;

    let mut air_land: Option<(f32, f32)> = None;

    let lift = lift_for(b, k, m, ap, path, press);
    let mut busy_after = if m.kind == Kind::Air {
        let from = if lift > 0.0 { press.min(t) } else { t };
        let ground = (from..(HORIZON as u32)).find(|i| !path[*i as usize].2)
            .map(|l0| (l0, (l0 + landing_delay(path, l0 as usize, lift)).max(if lift > 0.0 { t + 1 } else { l0 })))
            .filter(|(_, l)| *l < end.min(HORIZON as u32));
        match ground {

            Some((l0, l)) => {
                air_land = Some((path[l0 as usize].0, path[l0 as usize].1));
                (l + data::aerial_landing(m.id, (l + 1).saturating_sub(press))).saturating_sub(t + 1)
            }
            None => end.saturating_sub(t + 1),
        }
    } else { end.saturating_sub(t + 1) };

    let mut ff_at = fp.ff;

    if m.kind == Kind::Air && !matches!(ap, Ap::Ferps | Ap::Idj | Ap::DoubleJump | Ap::Djc | Ap::FullFF(_)) && t >= 1 && (t as usize) < HORIZON {
        let mut f = t as usize;
        while f + 1 < HORIZON && path[f].2 && path[f].1 > path[f - 1].1 + 0.05 { f += 1; }
        if path[f].2 && path[f].1 <= path[f - 1].1 + 0.05 {
            let (fx, fy) = (path[f].0, path[f].1);
            if let Some(fl) = w.floor_at(fx, fy) {
                let l = f as u32 + 1 + ((fy - fl).max(0.0) / ks::FAST_FALL).ceil() as u32;
                let ba = (l + data::aerial_landing(m.id, (l + 1).saturating_sub(press))).saturating_sub(t + 1);
                if ba < busy_after { busy_after = ba; ff_at = (f as u32 + 1).max(t + 1); air_land = Some((fx, fl)); }
            }
        }
    }
    let land = if ap == Ap::Ferps { landing_in(b, path).unwrap_or(0) } else { 0 };

    let aux = if ap == Ap::Cdc { cdc_start(b, k).saturating_sub(2) } else { fp.nair };

    let demo_ffs = k.demo.is_some() && k.demo_ff >= 0 && m.id == K::Nair && (hist.last() == Some(&K::Ewgf) || o.frozen > 0) && b.grounded;
    let ff_at = if demo_ffs { press + k.demo_ff as u32 } else { ff_at };
    let base = KCand { ap, dir, mv: m.id, facing, wait, press, hit_frame: t, value: 0.0, kills: false, ctx, aux, land, ff: ff_at, end: t + 1 + busy_after, gap: (ox - bx).abs(), pred: Some([bx, by, ox, oy]) };
    let grounded_opp = w.on_floor(ox, oy);
    let near_ledge = (ox - w.edges.0).abs() < 25.0 || (ox - w.edges.1).abs() < 25.0;

    let at_ledge = (ox - w.edges.0).abs() < 12.0 || (ox - w.edges.1).abs() < 12.0;
    let low = !grounded_opp && w.floor_at(ox, oy).map_or(false, |f| oy - f <= 14.0);
    let off = ox < w.edges.0 || ox > w.edges.1;
    let spot = Spot { pct: o.percent, grounded: grounded_opp, near_ledge, rage: b.rage, low, off };
    let prev = hist.last().copied();

    let after_ewgf = prev == Some(K::Ewgf) || o.frozen > 0;
    let prev = if prev.is_none() && o.frozen > 0 { Some(K::Ewgf) } else { prev };

    let demo_rule = if after_ewgf && m.id == K::Nair && b.grounded && !off && !at_ledge { k.demo } else { None };
    if let Some((dt, dp, _)) = demo_rule {
        let Some(t0) = (0..HORIZON).find(|&i| path[i].2).map(|i| i as i32) else { return KCand { value: -1.0, ..base } };
        if (t0 - (o.frozen as i32 + dt)).abs() > 3 { return KCand { value: -1.0, ..base }; }
        if (press as i32 + 1 - t0 - dp as i32).abs() > 2 { return KCand { value: -1.0, ..base }; }
    }

    let link = prev.map_or(1.0, |p| k.facts.link(p, m.id) * (k.links)(p, m.id));
    if link <= 0.0 { return KCand { value: -1.0, ..base }; }

    if m.id == K::Nair && (ox - bx).abs() > NAIR_MAX_DX + (k.size.0 - 9.0).max(0.0) * 0.5 { return KCand { value: -1.0, ..base }; }
    if prev == Some(K::Ewgf) && m.id == K::Fsmash {
        let away = if o.x >= b.x { 1.0 } else { -1.0 };
        if o.vx * away < 0.7 { return KCand { value: -1.0, ..base }; }
    }
    let mut route = routes::bonus(prev, m.id, spot).max(routes::route_bonus(hist, m.id).0) + if prev.is_none() { routes::starter_bonus(m.id) } else { 0.0 };

    if m.id == K::Nair && prev.is_some() && air && t >= 1 && (t as usize) < HORIZON {
        let falling = path[t as usize].1 < path[t as usize - 1].1 - 0.05;
        route += if falling { 3.0 } else { -3.0 };
    }

    if m.id == K::CrouchJab && prev.is_some() {
        let room = if facing > 0.0 { w.edges.1 - ox } else { ox - w.edges.0 };

        if after_ewgf && t > b.busy + 16 { return KCand { value: -1.0, ..base }; }
        if after_ewgf { route += ((room - 35.0) / 12.0).clamp(-0.5, 0.5) - press.saturating_sub(b.busy) as f32 * 0.8; }
        else { route += ((room - 35.0) / 12.0).clamp(-3.0, 3.0); }
    }

    if after_ewgf && m.id == K::Nair && !grounded_opp {
        let pre = (o.percent - 17.4).max(0.0);

        if !desc && !off && !at_ledge && demo_rule.is_none() { return KCand { value: -1.0, ..base }; }
        route += if desc { 5.0 } else { -2.0 };
        route += match k.facts.ewgf_nair_window(pre) { 2 => 8.0, 1 => 3.0, _ => 0.0 };
    }

    if prev.is_some() && !matches!(prev, Some(K::Dgf | K::DevilFist)) && m.id == K::Nair && !off && !at_ledge {

        let full = matches!(ap, Ap::FullHop | Ap::JumpLate(_, true) | Ap::DashFull(_) | Ap::FullFF(_) | Ap::Rar(_) | Ap::TurnJump(_) | Ap::Ferps)
            || (ap == Ap::Drift && !b.grounded);

        let down = air && t >= 3 && (t as usize) < HORIZON && path[t as usize].1 < path[t as usize - 1].1 - 0.05
            && path[t as usize - 1].1 < path[t as usize - 2].1 - 0.05

            && (press as usize) >= 2 && (press as usize) < HORIZON
            && path[press as usize].1 < path[press as usize - 1].1 - 0.05
            && path[press as usize - 1].1 < path[press as usize - 2].1 - 0.05;
        if !full || (!down && demo_rule.is_none()) { return KCand { value: -1.0, ..base }; }

        let dashed = matches!(ap, Ap::DashFull(d) if d > 0 || b.dashing) || matches!(ap, Ap::FullFF(d) if d > 0 && d < 100);
        if k.dash_nair && after_ewgf && b.grounded && !dashed && demo_rule.is_none() { return KCand { value: -1.0, ..base }; }

        if air_land.is_some() && busy_after <= 16 { route += 3.0; }

        if matches!(ap, Ap::DashFull(_)) || matches!(ap, Ap::FullFF(d) if d > 0 && d < 100) { route += 2.0; }
    }

    let pct_link = prev.map_or(1.0, |p| (k.pct_links)(p, m.id, o.percent));
    if pct_link <= 0.0 { return KCand { value: -1.0, ..base }; }

    if m.kind == Kind::Grab {
        let (v, kills) = grab_value(o, ox, oy, by, facing, w, b.rage, m.id);

        if m.id == K::HeavensDoor && !kills && !b.rage { return KCand { value: -1.0, ..base }; }

        if m.id == K::Gates && o.percent < 80.0 && !kills { return KCand { value: -1.0, ..base }; }

        if let Some(p) = prev { if !routes::allowed(p, m.id, spot) && !(kills && routes::kill_ok(p, m.id, spot)) { return KCand { value: -1.0, ..base }; } }
        return KCand { value: v - t as f32 * 0.05 + if kills { 0.0 } else { route }, kills, ..base };
    }

    if o.body.weak_hit_armor && m.hit_g.damage < 6.0 && o.percent < 70.0 { return KCand { value: -1.0, ..base }; }

    let mut hit = if grounded_opp { m.hit_g } else { m.hit_a };

    let active_k = (t + 1).saturating_sub(press + m.startup);
    if let Some(late) = data::late(m.id, active_k) { hit = late; }
    let mut spiked = false;
    if !grounded_opp {
        if let Some((zone, sweet, frames)) = data::sweet(m.id) {
            let (ow, oh, oyoff) = opp_box(o, k);

            if active_k < frames && depth(&zone, facing, bx, by, ox, oy + oyoff, ow, oh) > k.sweet_margin { hit = sweet; spiked = true; }
        }
    }

    if prev == Some(K::Ewgf) && m.id == K::Nair && !grounded_opp && !spiked && !off { return KCand { value: -1.0, ..base }; }

    hit.hs_mul = (k.calib)(m.id, grounded_opp);
    let sf = (k.stale)(m.id);
    let rage_mult = if b.rage { ks::RAGE_DAMAGE } else { 1.0 };

    let chain = data::chain(m.id);
    let pre_dmg = chain.map_or(0.0, |c| c.pre) * sf * physics::ONE_V_ONE_DAMAGE * rage_mult;
    let pct0 = o.percent + pre_dmg;
    let dmg = hit.damage * sf * physics::ONE_V_ONE_DAMAGE * rage_mult + pre_dmg;
    let pct = o.percent + dmg;

    let lf = if m.id == K::Bair { -facing } else { facing };
    let kills = kills(&hit, pct0, &o.body, ox, oy, lf, grounded_opp, w, sf, b.rage);

    if m.id == K::Du && !kills { return KCand { value: -1.0, ..base }; }

    if matches!(m.id, K::SpinDemon | K::Csk) && !kills { return KCand { value: -1.0, ..base }; }

    if m.id == K::Wgf && !kills { return KCand { value: -1.0, ..base }; }

    if m.id == K::Gates && o.percent < 80.0 && !kills { return KCand { value: -1.0, ..base }; }

    if m.id == K::HeavensDoor && !kills { return KCand { value: -1.0, ..base }; }

    if m.id == K::Usmash && b.in_shield && !kills { return KCand { value: -1.0, ..base }; }

    if after_ewgf && m.id == K::Dsmash && !grounded_opp { return KCand { value: -1.0, ..base }; }

    if after_ewgf && m.id == K::Du { return KCand { value: -1.0, ..base }; }

    if after_ewgf && m.id == K::Bair && !kills { return KCand { value: -1.0, ..base }; }

    let after_throw = matches!(prev, Some(K::Grab)) || prev.map_or(false, |p| { let n = data::get(p).name; n.contains("throw") || n == "lancer" });
    if after_throw && matches!(m.id, K::DFtilt1 | K::DFtilt12) && !kills { return KCand { value: -1.0, ..base }; }

    if matches!(m.id, K::DFtilt1 | K::DFtilt12) && !kills && prev != Some(K::DBtilt) { return KCand { value: -1.0, ..base }; }

    if m.id == K::Dtilt && !kills { return KCand { value: -1.0, ..base }; }

    if matches!(prev, Some(K::CrouchJab | K::Ewgf)) && !kills
        && matches!(m.id, K::Ftilt | K::Jab1 | K::Jab12 | K::FlashPunch | K::Btilt | K::Dtilt | K::UFtiltFull | K::Lsk | K::UBtilt) { return KCand { value: -1.0, ..base }; }

    if after_ewgf && matches!(m.id, K::Jab1 | K::Jab12) && !kills { return KCand { value: -1.0, ..base }; }

    if after_ewgf && m.id == K::Wings { return KCand { value: -1.0, ..base }; }

    if after_ewgf && m.id == K::WingsAir && b.grounded && !matches!(ap, Ap::FullHop | Ap::DashFull(_) | Ap::JumpLate(_, true)) { return KCand { value: -1.0, ..base }; }

    let on_plat = grounded_opp && w.floor_at(ox, oy).map_or(false, |f| f > 8.0);

    if on_plat && m.id == K::Dgf { route += 8.0; }

    let me_plat = b.y > 8.0 && w.floor_at(b.x, b.y + 1.0).map_or(false, |f| f > 8.0);
    if me_plat && prev == Some(K::Nair) && m.id == K::Dgf { route += 8.0; }

    let cj_low_ok = o.percent - 16.0 <= 13.0 && !b.rage;
    if after_ewgf && m.id == K::CrouchJab && !cj_low_ok && !grounded_opp && w.floor_at(ox, oy).map_or(true, |f| oy - f > 3.0) { return KCand { value: -1.0, ..base }; }

    if m.id == K::Du && matches!(prev, Some(K::Dgf | K::DevilFist))
        && !(kills && self::kills(&hit, (pct0 - 8.0).max(0.0), &o.body, ox, oy, lf, grounded_opp, w, sf, b.rage)) {
        return KCand { value: -1.0, ..base };
    }

    if m.id == K::DBtilt && matches!(prev, Some(K::Dgf | K::DevilFist)) { route += 15.0; }
    if m.id == K::DFtilt1 && prev == Some(K::DBtilt) { route += 15.0; }
    if m.id == K::Ewgf && prev == Some(K::DFtilt1) { route += 10.0; }

    if m.id == K::Usmash && after_ewgf && !grounded_opp && !desc { return KCand { value: -1.0, ..base }; }

    if let Some(p) = prev {
        if !routes::allowed(p, m.id, spot) {

            if !kills || !routes::kill_ok(p, m.id, spot) { return KCand { value: -1.0, ..base }; }
        }
    }

    if matches!(m.id, K::Wings | K::WingsAir) && !kills {
        return KCand { value: -1.0, ..base };
    }
    let launches = [launch(&hit, pct0, &o.body, lf, grounded_opp, -1.0, sf, b.rage),
                    launch(&hit, pct0, &o.body, lf, grounded_opp, 1.0, sf, b.rage)];

    let margin = o.actionable_in.saturating_sub(t).min(10) as f32;

    let flight = t.saturating_sub(o.frozen);

    let unsure = if !o.grounded && o.actionable_in > 0 && !o.in_move { (flight as f32 - 30.0).max(0.0) } else { 0.0 };
    let mut value = if kills { KILL_VALUE - t as f32 - 0.5 * unsure } else { dmg * data::pref(m.id) * link + route - t as f32 * 0.05 + 0.4 * margin - 0.1 * unsure };

    if spiked && prev == Some(K::Ewgf) && !kills { value += 4.0; }

    if !kills && value > 0.0 { value *= pct_link.clamp(0.25, 1.2); }

    if m.kind != Kind::Air && !grounded_opp && !low && prev.is_some() { value -= 0.6 * ((ox - bx).abs() - 6.0).max(0.0); }

    if !kills && m.id == K::Ewgf && o.para_ok_at(t) && pct < 110.0 { value += 6.0; }

    let enders = matches!(m.id, K::Du | K::Wings | K::WingsAir | K::Usmash | K::Fsmash | K::Dsmash | K::SpinDemon);
    if !kills && prev.is_some() && enders && o.percent < 100.0 {
        value -= 18.0;
    }
    let keeps = matches!(m.id, K::Ewgf | K::Nair | K::DevilFist | K::Dgf | K::CrouchJab);
    if !kills && prev.is_some() && keeps && o.percent < 110.0 { value += 6.0; }

    if m.id == K::CrouchJab && !kills && INFINITE_ON {

        let room = if facing > 0.0 { w.edges.1 - ox } else { ox - w.edges.0 };

        let link = if o.percent >= k.inf_min { 0.95 } else { k.cj_link.min(k.cdc_rel) };

        let reach = if loop_reaches_kill(pct, room) { 1.0 } else { 0.25 };
        value += cj_loop_bonus(link, pct) * (room / 40.0).clamp(0.2, 1.0) * reach;
    }

    let crumple = m.crumple && grounded_opp;
    if !kills {
        let worst = if launches[0].vx.abs() > launches[1].vx.abs() { launches[0] } else { launches[1] };
        let (ex, _) = physics::trajectory_end(ox, oy, &worst, &o.body, worst.hitstun.max(1));
        let offstage = ex < w.edges.0 || ex > w.edges.1;

        if !crumple && offstage { value += 15.0 * ((o.percent - 30.0) / 50.0).clamp(0.2, 1.0); }

        let a = hit.angle.rem_euclid(360.0);
        if !grounded_opp && (240.0..=300.0).contains(&a) && (ox < w.edges.0 + 4.0 || ox > w.edges.1 - 4.0) { value += 25.0; }
    }
    let mut c = KCand { value, kills, ..base };
    if !kills {
        let after_crouch = matches!(m.how, How::Crouch(..));

        let para = data::paralyze(m.id).filter(|_| o.para_ok_at(t));
        let (frozen, busy_after) = match para {
            Some(hm) => match k.para {
                Some((rel, act)) => {

                    let shift = busy_after as i32 - m.faf.saturating_sub(m.startup) as i32;
                    (rel.saturating_sub(1), (act as i32 + shift).max(0) as u32)
                }
                None => {

                    let kb = launches[0].kb.max(launches[1].kb);
                    let freeze = (kb * hm * 0.73).min(89.0) as u32;
                    let own = ((dmg * 0.65 + 6.0) * hm) as u32;
                    (freeze, busy_after + own)
                }
            },

            None => (chain.map_or(0, |c| c.gap), busy_after),
        };

        let landed = if air { air_land } else { None };
        let (nx, ny, ngr) = match landed { Some((lx, ly)) => (lx, ly, true), None => (bx, by, !air) };
        let nb = KBot { x: nx, y: ny, vx: 0.0, vy: 0.0, facing, grounded: ngr,
                        has_dj: landed.is_some() || (b.has_dj && !matches!(ap, Ap::DoubleJump | Ap::Ferps | Ap::Idj | Ap::Djc)),
                        busy: busy_after, in_shield: false, crouch_frames: if after_crouch { 6 } else { 0 }, rage: b.rage, wings_ok: b.wings_ok || landed.is_some(),
                        ctx: if !ngr { None } else if after_crouch { Some(Ctx::Crouch) } else { Some(Ctx::Stand) }, step_frame: 0, dashing: false,

                        cj_reps: if m.id == K::CrouchJab { if ap == Ap::Rep { b.cj_reps + 1 } else { 1 } } else { 0 },
                        repeat_in: if m.id == K::CrouchJab { (press + 16).saturating_sub(t) } else { 0 },
                        smash_ok: true, buffer_ok: ngr, early_ok: !has_followup(m.id), jump_k: 0, air_k: 0, jump_held: false, lsk_risk: false };

        let no_para = if para.is_some() { planner::NO_PARA_FRAMES.saturating_sub(1) } else { o.no_para.saturating_sub(t + 1) };
        let mk = |l: &Launch| if crumple {
            OppState { x: ox, y: oy, vx: 0.0, vy: 0.0, grounded: true, percent: pct, actionable_in: CRUMPLE_FRAMES,
                       body: o.body, lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para, grav: 0.0, cap: 0.0 }
        } else {
            let (rate, rate_t) = physics::speed_up(l.hitstun);
            OppState { x: ox, y: oy, vx: l.vx, vy: l.vy, grounded: false, percent: pct, actionable_in: frozen + actionable_after(l),
                       body: o.body, lands_untechable: l.kb <= physics::TUMBLE_KB && k.landing_keeps, in_move: false, lying: false, rate, rate_t, frozen, no_para, grav: 0.0, cap: 0.0 }
        };
        let nos = [mk(&launches[0]), mk(&launches[1])];

        let adv = nos[0].actionable_in.min(nos[1].actionable_in) as i32 - busy_after as i32;
        if adv < 0 { c.value -= ADV_PENALTY * (-adv).min(30) as f32; }
        branches.push(Branch { c, nb, nos, immediate: c.value });
    }
    c
}

pub const LOOP_EXIT_ROOM: f32 = 9.0;

pub const LOOP_ADV: f32 = 8.0;
pub const LOOP_DMG: f32 = 3.2;

pub const LOOP_EDGE_KILL_PCT: f32 = 100.0;

pub fn loop_end_pct(pct: f32, room: f32) -> f32 { pct + (room - LOOP_EXIT_ROOM).max(0.0) / LOOP_ADV * LOOP_DMG }

pub fn loop_reaches_kill(pct: f32, room: f32) -> bool { loop_end_pct(pct, room) >= LOOP_EDGE_KILL_PCT }

pub fn room_behind(b: &KBot, o: &OppState, w: &World) -> f32 {
    let (e0, e1) = w.plats[..w.n_plats.min(4)].iter().find(|&&(py, x0, x1)| o.y > 1.0 && (o.y - py).abs() < 2.0 && o.x >= x0 - 1.0 && o.x <= x1 + 1.0)
        .map_or(w.edges, |&(_, x0, x1)| (x0, x1));
    if o.x >= b.x { e1 - o.x } else { o.x - e0 }
}

pub const INFINITE_ON: bool = true;

pub const LOOP_KILL_PCT: f32 = 110.0;

pub fn cj_loop_bonus(link: f32, pct: f32) -> f32 {
    let p = link.clamp(0.0, 0.97);
    let needed = (LOOP_KILL_PCT - pct) / 6.0;
    if needed <= 0.0 { return 0.0; }
    let hits = (p / (1.0 - p)).min(needed);
    3.0 * hits + 100.0 * p.powf(needed + 1.0)
}

pub fn throw_kills_with(t: data::KThrow, pct: f32, body: &Body, bx: f32, by: f32, facing: f32, w: &World, rage: bool, nodi: bool) -> bool {
    let td = data::throw(t);
    let dir = if td.stick.0 == 0.0 { facing } else { td.stick.0 * facing };
    let pre = pct + td.pre * physics::ONE_V_ONE_DAMAGE * if rage { ks::RAGE_DAMAGE } else { 1.0 };
    let (x, y) = (bx + td.at.0 * facing, by + td.at.1);
    if nodi { kills_nodi(&td.hit, pre, body, x, y, dir, td.grounded, w, 1.0, rage) } else { kills(&td.hit, pre, body, x, y, dir, td.grounded, w, 1.0, rage) }
}
pub fn throw_kills(t: data::KThrow, pct: f32, body: &Body, bx: f32, by: f32, facing: f32, w: &World, rage: bool) -> bool {
    throw_kills_with(t, pct, body, bx, by, facing, w, rage, false)
}

pub fn throw_margin(t: data::KThrow, pct: f32, body: &Body, bx: f32, by: f32, facing: f32, w: &World, rage: bool) -> f32 {
    throw_margin_with(t, pct, body, bx, by, facing, w, rage, false)
}
pub fn throw_margin_with(t: data::KThrow, pct: f32, body: &Body, bx: f32, by: f32, facing: f32, w: &World, rage: bool, nodi: bool) -> f32 {
    margin_of(pct, |p: f32| throw_kills_with(t, p, body, bx, by, facing, w, rage, nodi))
}

pub fn rage_drive_margin_with(pct: f32, body: &Body, bx: f32, by: f32, facing: f32, w: &World, nodi: bool) -> f32 {
    let (x, y) = (bx + 8.0 * facing, by);
    margin_of(pct, |p: f32| if nodi { kills_nodi(&data::RAGE_DRIVE_STD, p, body, x, y, facing, true, w, 1.0, true) }
                            else { kills(&data::RAGE_DRIVE_STD, p, body, x, y, facing, true, w, 1.0, true) })
}
fn margin_of(pct: f32, k: impl Fn(f32) -> bool) -> f32 {
    if k(pct) {
        let (mut lo, mut hi) = (0.0f32, pct);
        for _ in 0..10 { let mid = (lo + hi) / 2.0; if k(mid) { hi = mid } else { lo = mid } }
        pct - hi
    } else {
        let (mut lo, mut hi) = (pct, 400.0f32);
        if !k(hi) { return -400.0; }
        for _ in 0..10 { let mid = (lo + hi) / 2.0; if k(mid) { hi = mid } else { lo = mid } }
        pct - hi
    }
}

pub fn grab_value(o: &OppState, ox: f32, oy: f32, by: f32, facing: f32, w: &World, rage: bool, id: K) -> (f32, bool) {
    if id == K::Gates {

        let mult = physics::ONE_V_ONE_DAMAGE * if rage { ks::RAGE_DAMAGE } else { 1.0 };
        let pre = o.percent + data::GATES_PRE * mult;
        let kx = ox - 8.0 * facing;
        let (x, y) = (kx - 14.0 * facing, by + 7.0);
        if !w.on_floor(ox, oy) { return (-1.0, false); }
        if kills(&data::GATES_THROW, pre, &o.body, x, y, facing, false, w, 1.0, rage) { return (KILL_VALUE - 35.0, true); }
        return ((data::GATES_PRE + data::GATES_THROW.damage) * mult, false);
    }
    if id == K::RageDrive {

        if !rage { return (-1.0, false); }
        if kills(&data::RAGE_DRIVE, o.percent, &o.body, ox, oy.max(by), facing, true, w, 1.0, true) { return (KILL_VALUE - 5.0, true); }
        return (data::RAGE_DRIVE.damage * physics::ONE_V_ONE_DAMAGE * ks::RAGE_DAMAGE * 0.4, false);
    }
    if id == K::HeavensDoor {

        let hit = if rage { data::RAGE_DRIVE_STD } else { data::get(K::HeavensDoor).hit_g };
        if kills(&hit, o.percent, &o.body, ox, by, facing, true, w, 1.0, rage) { return (KILL_VALUE - 25.0, true); }
        return (hit.damage * physics::ONE_V_ONE_DAMAGE * if rage { ks::RAGE_DAMAGE } else { 1.0 }, false);
    }
    if !w.on_floor(ox, oy) { return (-1.0, false); }
    if rage && kills(&data::RAGE_DRIVE_STD, o.percent, &o.body, ox, oy, facing, true, w, 1.0, true) { return (KILL_VALUE - 20.0, true); }
    let mut best = 0.0f32;
    let bx = ox - 8.0 * facing;
    for t in data::THROWS {
        if throw_kills(t, o.percent, &o.body, bx, by, facing, w, rage) { return (KILL_VALUE - 30.0, true); }
    }
    for t in data::THROWS {
        let td = data::throw(t);
        let dmg = (td.pre + td.hit.damage) * physics::ONE_V_ONE_DAMAGE;

        let follow = if t == data::KThrow::D && o.percent < 90.0 { 17.0 } else { 0.0 };
        best = best.max(dmg + follow);
    }
    (best, false)
}

pub fn ferps_fall(steps: &mut Vec<Step>, from: u32, until: u32, ff: u32, land: u32, drift: BotInput) {
    let down = BotInput::stick(0.0, -1.0);

    let taps = if ff > 0 { [ff.saturating_sub(2), ff, ff + 2] } else { [u32::MAX; 3] };
    let mut run: Option<(u32, BotInput)> = None;
    for f in from..until {
        let i = if land > 0 && f >= land { BotInput::neutral() }
            else if taps.contains(&f) && (land == 0 || f + 2 <= land) { down }
            else { drift };
        match run {
            Some((n, prev)) if prev == i => run = Some((n + 1, prev)),
            _ => { if let Some((n, prev)) = run { steps.push(Step::Hold(n, prev)); } run = Some((1, i)); }
        }
    }
    if let Some((n, prev)) = run { steps.push(Step::Hold(n, prev)); }
}

pub fn ferps_landing(b: &KBot, dir: f32, w: &World, k: &Know, py: f32) -> Option<(u32, u32, f32, u32)> {
    let (path, fp) = bot_path(b, Ap::Ferps, dir, w, k, py);
    let land = landing_in(b, &path)?;
    let (x, y, _) = path[land as usize];
    (fp.nair > 0 && (y - py).abs() <= 1.0).then_some((land, fp.ff, x, ferps_late(b, k, py)))
}

pub fn to_steps(c: &KCand, b: &KBot, variant: &dyn Fn(K, Ctx) -> usize, cd_variant: &dyn Fn(Ctx) -> usize, halt: &Halt) -> (Vec<Step>, u32) {
    let m = data::get(c.mv);
    let drift = BotInput::stick(c.dir, 0.0);
    let fwd = |i: BotInput| -> BotInput { let mut i = i; if c.facing < 0.0 { i.stick_x = i.stick_x.saturating_neg(); i.cstick_x = i.cstick_x.saturating_neg(); } i };
    let df = BotInput { stick_x: 90, stick_y: -90, ..BotInput::neutral() };
    let mut steps: Vec<Step> = Vec::new();
    let in_step = b.ctx == Some(Ctx::Step);
    let crouch_frames = if c.ap == Ap::Wait && c.ctx == Ctx::Crouch {
        if in_step { c.wait.saturating_sub(step_free_in(b.step_frame, halt, true)) } else { b.crouch_frames + c.wait }
    } else { 0 };
    let (mut mv_steps, press_off) = cmd::steps_for(c.mv, variant(c.mv, c.ctx), c.ctx, crouch_frames, 0);

    let early = press_off == 0 && early_press(c, b);

    if b.in_shield && c.ap == Ap::Wait {
        let sh = BotInput { shield: true, ..BotInput::neutral() };
        match c.mv {
            K::Grab => {
                let pre = c.wait.saturating_sub(ks::SHIELD_GRAB.saturating_sub(m.startup));
                if pre > 0 { steps.push(Step::Hold(pre, sh)); }
                steps.push(Step::Hold(3, BotInput { shield: true, grab: true, ..BotInput::neutral() }));
                return (steps, pre);
            }
            K::Wings => {
                if c.wait > 0 { steps.push(Step::Hold(c.wait, sh)); }
                steps.push(Step::Hold(2, BotInput { special: true, ..BotInput::stick(0.0, 1.0) }));
                steps.push(Step::Hold(4, BotInput::stick(0.0, 1.0)));
                return (steps, c.wait);
            }
            K::Usmash => {
                let pre = c.wait.saturating_sub(1);
                if pre > 0 { steps.push(Step::Hold(pre, sh)); }
                steps.push(Step::Hold(1, BotInput { jump: true, ..BotInput::neutral() }));

                steps.push(Step::Hold(3, BotInput { cstick_y: 127, smash: true, ..BotInput::neutral() }));
                steps.push(Step::Hold(6, BotInput::neutral()));
                return (steps, pre + 1);
            }
            _ => {}
        }
    }
    match c.ap {
        Ap::Wait => {
            if in_step && c.ctx != Ctx::Step {
                let crouch = c.ctx == Ctx::Crouch;
                let s = b.step_frame;
                if let Some(at) = halt.stop_at(s, crouch) {

                    let m = if crouch { halt.crouch_m } else { halt.stand_m };
                    let pre = at.saturating_sub(s + 1);
                    let nn = halt.neutral(crouch);
                    if pre > nn { steps.push(Step::Hold(pre - nn, fwd(df))); }
                    let hold = crate::brain::kz::early_hold(m).min(c.wait.saturating_sub(pre).max(1));
                    if nn > 0 { steps.push(Step::Hold(nn, BotInput::neutral())); }
                    steps.push(Step::Hold(hold, fwd(crate::brain::kz::early_input(m))));
                    let rest = c.wait.saturating_sub(pre + hold);
                    let kind = if crouch { crate::brain::kz::EarlyKind::Crouch } else { crate::brain::kz::EarlyKind::Stand };
                    if rest > 0 { steps.push(Step::Hold(rest, crate::brain::kz::early_after_for(kind))); }
                } else {

                    let keep = 3u32.saturating_sub(s).min(c.wait);
                    if keep > 0 { steps.push(Step::Hold(keep, fwd(df))); }
                    if c.wait > keep { steps.push(Step::Hold(c.wait - keep, if crouch { BotInput::stick(0.0, -1.0) } else { BotInput::neutral() })); }
                }
            } else if in_step {

                if c.wait > 0 { steps.push(Step::Hold(c.wait, fwd(df))); }
            } else if c.wait > 0 {

                let crouchy = c.ctx == Ctx::Crouch;

                let dashy = b.dashing && matches!(c.mv, K::DashAttack | K::Grab);

                let hold = if crouchy { BotInput::stick(0.0, -1.0) } else if dashy { BotInput { stick_x: (c.facing.signum() * DASH_HOLD as f32) as i8, ..BotInput::neutral() } } else { BotInput::neutral() };

                let w = if early { c.wait - 1 } else { c.wait };
                if w > 0 { steps.push(Step::Hold(w, hold)); }
            }
        }
        Ap::Cd => {
            let mut used = 0u32;
            if !in_step {
                if b.busy > 0 { steps.push(Step::Hold(b.busy, BotInput::neutral())); used = b.busy; }
                let from = b.ctx.unwrap_or(Ctx::Stand);
                if let Some((seq, _)) = cmd::cd_frames(cd_variant(from), from) {
                    for i in seq { steps.push(Step::Hold(1, fwd(i))); used += 1; }
                }
            }

            if c.wait > used { steps.push(Step::Hold(c.wait - used, fwd(df))); }
        }
        Ap::Walk => { if c.wait > 0 { steps.push(Step::Hold(c.wait, BotInput::stick(c.dir * 0.5, 0.0))); } }

        Ap::Rep => {
            if c.wait > 0 { steps.push(Step::Hold(c.wait, BotInput::stick(0.0, -1.0))); }
            steps.push(Step::Hold(2, BotInput { attack: true, ..BotInput::stick(0.0, -1.0) }));
            steps.push(Step::Hold(4, BotInput::stick(0.0, -1.0)));
            return (steps, c.press);
        }

        Ap::Cdc => {

            let s0 = c.aux;
            if s0 > 0 { steps.push(Step::Hold(s0, BotInput::stick(0.0, -1.0))); }
            steps.push(Step::Hold(1, fwd(BotInput { stick_x: 90, stick_y: -90, ..BotInput::neutral() })));
            steps.push(Step::Hold(1, BotInput::stick(0.0, -1.0)));
            steps.push(Step::Hold(1, fwd(BotInput { stick_x: 90, stick_y: -90, ..BotInput::neutral() })));

            if let Some((lag, nn, ax, ay)) = halt.inf {
                if lag > 0 { steps.push(Step::Hold(lag, fwd(df))); }
                if nn > 0 { steps.push(Step::Hold(nn, BotInput::neutral())); }
                let ang = fwd(BotInput { stick_x: ax, stick_y: ay, ..BotInput::neutral() });
                let used = s0 + 3 + lag + nn;
                if c.mv != K::CrouchJab {
                    if c.wait > used { steps.push(Step::Hold(c.wait - used, ang)); }
                    steps.extend(mv_steps);
                    return (steps, c.wait.max(used) + press_off);
                }
                if c.press > used { steps.push(Step::Hold(c.press - used, ang)); }
                steps.push(Step::Hold(2, BotInput { attack: true, ..ang }));
                steps.push(Step::Hold(4, ang));
                return (steps, c.press);
            }

            let pre = halt.cdc_at().saturating_sub(2);
            let nn = halt.crouch_n;
            if pre > nn { steps.push(Step::Hold(pre - nn, fwd(df))); }
            if nn > 0 { steps.push(Step::Hold(nn, BotInput::neutral())); }
            let hold = crate::brain::kz::early_hold(halt.crouch_m);
            steps.push(Step::Hold(hold, fwd(crate::brain::kz::early_input(halt.crouch_m))));
            let used = s0 + 3 + pre + hold;

            let down = BotInput { stick_x: 0, stick_y: halt.cdc_down, ..BotInput::neutral() };
            if c.mv != K::CrouchJab {
                if c.wait > used { steps.push(Step::Hold(c.wait - used, BotInput::stick(0.0, -1.0))); }
                steps.extend(mv_steps);
                return (steps, c.wait.max(used) + press_off);
            }
            if c.press > used { steps.push(Step::Hold(c.press - used, down)); }
            steps.push(Step::Hold(2, BotInput { attack: true, ..down }));
            steps.push(Step::Hold(4, down));
            return (steps, c.press);
        }

        Ap::DashJump(d) => {
            let d = d as u32;
            if b.busy > 0 { steps.push(Step::Hold(b.busy, BotInput::neutral())); }
            steps.push(Step::Hold(d.max(1), drift));
            steps.push(Step::Hold(1, BotInput { jump: true, ..drift }));
            let used = b.busy + d.max(1) + 1;
            if c.wait > used { steps.push(Step::Hold(c.wait - used, drift)); }
        }

        Ap::DashFull(d) => {
            let d = d as u32;
            if b.busy > 0 { steps.push(Step::Hold(b.busy, BotInput::neutral())); }
            if d > 0 { steps.push(Step::Hold(d, drift)); }
            steps.push(Step::Hold(FULL_HOLD, BotInput { jump: true, ..drift }));
            let used = b.busy + d + FULL_HOLD;
            if c.wait > used { steps.push(Step::Hold(c.wait - used, drift)); }
        }

        Ap::FullFF(d) => {
            let (dn, wn) = ff_parts(d);
            if b.busy > 0 { steps.push(Step::Hold(b.busy, BotInput::neutral())); }
            if wn > 0 { steps.push(Step::Hold(wn, BotInput::neutral())); }
            if dn > 0 { steps.push(Step::Hold(dn, drift)); }
            steps.push(Step::Hold(FULL_HOLD, BotInput { jump: true, ..drift }));
            let mut used = b.busy + dn + wn + FULL_HOLD;
            if c.ff > used { steps.push(Step::Hold(c.ff - used, drift)); used = c.ff; }
            steps.push(Step::Hold(2, BotInput::stick(0.0, -1.0)));
            used += 2;
            if c.wait > used { steps.push(Step::Hold(c.wait - used, drift)); }
        }

        Ap::Rar(d) => {
            let d = d as u32;
            if b.busy > 0 { steps.push(Step::Hold(b.busy, BotInput::neutral())); }
            if d > 0 { steps.push(Step::Hold(d, drift)); }

            steps.push(Step::Hold(1, BotInput::stick(-c.dir * if d > 0 { 1.0 } else { 0.5 }, 0.0)));
            steps.push(Step::Hold(FULL_HOLD, BotInput { jump: true, ..BotInput::neutral() }));
            let used = b.busy + d + 1 + FULL_HOLD;
            if c.wait > used { steps.push(Step::Hold(c.wait - used, drift)); }
        }

        Ap::TurnJump(d) => {
            let d = d as u32;
            if b.busy + d > 0 { steps.push(Step::Hold(b.busy + d, BotInput::neutral())); }
            steps.push(Step::Hold(1, BotInput::stick(-c.facing, 0.0)));
            steps.push(Step::Hold(2, BotInput { jump: true, ..BotInput::stick(c.facing, 0.0) }));
            steps.push(Step::Hold(FULL_HOLD - 2, BotInput { jump: true, ..BotInput::neutral() }));
            let used = b.busy + d + 1 + FULL_HOLD;
            if c.wait > used { steps.push(Step::Hold(c.wait - used, BotInput::neutral())); }
        }

        Ap::Dash => {
            if c.wait > 0 {
                let flick = c.wait.min(2);
                steps.push(Step::Hold(flick, drift));
                if c.wait > flick { steps.push(Step::Hold(c.wait - flick, BotInput { stick_x: (c.dir.signum() * DASH_HOLD as f32) as i8, ..BotInput::neutral() })); }
            }
        }

        Ap::ShortHop => {
            let pre = b.busy.saturating_sub(1);
            if pre > 0 { steps.push(Step::Hold(pre, BotInput::neutral())); }
            steps.push(Step::Hold(1, BotInput { jump: true, ..BotInput::neutral() }));
            let squat = ks::JUMP_SQUAT.min(c.wait.saturating_sub(pre + 1));
            if squat > 0 { steps.push(Step::Hold(squat, BotInput::neutral())); }
            if c.wait > pre + 1 + squat { steps.push(Step::Hold(c.wait - pre - 1 - squat, drift)); }
        }

        Ap::FullHop => {
            let pre = b.busy.saturating_sub(1);
            if pre > 0 { steps.push(Step::Hold(pre, BotInput::neutral())); }
            let total = c.wait.max(b.busy + FULL_HOLD) - pre;

            let squat = (b.busy - pre + FULL_HOLD).min(total);
            steps.push(Step::Hold(squat, BotInput { jump: true, ..BotInput::neutral() }));
            if total > squat { steps.push(Step::Hold(total - squat, BotInput { jump: true, ..drift })); }
        }

        Ap::JumpLate(d, full) => {
            let before = b.busy + d as u32;
            if before > 0 { steps.push(Step::Hold(before, BotInput::neutral())); }
            let hold = if full { FULL_HOLD } else { 1 };
            steps.push(Step::Hold(hold, BotInput { jump: true, ..BotInput::neutral() }));

            let rest = (ks::JUMP_SQUAT + 1 - hold).min(c.wait.saturating_sub(before + hold));
            if rest > 0 { steps.push(Step::Hold(rest, BotInput::neutral())); }
            let used = before + hold + rest;
            if c.wait > used { steps.push(Step::Hold(c.wait - used, drift)); }
        }
        Ap::DoubleJump | Ap::Djc => {

            let pre = if b.jump_held { b.busy.max(1) } else { b.busy.saturating_sub(1) };
            if pre > 0 { steps.push(Step::Hold(pre, drift)); }
            steps.push(Step::Hold(1, BotInput { jump: true, ..drift }));
            if c.wait > pre + 1 { steps.push(Step::Hold(c.wait - pre - 1, drift)); }
        }

        Ap::Drift => { let w = if early { c.wait - 1 } else { c.wait }; if w > 0 { steps.push(Step::Hold(w, drift)); } }
        Ap::Idj => {

            let js = ks::JUMP_SQUAT;

            let pre = b.busy.saturating_sub(1);
            if pre > 0 { steps.push(Step::Hold(pre, BotInput::neutral())); }

            steps.push(Step::Hold(js + (b.busy - pre), BotInput { jump: true, ..BotInput::neutral() }));
            steps.push(Step::Hold(1, drift));
            steps.push(Step::Hold(1, BotInput { jump: true, ..drift }));
            let to_aerial = c.aux.saturating_sub(b.busy + js + 2);
            if to_aerial > 0 { steps.push(Step::Hold(to_aerial, drift)); }
        }
        Ap::Ferps => {

            let js = ks::JUMP_SQUAT;
            let used = if c.dir != 0.0 {

                if b.busy > 0 { steps.push(Step::Hold(b.busy, BotInput::neutral())); }
                steps.push(Step::Hold(FERPS_RAR, drift));
                steps.push(Step::Hold(1, BotInput::stick(-c.dir, 0.0)));
                steps.push(Step::Hold(js, BotInput { jump: true, ..BotInput::neutral() }));
                b.busy + FERPS_RAR + 1 + js
            } else {
                let pre = b.busy.saturating_sub(1);
                if pre > 0 { steps.push(Step::Hold(pre, BotInput::neutral())); }

                steps.push(Step::Hold(js + (b.busy - pre), BotInput { jump: true, ..BotInput::neutral() }));
                b.busy + js
            };

            let before_dj = c.aux.saturating_sub(1).saturating_sub(used).max(1);
            steps.push(Step::Hold(before_dj, drift));
            steps.push(Step::Hold(1, BotInput { jump: true, ..drift }));
            let to_nair = c.aux.saturating_sub(used + before_dj + 1);
            if to_nair > 0 { steps.push(Step::Hold(to_nair, drift)); }

            steps.push(Step::Hold(1, BotInput { attack: true, ..BotInput::neutral() }));

            let until = if m.kind == Kind::Air { c.land.max(c.aux + 10) + 2 } else { c.wait };
            ferps_fall(&mut steps, c.aux + 1, until, c.ff, c.land, drift);
            if m.kind == Kind::Air { return (steps, c.press); }
        }
    }

    if early {
        let is_press = |i: &BotInput| i.attack || i.special || i.grab || i.cstick_x != 0 || i.cstick_y != 0;
        let held: u32 = mv_steps.iter().take_while(|s| matches!(s, Step::Hold(_, i) if is_press(i))).map(|s| match s { Step::Hold(n, _) | Step::Track(n, _) | Step::Aim(n, _, _) | Step::Chase(n, _, _, _) | Step::Under(n, _, _, _, _) | Step::NairWhen(n, _, _, _) => *n }).sum();
        if held < 2 { if let Some(Step::Hold(n, _)) = mv_steps.first_mut() { *n += 2 - held; } }
    }

    for s in mv_steps {
        match s {
            Step::Hold(n, i) => {
                let mut i = fwd(i);

                if m.kind == Kind::Air && i.stick_x == 0 && i.stick_y == 0 && !i.attack { i.stick_x = drift.stick_x; }
                steps.push(Step::Hold(n, i));
            }
            other => steps.push(other),
        }
    }

    let track = m.active_end.saturating_sub(m.startup) + 2;
    if m.kind == Kind::Air && m.id != K::Dair {

        if c.ff > 0 && c.ap != Ap::Ferps && !matches!(c.ap, Ap::FullFF(_)) {
            let used: u32 = steps.iter().map(|s| match s { Step::Hold(n, _) | Step::Track(n, _) | Step::Aim(n, _, _) | Step::Chase(n, _, _, _) | Step::Under(n, _, _, _, _) | Step::NairWhen(n, _, _, _) => *n }).sum();
            let until = c.ff.max(used + 1);
            steps.push(Step::Track(until - used, BotInput::neutral()));
            steps.push(Step::Hold(3, BotInput::stick(0.0, -1.0)));
            steps.push(Step::Hold(track, BotInput::neutral()));
        } else {
            steps.push(Step::Track(track, BotInput::neutral()));
        }
    }
    else if matches!(m.how, How::Crouch(..)) { steps.push(Step::Hold(track + 6, BotInput::stick(0.0, -1.0))); }
    else { steps.push(Step::Hold(track, BotInput::neutral())); }
    (steps, c.press)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::brain::physics::BlastZones;
    fn mario() -> Body { Body { weight: 98.0, gravity: 0.087, fall_speed: 1.5, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    pub fn world() -> World {
        World { edges: (-70.0, 70.0), bz: BlastZones { left: -240.0, right: 240.0, top: 190.0, bottom: -150.0 }, plats: [(0.0, 0.0, 0.0); 4], n_plats: 0 }
    }
    pub fn kaz(x: f32) -> KBot {
        KBot { x, y: 0.0, vx: 0.0, vy: 0.0, facing: 1.0, grounded: true, has_dj: true, busy: 0, in_shield: false, crouch_frames: 0,
               rage: false, wings_ok: true, ctx: Some(Ctx::Stand), step_frame: 0, dashing: false, cj_reps: 0, repeat_in: 0, smash_ok: false, buffer_ok: false, early_ok: true, jump_k: 0, air_k: 0, jump_held: false, lsk_risk: false }
    }
    pub fn reliab(id: K, ctx: Ctx) -> f32 { if cmd::Cmd::of(id).map_or(true, |c| c.n_variants(ctx) > 0) { 1.0 } else { 0.0 } }
    fn stale(_: K) -> f32 { 1.05 }
    fn dx(id: K) -> f32 { data::get(id).dx }
    fn lead(id: K, ctx: Ctx) -> u32 { cmd::lead_of(id, 0, ctx).unwrap_or(data::get(id).lead) }
    fn cdd(f: u32) -> f32 { data::cd::default_disp(f) }

    pub fn prior_calib(id: K, g: bool) -> f32 { crate::brain::kz::HitCalib::default().factor(id, g) }
    pub fn know() -> Know<'static> { Know { root_max_wait: u32::MAX, reliab: &reliab, links: &|_, _| 1.0, reach_fix: &|_| 0.0, stale: &stale, dx: &dx, lead: &lead, cd: &cdd, size: (9.0, 15.0), cdc_wait: 1, cdc_from: 0, cdc_rel: 0.6, landing_keeps: true, halt: Halt::default(), cj_link: 0.8, para: None, buffer_rel: 0.9, dj: DjModel::default(), facts: crate::brain::matchup::ComboFacts::UNKNOWN, calib: &prior_calib, fh_scale: 1.0, low_h: f32::MAX, lift: ks::AERIAL_LIFT, cj_pairs: false, inf_min: f32::MAX, pct_links: &|_, _, _| 1.0, sweet_margin: SWEET_MARGIN, dash_nair: false, demo: None, demo_ff: -1, ferps_ok: true } }
    pub fn opp(x: f32, y: f32, pct: f32, stun: u32) -> OppState {
        OppState { x, y, vx: 0.0, vy: 0.0, grounded: y <= 0.5, percent: pct, actionable_in: stun, body: mario(), lands_untechable: false, in_move: stun > 0, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 }
    }
    #[test]
    fn v58_ground_follow_up_goes_under_him() {

        let (w, k) = (world(), know());
        for (dx, y) in [(18.0f32, 25.0f32), (14.0, 30.0), (20.0, 20.0)] {
            let mut o = opp(dx, y, 123.0, 45); o.in_move = false; o.vy = 0.5; o.vx = 0.1;
            let Some(c) = best_from(&kaz(0.0), &o, &w, &k, 1, &[K::Ewgf]) else { continue };
            if !matches!(c.mv, K::Usmash | K::Fsmash | K::Dsmash) { println!("lui à {dx}/{y} : {} ({})", data::get(c.mv).name, c.ap.name()); continue; }
            let gap = c.gap;
            println!("lui à {dx}/{y} : {} ({}), écart au contact {:.1}", data::get(c.mv).name, c.ap.name(), gap);
            assert!(gap <= 9.0, "{} à {:.1} unités de lui", data::get(c.mv).name, gap);
        }
    }
    #[test]
    fn v57_nair_after_ewgf_is_given_falling() {

        let (w, k) = (world(), know());
        let mut n_nair = 0;
        for (dx, y, vy, pct) in [(8.0f32, 8.0f32, 2.2f32, 20.0f32), (10.0, 10.0, 2.6, 30.0), (12.0, 12.0, 3.0, 40.0), (6.0, 6.0, 1.8, 15.0), (14.0, 14.0, 3.2, 50.0)] {
            let mut o = opp(dx, y, pct, 40); o.in_move = false; o.vy = vy; o.vx = 0.3;
            let line = plan_line(&kaz(0.0), &o, &w, &k, 3, &[K::Ewgf]);
            let names: Vec<String> = line.iter().map(|c| format!("{} ({})", data::get(c.mv).name, c.ap.name())).collect();
            println!("après EWGF, lui à {dx}/{y} ({pct} %) : {}", names.join(" > "));
            if let Some(c) = line.first().filter(|c| c.mv == K::Nair) {
                n_nair += 1;
                let (p, _) = bot_path(&kaz(0.0), c.ap, c.dir, &w, &k, 0.0);
                let t = c.hit_frame as usize;
                assert!(p[t].1 < p[t - 1].1, "nair en montée ({}), Kazuya {:.1} -> {:.1}", c.ap.name(), p[t - 1].1, p[t].1);
            }
        }
        println!("{n_nair} nair sur 5");
    }
    #[test]
    fn v56b_no_dash_attack_right_after_two_forward_flicks() {

        let (w, k) = (world(), know());
        let o = opp(14.0, 0.0, 40.0, 30);
        let mut b = kaz(0.0); b.dashing = true; b.ctx = None; b.vx = 1.58;
        let free = best(&b, &o, &w, &k, 1).map(|c| c.mv);
        b.lsk_risk = true;
        let risky = best(&b, &o, &w, &k, 1).map(|c| c.mv);
        println!("en dash : {:?} ; juste après deux coups de stick : {:?}", free, risky);
        assert_ne!(risky, Some(K::DashAttack));
    }
    #[test]
    fn v56b_air_up_b_waits_to_be_airborne() {

        let (w, k) = (world(), know());
        let mut seen = 0;
        for (dx, y) in [(6.0f32, 30.0f32), (10.0, 40.0), (14.0, 35.0), (4.0, 25.0)] {
            let mut o = opp(dx, y, 190.0, 40); o.in_move = false; o.vy = 0.5;
            let Some(c) = best_root(&kaz(0.0), &o, &w, &k, 1, &[], Some(&[K::WingsAir][..])) else { continue };
            let jump_at = match c.ap { Ap::DashJump(d) | Ap::DashFull(d) | Ap::JumpLate(d, _) => d as u32, Ap::ShortHop | Ap::FullHop => 0, _ => continue };
            seen += 1;
            println!("up B en l'air ({}) : bouton à {} (saut à {})", c.ap.name(), c.press, jump_at);
            assert!(c.press >= jump_at + ks::JUMP_SQUAT + 2, "B pendant le jumpsquat : up B au sol");
        }
        println!("{seen} cas avec saut");
    }
    #[test]
    fn v56_punish_prefers_moves_that_leave_kazuya_free() {

        let (w, k) = (world(), know());
        for (dx, lag, pct) in [(12.0f32, 30u32, 19.0f32), (16.0, 40, 30.0), (10.0, 24, 8.0)] {
            let o = opp(dx, 0.0, pct, lag);
            let Some((c, next)) = best_root_ext(&kaz(0.0), &o, &w, &k, 2, &[], None) else { panic!("aucune punition") };
            let adv = next.map(|(nb, no)| no.actionable_in as i32 - nb.busy as i32);
            println!("à {dx} unités, lag {lag}, {pct} % : {} ({}) contact {} f, avance après {:?}", data::get(c.mv).name, c.ap.name(), c.hit_frame, adv);
            assert!(c.kills || adv.map_or(true, |a| a >= -2), "{} laisse Kazuya {} frames en retard", data::get(c.mv).name, -adv.unwrap_or(0));
        }
    }

    fn hollow(kazuya: (f32, f32), opp: (f32, f32)) -> World {
        let mut w = World { edges: (-80.0, 80.0), bz: BlastZones { left: -240.0, right: 240.0, top: 190.0, bottom: -150.0 },
                            plats: [(26.1, -23.9, 23.9), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)], n_plats: 1 };
        w.stand(kazuya.0, kazuya.1);
        w.stand(opp.0, opp.1);
        w
    }
    #[test]
    fn v51_standing_on_a_platform_is_standing_on_a_floor() {

        let k = know();
        let mut b = kaz(3.0);
        b.y = 25.2;
        let o = OppState { in_move: true, ..opp(-20.0, 0.0, 13.0, 60) };
        let w = hollow((b.x, b.y), (o.x, o.y));
        assert!(w.on_floor(b.x, b.y), "debout sur la plateforme = sur un sol");
        assert!((w.plats[0].0 - 25.2).abs() < 0.01, "la plateforme prend la hauteur réelle : {}", w.plats[0].0);

        let (p, _) = bot_path(&b, Ap::Walk, -1.0, &w, &k, 0.0);
        assert!(!p[30].2 && (p[30].1 - 25.2).abs() < 0.01 && p[30].0 < 3.0 && p[30].0 > -8.0, "30 frames de marche sur la plateforme : {:?}", p[30]);

        for id in [K::Grab, K::Ewgf, K::Jab1, K::DFtilt1, K::Dgf, K::DashAttack] {
            let only = move |m: K, x: Ctx| if m == id { reliab(m, x) } else { 0.0 };
            let kc = Know { reliab: &only, ..know() };
            if let Some(c) = best(&b, &o, &w, &kc, 1) {
                panic!("{} trouvé depuis la plateforme : {} contact dans {} f", data::get(id).name, c.ap.name(), c.hit_frame);
            }
        }

        let old = World { plats: [(26.1, -23.9, 23.9), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)], n_plats: 1, ..world() };
        assert!((b.y - 26.1f32).abs() >= 0.8, "l'écart dépassait l'ancienne tolérance (0.8)");
        assert!(old.on_floor(b.x, b.y), "la nouvelle tolérance (1.5) suffit même sans la hauteur réelle");

        let mut b2 = kaz(-2.0); b2.y = 25.2;
        let o2 = OppState { in_move: true, ..opp(8.0, 25.2, 13.0, 40) };
        let o2 = OppState { grounded: true, ..o2 };
        let w2 = hollow((b2.x, b2.y), (o2.x, o2.y));
        let only = |m: K, x: Ctx| if m == K::Grab { reliab(m, x) } else { 0.0 };
        let kc = Know { reliab: &only, ..know() };
        assert!(best(&b2, &o2, &w2, &kc, 1).is_some(), "grab sur la plateforme, à sa hauteur");
    }
    #[test]
    fn v51_walk_is_as_slow_as_in_the_game() {

        let (w, k) = (world(), know());
        let (p, _) = bot_path(&kaz(0.0), Ap::Walk, 1.0, &w, &k, 0.0);
        assert!((p[22].0 - 6.75).abs() < 0.4, "23 frames de marche : {:.1} unités (labo : ~7)", p[22].0);

        for d in [14.0f32, 18.0, 22.0, 26.0, 30.0] {
            let o = OppState { in_move: true, ..opp(d, 0.0, 30.0, 45) };
            let only = |m: K, x: Ctx| if m == K::Ewgf && x == Ctx::Walk { 1.0 } else { 0.0 };
            let kc = Know { reliab: &only, ..know() };
            if let Some(c) = best(&kaz(0.0), &o, &w, &kc, 1) {
                assert_eq!(c.ap, Ap::Walk);
                let walked = if c.wait == 0 { 0.0 } else { p[c.wait as usize - 1].0 };
                let m = data::get(K::Ewgf);
                let reach = walked + m.reach.x1 + m.dx + 4.5;
                println!("lui à {d} : marche {} f = {:.1} unités, contact dans {} f (portée jusqu'à {:.1})", c.wait, walked, c.hit_frame, reach);
                assert!(reach >= d - 0.5, "à {d} : la marche réelle ({:.1}) ne l'amène pas à portée", walked);
            } else { println!("lui à {d} : pas d'EWGF en marchant dans son lag"); }
        }
    }

    #[test]
    fn v54_a_double_jump_is_a_new_press() {
        let mut b = kaz(0.0);
        b.grounded = false; b.y = 3.0; b.ctx = None; b.jump_held = true;
        let c = KCand { ap: Ap::Djc, dir: 0.0, mv: K::Nair, facing: 1.0, wait: 2, press: 2, hit_frame: 12,
                        value: 10.0, kills: false, ctx: Ctx::Stand, aux: 0, land: 0, ff: 0, end: 40, gap: 0.0, pred: None };
        let seq = flat(&to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default()).0);
        assert!(!seq[0].jump, "relâché d'abord : {:?}", seq[0]);
        assert!(seq[1].jump, "puis appuyé");
        assert!(seq[2].attack, "nair juste après");
        b.jump_held = false;
        let c2 = KCand { wait: 1, press: 1, ..c };
        let seq2 = flat(&to_steps(&c2, &b, &|_, _| 0, &|_| 0, &Halt::default()).0);
        assert!(seq2[0].jump && seq2[1].attack);
    }
    #[test]
    fn v54_double_jump_then_aerial_rises_like_in_the_game() {
        let w = world();
        let mut k = know();
        k.dj = crate::brain::kz::DjLearn { n: 44, delay: 5.8, height: 58.8, cn: 26, c_delay: 2.1, c_height: 20.1, xn: 26, c_vx: 0.77 }.model();
        let mut b = kaz(0.0);
        b.grounded = false; b.y = 1.6; b.vy = 1.6; b.ctx = None; b.jump_k = 1; b.jump_held = true;

        assert_eq!(dj_start(&b), 1);
        let (_, fp) = bot_path(&b, Ap::Djc, 0.0, &w, &k, 0.0);
        assert_eq!(fp.nair, 2, "aerial la frame après le double saut");

        b.jump_held = false;
        let (p, fp) = bot_path(&b, Ap::Djc, 0.0, &w, &k, 0.0);
        assert_eq!(fp.nair, 1);
        let real = [3.0f32, 3.0, 5.1, 7.0, 8.8, 10.5, 12.1, 13.6, 14.9, 16.2, 17.4, 18.4, 19.4, 20.2, 20.9, 21.5, 22.1, 22.5, 22.8];
        let ys: Vec<f32> = p[0..19].iter().map(|q| q.1).collect();
        println!("DJC prévu {:?}", ys.iter().map(|y| (y * 10.0).round() / 10.0).collect::<Vec<_>>());
        for (i, r) in real.iter().enumerate() { assert!((ys[i] - r).abs() <= 1.5, "frame {} après : prévu {:.1}, jeu {:.1}", i + 1, ys[i], r); }

        let (q, _) = bot_path(&b, Ap::DoubleJump, 0.0, &w, &k, 0.0);
        let top = q.iter().map(|z| z.1).fold(0.0f32, f32::max);
        assert!(top > 50.0, "double saut complet {:.0}", top);
        assert_eq!(dj_start(&b), 0);
    }
    #[test]
    fn v51_an_aerial_started_during_a_jump_sits_higher_than_the_jump() {

        let (w, k) = (world(), know());
        let b = kaz(0.0);
        let (p, _) = bot_path(&b, Ap::FullHop, 0.0, &w, &k, 0.0);
        let js = ks::JUMP_SQUAT as usize;
        let nair = data::get(K::Nair);
        let press = (js + 14) as u32;
        let lift = lift_for(&b, &k, nair, Ap::FullHop, &p, press);
        assert!((lift - 4.0).abs() < 0.01, "sursaut à la 15e frame : {}", lift);
        for i in 0..4usize {
            let (_, y, air) = lifted(&p, press, press as usize + i, lift);
            assert!(air && (y - 22.0).abs() <= 0.6, "frame {} du nair : {:.1} (labo 22)", i, y);
        }

        assert_eq!(lifted(&p, press, press as usize - 1, lift), p[press as usize - 1]);

        let l0 = (press as usize..HORIZON).find(|i| !p[*i].2).unwrap();
        let d = landing_delay(&p, l0, lift) as usize;
        assert!((2..=3).contains(&d), "{} frames de plus avant de se poser", d);
        assert!(lifted(&p, press, l0, lift).2 && lifted(&p, press, l0 + d - 1, lift).2, "encore en l'air quand le saut vide se pose");
        assert!(!lifted(&p, press, l0 + d, lift).2, "posé {} frames plus tard", d);

        assert_eq!(lift_for(&b, &k, nair, Ap::FullHop, &p, 3), 0.0);

        assert_eq!(lift_for(&b, &k, data::get(K::WingsAir), Ap::FullHop, &p, press), 0.0);
        assert_eq!(lift_for(&b, &k, data::get(K::Jab1), Ap::Wait, &p, press), 0.0);
        assert_eq!(lift_for(&b, &k, nair, Ap::Idj, &p, press), 0.0);

        let mut a = kaz(0.0);
        a.grounded = false; a.y = 16.0; a.ctx = None; a.air_k = 10;
        let (q, _) = bot_path(&a, Ap::Drift, 0.0, &w, &k, 0.0);
        assert!((lift_for(&a, &k, nair, Ap::Drift, &q, 0) - ks::AERIAL_LIFT[3]).abs() < 0.01);
        a.air_k = 0;
        assert_eq!(lift_for(&a, &k, nair, Ap::Drift, &q, 0), 0.0);
    }
    #[test]
    fn v51_short_hop_and_air_drift_follow_the_lab() {

        let (w, k) = (world(), know());
        let (p, _) = bot_path(&kaz(0.0), Ap::ShortHop, 1.0, &w, &k, 0.0);
        let js = ks::JUMP_SQUAT as usize;
        let lab = [2.0f32, 3.0, 4.0, 6.0, 7.0, 8.0, 9.0, 9.0, 10.0, 11.0, 11.0, 12.0, 12.0, 12.0, 12.0, 12.0, 12.0];
        for (i, want) in lab.iter().enumerate() {
            let y = p[js + i].1;
            assert!((y - want).abs() <= 0.6, "frame {} en l'air : {:.2} (labo {})", i + 1, y, want);
        }
        let top = p.iter().map(|q| q.1).fold(0.0f32, f32::max);
        assert!((top - ks::SHORT_HOP_APEX).abs() < 0.2, "sommet {:.2}", top);

        assert!(p[js].0.abs() < 0.001, "frame du décollage : pas encore de dérive ({:.3})", p[js].0);
        for n in 1..=10usize {
            let want = 0.04 * (n * (n + 1) / 2) as f32;
            assert!((p[js + n].0 - want).abs() < 0.02, "{} frames de dérive : {:.2} (labo {:.2})", n, p[js + n].0, want);
        }
    }
    #[test]
    fn v51_full_hop_follows_the_measured_arc() {

        let (w, k) = (world(), know());
        let (p, _) = bot_path(&kaz(0.0), Ap::FullHop, 1.0, &w, &k, 0.0);
        let js = ks::JUMP_SQUAT as usize;
        let lab = [3.0f32, 6.0, 8.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 17.0, 17.0, 18.0];
        for (i, want) in lab.iter().enumerate() {
            let y = p[js + i].1;
            assert!((y - want).abs() <= 0.6, "frame {} en l'air : {:.1} (labo {})", i + 1, y, want);
        }
        let top = p.iter().map(|q| q.1).fold(0.0f32, f32::max);
        assert!((top - ks::FULL_HOP_APEX).abs() < 0.3, "sommet {:.1}", top);

        let air = p.iter().filter(|q| q.2).count();
        assert!((33..=35).contains(&air), "{} frames en l'air", air);

        assert!(p[js].0.abs() < 0.2 && p[js + 16].0 > 4.0 && p[js + 16].0 < 9.0, "dérive : {:.1} puis {:.1}", p[js].0, p[js + 16].0);

        let mut air_b = kaz(0.0);
        air_b.grounded = false; air_b.y = 3.0; air_b.vy = 3.0; air_b.ctx = None; air_b.jump_k = 1;
        let (q, _) = bot_path(&air_b, Ap::Drift, 0.0, &w, &k, 0.0);
        let top2 = q.iter().map(|x| x.1).fold(0.0f32, f32::max);
        assert!((top2 - ks::FULL_HOP_APEX).abs() < 0.5, "en cours de saut : sommet {:.1} (pas 40)", top2);
        air_b.jump_k = 0;
        let (q0, _) = bot_path(&air_b, Ap::Drift, 0.0, &w, &k, 0.0);
        assert!(q0.iter().map(|x| x.1).fold(0.0f32, f32::max) > 35.0, "sans la table : la parabole de la vitesse lue montait à 40");

        let c = KCand { ap: Ap::FullHop, dir: 1.0, mv: K::Nair, facing: 1.0, wait: 20, press: 20, hit_frame: 27, value: 1.0, kills: false, ctx: Ctx::Stand, aux: 0, land: 0, ff: 0, end: 50, gap: 0.0, pred: None };
        let (steps, _) = to_steps(&c, &kaz(0.0), &|_, _| 0, &|_| 0, &Halt::default());
        let mut t = 0u32;
        for st in &steps {
            let (n, i) = match st { Step::Hold(n, i) | Step::Track(n, i) | Step::Aim(n, i, _) | Step::Chase(n, i, _, _) | Step::Under(n, i, _, _, _) => (*n, *i), Step::NairWhen(n, _, _, _) => (*n, BotInput { attack: true, ..BotInput::NEUTRAL }) };
            if t < ks::JUMP_SQUAT { assert!(i.jump && i.stick_x == 0, "jumpsquat : saut tenu, stick au neutre ({:?})", i); }
            t += n;
        }
    }
    #[test]
    fn v51_a_crouch_dash_move_must_start_during_the_crouch_dash() {

        let (w, k) = (world(), know());
        let mut b = kaz(0.0);
        b.ctx = Some(Ctx::Step); b.step_frame = 14;
        let only = |m: K, x: Ctx| if m == K::Du && x == Ctx::Step { 1.0 } else { 0.0 };
        let kc = Know { reliab: &only, ..know() };

        let far = OppState { in_move: true, ..opp(34.0, 0.0, 15.0, 60) };
        if let Some(c) = best(&b, &far, &w, &kc, 1) {
            assert!(b.step_frame + 1 + c.press <= data::cd::LEN - 2, "bouton à la frame {} du crouch dash", b.step_frame + 1 + c.press);
        }

        let near = OppState { in_move: true, ..opp(12.0, 0.0, 15.0, 60) };
        let c = best(&b, &near, &w, &kc, 1).expect("dragon uppercut depuis le crouch dash");
        assert!(b.step_frame + 1 + c.press <= data::cd::LEN - 2, "bouton à la frame {} du crouch dash", b.step_frame + 1 + c.press);
        let _ = k;
    }
    #[test]
    fn v51_high_moves_are_not_tried_on_a_ducking_opponent() {

        let w = world();
        let o = OppState { in_move: true, ..opp(10.0, 0.0, 13.0, 30) };
        let only = |m: K, x: Ctx| if m == K::Ewgf { reliab(m, x) } else { 0.0 };
        assert!(best(&kaz(0.0), &o, &w, &Know { reliab: &only, ..know() }, 1).is_some(), "debout : l'EWGF touche");
        assert!(best(&kaz(0.0), &o, &w, &Know { reliab: &only, low_h: 5.5, ..know() }, 1).is_none(), "baissé : l'EWGF passe au-dessus");

        let low = |m: K, x: Ctx| if m == K::CrouchJab { reliab(m, x) } else { 0.0 };
        assert!(best(&kaz(0.0), &o, &w, &Know { reliab: &low, low_h: 5.5, ..know() }, 1).is_some(), "le crouch jab touche un adversaire baissé");

        let air = opp(8.0, 14.0, 30.0, 40);
        let air = OppState { in_move: false, ..air };
        assert!(best(&kaz(0.0), &air, &w, &Know { reliab: &only, low_h: 5.5, ..know() }, 1).is_some(), "en l'air : hurtbox normale");
    }
    #[test]
    fn v51_dash_attack_is_not_a_forward_smash() {

        let b = kaz(0.0);
        let c = KCand { ap: Ap::Dash, dir: 1.0, mv: K::DashAttack, facing: 1.0, wait: 5, press: 5, hit_frame: 19, value: 1.0, kills: false, ctx: Ctx::Stand, aux: 0, land: 0, ff: 0, end: 50, gap: 0.0, pred: None };
        let (steps, press) = to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default());
        let mut frames: Vec<BotInput> = Vec::new();
        for st in &steps { let (n, i) = match st { Step::Hold(n, i) | Step::Track(n, i) | Step::Aim(n, i, _) | Step::Chase(n, i, _, _) | Step::Under(n, i, _, _, _) => (*n, *i), Step::NairWhen(n, _, _, _) => (*n, BotInput { attack: true, ..BotInput::NEUTRAL }) }; for _ in 0..n { frames.push(i); } }
        assert!(frames[0].stick_x == 127 && frames[1].stick_x == 127, "coup de stick à fond : le dash part");
        assert!(frames[2].stick_x > 40 && frames[2].stick_x < 90 && !frames[2].attack, "puis mi-course");
        let a = frames[press as usize];
        assert!(a.attack && a.stick_x > 40 && a.stick_x < 90, "A avec le stick à mi-course : {:?}", a);
    }
    #[test]
    fn v51_no_dash_from_shield() {
        let mut b = kaz(0.0);
        b.in_shield = true;
        let v = approaches(&b, false, &know(), true);
        assert!(!v.iter().any(|a| matches!(a, Ap::DashJump(_) | Ap::DashFull(_) | Ap::Rar(_) | Ap::TurnJump(_))), "{:?}", v);

        let (p, _) = bot_path(&b, Ap::Walk, 1.0, &world(), &know(), 0.0);
        assert!(p[ks::SHIELD_DROP as usize - 1].0.abs() < 0.01 && p[ks::SHIELD_DROP as usize + 5].0 > 0.3);
    }
    #[test]
    fn backdash_momentum_is_not_ignored() {

        let (w, k) = (world(), know());
        let mut b = kaz(0.0);
        b.vx = -1.5;

        let (p, _) = bot_path(&b, Ap::Walk, 1.0, &w, &k, 0.0);
        assert!(p[3].0 < 0.0, "il recule encore pendant les premières frames ({:.1})", p[3].0);
        let (q, _) = bot_path(&b, Ap::Wait, 1.0, &w, &k, 0.0);
        assert!(q[20].0 < -8.0 && q[20].0 > -12.0, "glissade du backdash : {:.1}", q[20].0);

        let mut wk = kaz(0.0);
        wk.vx = ks::WALK_MAX;
        wk.ctx = Some(Ctx::Walk);
        let (r, _) = bot_path(&wk, Ap::Walk, 1.0, &w, &k, 0.0);
        assert!((r[9].0 - 10.0 * ks::WALK_MAX).abs() < 0.3, "{:.1}", r[9].0);

        let (r, _) = bot_path(&kaz(0.0), Ap::Walk, 1.0, &w, &k, 0.0);
        assert!((r[21].0 - 6.4).abs() < 0.4, "22 frames de marche : {:.1}", r[21].0);
    }
    #[test]
    fn ewgf_combos_at_any_percent() {

        let m = data::get(K::Ewgf);
        let l0 = launch(&m.hit_g, 0.0, &mario(), 1.0, true, 0.0, 1.0, false);
        let l1 = launch(&m.hit_g, 120.0, &mario(), 1.0, true, 0.0, 1.0, false);
        assert!(l0.hitstun >= 55 && (l0.hitstun as i32 - l1.hitstun as i32).abs() < 8, "{} / {}", l0.hitstun, l1.hitstun);

        assert_eq!(actionable_after(&l0), 40);
        assert!(40 > m.faf - m.startup, "Kazuya agit avant qu'il puisse airdodge");
    }
    #[test]
    fn strong_hits_keep_their_hitstun_longer() {

        let l = Launch { kb: 200.0, angle_deg: 45.0, hitstun: 80, vx: 4.0, vy: 4.0, fall_cap: 1.5 };
        let a = actionable_after(&l);
        assert!((40..=50).contains(&a), "{a}");

        let s = Launch { kb: 60.0, angle_deg: 45.0, hitstun: 24, vx: 1.2, vy: 1.2, fall_cap: 1.5 };
        assert_eq!(actionable_after(&s), 23);
    }
    #[test]
    fn dftilt_sets_fixed_knockback() {
        let m = data::get(K::DFtilt1);
        let a = launch(&m.hit_g, 0.0, &mario(), 1.0, true, 0.0, 1.0, false);
        let b = launch(&m.hit_g, 150.0, &mario(), 1.0, true, 0.0, 1.0, false);
        assert!((a.kb - b.kb).abs() < 0.01 && a.vy > 0.5);
    }
    #[test]
    fn punishes_with_a_real_hit_and_never_in_the_void() {
        let k = know();
        let w = world();

        let c = best(&kaz(0.0), &opp(12.0, 0.0, 40.0, 30), &w, &k, 2).expect("punition");
        assert!(c.hit_frame < 30 && c.value > 5.0, "{c:?}");

        assert!(best(&kaz(0.0), &opp(80.0, 0.0, 40.0, 10), &w, &k, 2).map_or(true, |c| c.value <= 0.0));
    }

    #[test]
    fn the_turn_before_a_bair_goes_through_a_dash() {
        let c = KCand { ap: Ap::TurnJump(0), dir: 1.0, mv: K::Bair, facing: -1.0, wait: 12, press: 12, hit_frame: 20, value: 1.0, kills: false,
                        ctx: Ctx::Stand, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
        let seq = flat(&to_steps(&c, &kaz(0.0), &|_, _| 0, &|_| 0, &Halt::default()).0);
        println!("demi-tour puis saut : {:?}", seq.iter().take(5).map(|i| (i.stick_x, i.jump)).collect::<Vec<_>>());
        assert!(seq[0].stick_x > 100 && !seq[0].jump, "frame 1 : dash VERS lui (stick à fond), sans saut");
        assert!(seq[1].stick_x < -100 && seq[1].jump, "frame 2 : arrière à fond + saut (le saut part du dash retourné, dos à lui)");
        assert!(seq[1..1 + FULL_HOLD as usize].iter().all(|i| i.jump), "saut tenu (saut complet)");
        assert!(!seq.iter().take(2).any(|i| i.stick_x.unsigned_abs() > 20 && i.stick_x.unsigned_abs() < 100), "plus de stick à mi-course (marche arrière)");
    }
    #[test]
    fn kill_confirm_at_high_percent() {
        let k = know();
        let w = world();

        let c = best(&kaz(50.0), &opp(60.0, 0.0, 140.0, 40), &w, &k, 2).expect("kill");
        assert!(c.kills, "{c:?}");
    }
    #[test]
    fn crouch_jab_needs_crouch_frames() {
        let m = data::get(K::CrouchJab);
        assert_eq!(m.lead, 7);
        let (steps, _) = cmd::steps_for(K::CrouchJab, 0, Ctx::Stand, 0, 0);
        let n: u32 = steps.iter().map(|s| match s { Step::Hold(n, _) | Step::Track(n, _) | Step::Aim(n, _, _) | Step::Chase(n, _, _, _) | Step::Under(n, _, _, _, _) | Step::NairWhen(n, _, _, _) => *n }).sum();
        assert!(n >= 8);
    }
    #[test]
    fn nothing_precise_out_of_a_dash() {
        let k = know();
        let w = world();
        let mut b = kaz(0.0);
        b.ctx = None;
        b.dashing = true;
        if let Some(c) = best(&b, &opp(14.0, 0.0, 30.0, 30), &w, &k, 1) {
            assert!(matches!(c.mv, K::DashAttack | K::Grab | K::Blaster | K::DevilFist | K::Wings | K::HeavensDoor | K::Nair | K::Fair | K::Bair | K::Uair | K::Dair),
                    "depuis un dash : {:?}", c.mv);
            assert!(!matches!(c.ap, Ap::Cd | Ap::Walk));
        }
    }
    #[test]
    fn crouch_dash_reaches_further() {

        let k = know();
        let w = world();
        let c = best(&kaz(0.0), &opp(30.0, 0.0, 30.0, 26), &w, &k, 1).expect("punition de loin");
        assert!(c.value > 5.0, "{c:?}");
    }
    pub fn flat(steps: &[Step]) -> Vec<BotInput> { steps.iter().flat_map(|s| match s { Step::Hold(n, i) | Step::Track(n, i) | Step::Aim(n, i, _) | Step::Chase(n, i, _, _) | Step::Under(n, i, _, _, _) => vec![*i; *n as usize], Step::NairWhen(n, _, _, _) => vec![BotInput { attack: true, ..BotInput::NEUTRAL }; *n as usize] }).collect() }
    #[test]
    fn buttons_are_buffered_one_frame_before_the_end_of_lag() {

        let mut b = kaz(0.0);
        b.busy = 5;
        let c = KCand { ap: Ap::Wait, dir: 1.0, mv: K::Utilt1, facing: 1.0, wait: 5, press: 5, hit_frame: 12, value: 10.0, kills: false,
                        ctx: Ctx::Stand, aux: 0, land: 0, ff: 0, end: 40, gap: 0.0, pred: None };
        assert!(early_press(&c, &b));
        let (steps, press) = to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default());
        let seq = flat(&steps);
        assert_eq!(press, 5, "le coup sort toujours au slot 5");
        let pressed: Vec<usize> = seq.iter().enumerate().filter(|(_, i)| i.attack).map(|(k, _)| k).collect();
        assert_eq!(pressed, vec![4, 5], "A aux slots 4 et 5");
        assert_eq!(seq[4], seq[5]);

        b.early_ok = false;
        let seq = flat(&to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default()).0);
        let pressed: Vec<usize> = seq.iter().enumerate().filter(|(_, i)| i.attack).map(|(k, _)| k).collect();
        assert_eq!(pressed, vec![5, 6]);

        b.early_ok = true; b.busy = 0;
        let c0 = KCand { wait: 0, press: 0, ..c };
        assert!(!early_press(&c0, &b));

        b.busy = 5;
        let ce = KCand { mv: K::Ewgf, ..c };
        assert!(!early_press(&ce, &b));

        let cj = KCand { mv: K::Jab12, ..c };
        assert!(!early_press(&cj, &b));
        assert!(has_followup(K::Jab1) && has_followup(K::FlashPunch) && has_followup(K::CrouchJab) && !has_followup(K::Ftilt));
    }
    #[test]
    fn full_hop_jump_is_buffered_and_held_through_jumpsquat() {

        let mut b = kaz(0.0);
        b.busy = 4;

        let c = KCand { ap: Ap::FullHop, dir: 1.0, mv: K::Fair, facing: 1.0, wait: 4 + FULL_HOLD, press: 4 + FULL_HOLD, hit_frame: 25,
                        value: 10.0, kills: false, ctx: Ctx::Stand, aux: 0, land: 0, ff: 0, end: 60, gap: 0.0, pred: None };
        let seq = flat(&to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default()).0);
        let jumps: Vec<usize> = seq.iter().enumerate().filter(|(_, i)| i.jump).map(|(k, _)| k).collect();
        assert_eq!(jumps.first(), Some(&3));
        assert!(jumps.contains(&(4 + ks::JUMP_SQUAT as usize - 1 + 1)), "tenu à la frame du décollage : {:?}", jumps);
        assert_eq!(jumps.len() as u32, FULL_HOLD + 1, "jumpsquat + décollage (+ la frame bufferisée)");
        let aerial = seq.iter().position(|i| i.cstick_x != 0 || i.attack).unwrap();
        assert_eq!(aerial, 4 + FULL_HOLD as usize, "aerial à la 1re frame en l'air après le décollage");
    }
    #[test]
    fn ewgf_steps_press_a_on_down_forward() {

        let b = kaz(0.0);
        let c = KCand { ap: Ap::Wait, dir: 1.0, mv: K::Ewgf, facing: -1.0, wait: 0, press: 2, hit_frame: 10, value: 10.0, kills: false,
                        ctx: Ctx::Stand, aux: 0, land: 0, ff: 0, end: 37, gap: 0.0, pred: None };
        let (steps, press) = to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default());
        let seq = flat(&steps);
        assert_eq!(press, 2);
        let a = seq.iter().position(|i| i.attack).unwrap();
        assert_eq!(a, 2, "A sur la 3e frame");

        assert!(seq[0].stick_x < 0 && seq[0].stick_y < 0 && seq[1].stick_y < -100 && seq[1].stick_x == 0 && seq[2].stick_x < 0 && seq[2].stick_y < 0);
        assert!(seq[3].attack && !seq[4].attack && seq[4].stick_y < 0, "A tenu 2 frames, puis relâché sur le bas-avant");
    }
    #[test]
    fn crouch_dash_then_wgf_steps() {

        let b = kaz(0.0);
        let c = KCand { ap: Ap::Cd, dir: 1.0, mv: K::Wgf, facing: 1.0, wait: 6, press: 6, hit_frame: 14, value: 10.0, kills: false,
                        ctx: Ctx::Step, aux: 0, land: 0, ff: 0, end: 41, gap: 0.0, pred: None };
        let (steps, _) = to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default());
        let seq = flat(&steps);
        let a = seq.iter().position(|i| i.attack).unwrap();
        assert_eq!(a, 6, "A à la frame prévue");
        assert!(seq[2].stick_x > 0 && seq[2].stick_y < 0, "le crouch dash part sur le bas-avant");
        assert!(seq[3..a].iter().all(|i| i.stick_x > 0 && i.stick_y < 0 && !i.attack), "bas-avant tenu pendant la glissade (jamais relâché à la frame 2)");

        assert_eq!(cmd::Cmd::Ewgf.n_variants(Ctx::Step), 0);
    }
    #[test]
    fn crouch_dash_is_cancelled_at_once_or_ridden_out() {
        let k = know();
        let w = world();

        let mut b = kaz(0.0);
        b.ctx = Some(Ctx::Step); b.step_frame = 1;
        let h = Halt::default();
        let free0 = step_free_in(1, &h, false);
        assert_eq!(free0, h.stand_at - 1);
        let c = KCand { ap: Ap::Wait, dir: 1.0, mv: K::Utilt1, facing: 1.0, wait: free0 + 1, press: free0 + 1, hit_frame: 10, value: 10.0, kills: false,
                        ctx: Ctx::Stand, aux: 0, land: 0, ff: 0, end: 31, gap: 0.0, pred: None };
        let seq = flat(&to_steps(&c, &b, &|_, _| 0, &|_| 0, &h).0);
        assert!(seq[0].stick_y < -60 && seq[0].stick_x > 60, "bas-avant à la frame 2 : {:?}", &seq[..4]);
        assert!(seq[1] == BotInput::neutral(), "neutre à la frame 3 (début de l'annulation) : {:?}", &seq[..4]);
        assert!(seq[2].stick_y > 100 && !seq[2].attack, "haut à la frame 4 : arrêt net : {:?}", &seq[..4]);
        let a0 = seq.iter().position(|i| i.attack).unwrap();
        assert!(a0 as u32 >= free0, "l'utilt après l'arrêt : {:?}", &seq[..a0 + 1]);

        b.step_frame = 6;
        let o = OppState { x: 30.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: 30.0, actionable_in: 40, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let only = |id: K, x: Ctx| if id == K::Utilt1 || id == K::Ftilt { reliab(id, x) } else { 0.0 };
        let kc = Know { reliab: &only, ..know() };
        let free = step_free_in(6, &kc.halt, false);
        assert_eq!(free, data::cd::END - 1 - 6);
        if let Some(cand) = best(&b, &o, &w, &kc, 1) {
            assert!(cand.press >= free, "pas de coup normal avant la fin du crouch dash : {cand:?}");
            let seq = flat(&to_steps(&cand, &b, &|_, _| 0, &|_| 0, &kc.halt).0);
            let a = seq.iter().position(|i| i.attack).unwrap();
            assert!(a as u32 >= free && seq[..a].iter().all(|i| !i.attack));
        }

        b.step_frame = 1;
        let o2 = OppState { x: 13.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: 30.0, actionable_in: 30, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let only2 = |id: K, x: Ctx| if id == K::CrouchJab { reliab(id, x) } else { 0.0 };
        let kc2 = Know { reliab: &only2, ..k };
        if let Some(cj) = best(&b, &o2, &w, &kc2, 1) {
            assert_eq!(cj.ctx, Ctx::Crouch);
            assert!(cj.press >= 7, "annulation + 6 frames accroupi : {}", cj.press);
            let seq = flat(&to_steps(&cj, &b, &|_, _| 0, &|_| 0, &kc2.halt).0);
            let a = seq.iter().position(|i| i.attack).unwrap();
            assert_eq!(a as u32, cj.press);
            let nz = seq[..a].iter().position(|i| *i == BotInput::neutral()).expect("neutre avant la direction d'annulation");
            assert!(seq[nz + 1].stick_x < -60 && seq[nz + 1].stick_y < -60, "bas-arrière après le neutre : {:?}", &seq[..a]);
            assert!(seq[a].stick_y < -100 && seq[a].stick_x.abs() < 30, "A avec le bas : {:?}", seq[a]);
        }
    }
    #[test]
    fn heavens_door_kills_late_and_grabs_in_the_air() {
        let w = world();
        let o = |pct: f32, y: f32| OppState { x: 60.0, y, vx: 0.0, vy: 0.0, grounded: y < 0.5, percent: pct, actionable_in: 30, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let (v, k) = grab_value(&o(20.0, 0.0), 60.0, 0.0, 0.0, 1.0, &w, false, K::HeavensDoor);
        assert!(!k && v > 15.0, "17 % (x1.2), pas de kill à 20 %");
        let (_, k) = grab_value(&o(170.0, 0.0), 60.0, 0.0, 0.0, 1.0, &w, false, K::HeavensDoor);
        assert!(k, "tue à haut % près du bord");

        let (v, _) = grab_value(&o(40.0, 12.0), 60.0, 12.0, 0.0, 1.0, &w, false, K::HeavensDoor);
        assert!(v > 0.0);
        let (v, _) = grab_value(&o(40.0, 12.0), 60.0, 12.0, 0.0, 1.0, &w, false, K::Grab);
        assert!(v < 0.0);
    }
    #[test]
    fn up_throw_kills_first_and_back_throw_counts() {

        let w = world();
        let kill_pct = |t: data::KThrow, x: f32, facing: f32| (0..300).find(|p| throw_kills(t, *p as f32, &mario(), x, 0.0, facing, &w, false));
        let nodi_pct = |t: data::KThrow, x: f32, facing: f32| (0..300).find(|p| throw_kills_with(t, *p as f32, &mario(), x, 0.0, facing, &w, false, true));
        for (where_, x, facing) in [("centre", 0.0, 1.0), ("rebord (devant)", 55.0, 1.0), ("rebord (dos)", 55.0, -1.0)] {
            let v: Vec<String> = data::THROWS.iter().map(|t| format!("{} {:?}/{:?}", data::throw(*t).name, kill_pct(*t, x, facing), nodi_pct(*t, x, facing))).collect();
            println!("lancers {where_} (meilleure DI / sans DI): {}", v.join(" | "));
        }

        assert!(kill_pct(data::KThrow::B, 55.0, -1.0).is_some(), "bthrow dos au rebord");

        let u = kill_pct(data::KThrow::U, 0.0, 1.0).expect("uthrow tue");
        assert!(kill_pct(data::KThrow::B, 0.0, 1.0).map_or(true, |b| u <= b));
        assert!(kill_pct(data::KThrow::F, 0.0, 1.0).map_or(true, |f| u <= f));

        assert!(throw_margin(data::KThrow::U, u as f32 + 10.0, &mario(), 0.0, 0.0, 1.0, &w, false) >= 9.0);
        assert!(throw_margin(data::KThrow::U, u as f32 - 10.0, &mario(), 0.0, 0.0, 1.0, &w, false) < 0.0);
    }
    #[test]
    fn rage_drive_is_the_rage_kill_but_not_always() {

        let w = world();
        let rd = |x: f32, f: f32| (0..300).find(|p| rage_drive_margin_with(*p as f32, &mario(), x, 0.0, f, &w, false) >= 0.0);
        let th = |t: data::KThrow, x: f32, f: f32| (0..300).find(|p| throw_kills(t, *p as f32, &mario(), x, 0.0, f, &w, true));
        let (rc, uc) = (rd(0.0, 1.0).expect("rage drive tue"), th(data::KThrow::U, 0.0, 1.0).expect("uthrow tue"));
        println!("Rage : rage drive centre {rc} %, uthrow centre {uc} % | dos au rebord : rage drive {:?}, bthrow {:?}",
                 rd(60.0, -1.0), th(data::KThrow::B, 60.0, -1.0));
        assert!(rc < uc, "la Rage Drive tue plus tôt que l'uthrow");

        let o = |p: f32| OppState { x: 10.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: p, actionable_in: 0, body: mario(),
                                    lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let hd_kill = |rage: bool| (0..300).find(|p| grab_value(&o(*p as f32), 10.0, 0.0, 0.0, 1.0, &w, rage, K::HeavensDoor).1);
        assert!(hd_kill(true).unwrap() < hd_kill(false).unwrap());
    }
    fn cj_state(pct: f32) -> OppState {

        let m = data::get(K::CrouchJab);
        let l = launch(&m.hit_g, pct, &mario(), 1.0, true, 0.0, 1.0, false);
        OppState { x: 11.0, y: 0.0, vx: l.vx, vy: l.vy, grounded: false, percent: pct + 6.0, actionable_in: actionable_after(&l),
                   body: mario(), lands_untechable: true, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 }
    }
    #[test]
    fn crouch_jab_knockback_barely_grows() {

        let m = data::get(K::CrouchJab);
        let a = launch(&m.hit_g, 10.0, &mario(), 1.0, true, 0.0, 1.0, false);
        let b = launch(&m.hit_g, 180.0, &mario(), 1.0, true, 0.0, 1.0, false);
        assert!(a.kb < 80.0 && b.kb < 80.0, "jamais de tumble : {} / {}", a.kb, b.kb);
        assert!(a.hitstun >= 30 && b.hitstun >= 30, "{} / {}", a.hitstun, b.hitstun);
    }
    #[test]
    fn crouch_jab_repeats_then_crouch_dash_cancels() {
        let w = world();
        let only = |id: K, x: Ctx| if id == K::CrouchJab { reliab(id, x) } else { 0.0 };
        let k = Know { root_max_wait: u32::MAX, reliab: &only, links: &|_, _| 1.0, reach_fix: &|_| 0.0, stale: &stale, dx: &dx, lead: &lead, cd: &cdd, size: (9.0, 15.0), cdc_wait: 1, cdc_from: 0, cdc_rel: 0.6, landing_keeps: true, halt: Halt::default(), cj_link: 0.8, para: None, buffer_rel: 0.9, dj: DjModel::default(), facts: crate::brain::matchup::ComboFacts::UNKNOWN, calib: &|_, _| 1.0, fh_scale: 1.0, low_h: f32::MAX, lift: ks::AERIAL_LIFT, cj_pairs: false, inf_min: f32::MAX, pct_links: &|_, _, _| 1.0, sweet_margin: SWEET_MARGIN, dash_nair: false, demo: None, demo_ff: -1, ferps_ok: true };
        for pct in [20.0, 90.0, 160.0] {
            let mut b = kaz(0.0);
            b.ctx = Some(Ctx::Crouch); b.crouch_frames = 6; b.busy = 19; b.cj_reps = 1; b.repeat_in = 9;
            let c = best_from(&b, &cj_state(pct), &w, &k, 1, &[K::CrouchJab]).expect("crouch jab suivant");
            assert_eq!((c.mv, c.ap), (K::CrouchJab, Ap::Rep), "répétition à {pct} %");
            assert!(c.press >= 9 && c.press <= 19);
        }

        let mut b = kaz(0.0);
        b.ctx = Some(Ctx::Crouch); b.crouch_frames = 6; b.busy = 19; b.cj_reps = 2; b.repeat_in = 9;
        if let Some(c) = best_from(&b, &cj_state(60.0), &w, &k, 1, &[K::CrouchJab; 4]) { assert_ne!(c.ap, Ap::Rep, "plus de répétition après 4 coups"); }
    }
    #[test]
    fn crouch_jab_loop_until_kill() {

        let w = world();
        let only = |id: K, x: Ctx| if id == K::CrouchJab { reliab(id, x) } else { 0.0 };
        let kc = Know { root_max_wait: u32::MAX, reliab: &only, links: &|_, _| 1.0, reach_fix: &|_| 0.0, stale: &stale, dx: &dx, lead: &lead, cd: &cdd, size: (9.0, 15.0), cdc_wait: 1, cdc_from: 0, cdc_rel: 0.6, landing_keeps: true, halt: Halt::default(), cj_link: 0.8, para: None, buffer_rel: 0.9, dj: DjModel::default(), facts: crate::brain::matchup::ComboFacts::UNKNOWN, calib: &|_, _| 1.0, fh_scale: 1.0, low_h: f32::MAX, lift: ks::AERIAL_LIFT, cj_pairs: false, inf_min: f32::MAX, pct_links: &|_, _, _| 1.0, sweet_margin: SWEET_MARGIN, dash_nair: false, demo: None, demo_ff: -1, ferps_ok: true };
        for pct in (0..=200).step_by(20) {
            for reps in [1u32, 2, 3, 4] {
                let mut b = kaz(0.0);
                b.ctx = Some(Ctx::Crouch); b.crouch_frames = 6; b.busy = 19; b.cj_reps = reps; b.repeat_in = 9;
                let c = best_from(&b, &cj_state(pct as f32), &w, &kc, 1, &[K::CrouchJab]);
                assert!(c.map_or(false, |c| c.mv == K::CrouchJab), "crouch jab suivant à {pct} % après {reps} coups");
            }
        }
        let k = know();
        let mut b = kaz(30.0);
        b.ctx = Some(Ctx::Crouch); b.crouch_frames = 6; b.busy = 19; b.cj_reps = 2; b.repeat_in = 9;
        let mut o = cj_state(170.0);
        o.x = 41.0;
        let c = best_from(&b, &o, &w, &k, 2, &[K::CrouchJab, K::CrouchJab]).expect("suite");
        assert!(c.kills || c.value >= 500.0, "kill confirm depuis l'infini à 170 % : {c:?}");
    }
    #[test]
    fn ewgf_leads_into_real_combos() {

        let k = know();
        let w = world();
        let m = data::get(K::Ewgf);
        for pct in [10.0f32, 60.0, 110.0] {
            let l = launch(&m.hit_g, pct, &mario(), 1.0, true, -1.0, 1.0, false);
            let o = OppState { x: 10.0, y: 0.0, vx: l.vx, vy: l.vy, grounded: false, percent: pct + 17.4, actionable_in: actionable_after(&l),
                               body: mario(), lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };

            let mut b = kaz(0.0);
            let freeze = (l.kb * 0.3 + 1.0) as u32;
            b.busy = (m.faf - m.startup + 5).saturating_sub(freeze);

            let Some(c) = best_from(&b, &o, &w, &k, 2, &[K::Ewgf]).filter(|c| c.value > 0.0) else {
                println!("après EWGF à {pct} % : pas de suite des routes ici");
                continue;
            };
            println!("après EWGF à {pct} % : {} ({}), valeur {:.0}{}", data::get(c.mv).name, c.ap.name(), c.value, if c.kills { " KILL" } else { "" });
            let spot = routes::Spot { pct: o.percent, grounded: false, near_ledge: false, rage: false, low: false, off: false };
            assert!(c.kills || c.value >= LIKELY_KILL_VALUE - 60.0 || routes::allowed(K::Ewgf, c.mv, spot), "suite hors des routes : {c:?}");
            if pct >= 100.0 { assert!(c.value > 10.0, "à haut %, un ender qui tue : {c:?}"); }
        }
    }
    #[test]
    fn ewgf_paralysis_follow_ups() {

        let w = world();
        let m = data::get(K::Ewgf);
        for (para, label) in [(None, "formule"), (Some((23u32, 26u32)), "mesuré v33 (23 / 26)"), (Some((32, 27)), "Kazuya 5 f avant")] {
            let k = Know { para, ..know() };
            for pct in [0.0f32, 40.0, 80.0, 110.0, 140.0] {
                let l = launch(&m.hit_g, pct, &mario(), 1.0, true, 0.0, 1.0, false);
                let (rel, act) = para.unwrap_or(((l.kb * 0.22 + 1.0) as u32, m.faf - m.startup + 5));
                let o = OppState { x: 10.0, y: 0.0, vx: l.vx, vy: l.vy, grounded: false, percent: pct + 17.4, actionable_in: rel + actionable_after(&l),
                                   body: mario(), lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: rel, no_para: 0, grav: 0.0, cap: 0.0 };
                let mut b = kaz(0.0);
                b.busy = act;
                b.smash_ok = true;
                let c = best_from(&b, &o, &w, &k, 2, &[K::Ewgf]);
                match c {
                    Some(c) => println!("[{label}] après EWGF à {pct} % : {} ({}), contact {} , valeur {:.0}{}", data::get(c.mv).name, c.ap.name(), c.hit_frame, c.value, if c.kills { " KILL" } else { "" }),
                    None => println!("[{label}] après EWGF à {pct} % : rien"),
                }
            }
        }
    }
    #[test]
    fn idj_aerial_approach() {

        let w = world();
        let k = know();
        let b = kaz(0.0);
        let (path, fp) = bot_path(&b, Ap::Idj, 1.0, &w, &k, 0.0);
        assert_eq!(fp.nair, ks::JUMP_SQUAT + 2, "aerial juste après le double saut");
        let s: Vec<String> = path.iter().take(24).map(|q| format!("({:.0},{:.0})", q.0, q.1)).collect();
        println!("IDJ : {}", s.join(" "));

        let mut seen = 0;
        for (x, y, vy) in [(16.0f32, 14.0f32, 1.0f32), (20.0, 18.0, 0.5), (14.0, 20.0, 0.0)] {
            let o = OppState { x, y, vx: 0.0, vy, grounded: false, percent: 40.0, actionable_in: 30, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
            let (opath, _) = planner::opp_path(&o, &w);
            let mut br = Vec::new();
            for id in [K::Uair, K::Nair, K::Fair] {
                let m = data::get(id);
                if let Some(c) = try_move(&b, &o, &w, &k, m, Ap::Idj, 1.0, 1.0, Ctx::Stand, fp, &path, &opath, 40, landing_in(&b, &path), &[], &mut br) {
                    seen += 1;
                    println!("IDJ {} contre x {} y {} : contact {}, aerial à {}", m.name, x, y, c.hit_frame, c.press);
                    let seq = flat(&to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default()).0);
                    let js = ks::JUMP_SQUAT as usize;
                    assert!(seq[..js].iter().all(|i| i.jump), "saut tenu");
                    assert!(!seq[js].jump && seq[js + 1].jump, "relâché puis double saut");
                    let a = c.press as usize;
                    assert!(seq[a].attack || seq[a].cstick_x != 0 || seq[a].cstick_y != 0, "aerial à la frame qui coupe le double saut : {:?}", seq[a]);
                    assert!(!seq[a].jump);
                }
            }
        }
        assert!(seen > 0, "au moins un coup IDJ touche un adversaire qui saute");
    }
    #[test]
    fn utilt_follow_ups() {

        let w = world();
        let k = Know { buffer_rel: 0.9, ..know() };
        let m = data::get(K::Utilt1);
        let mut found_ewgf = 0;
        for pct in [10.0f32, 40.0, 70.0, 100.0] {
            let l = launch(&m.hit_g, pct, &mario(), 1.0, true, 0.0, 1.0, false);
            let o = OppState { x: 9.0, y: 0.0, vx: l.vx, vy: l.vy, grounded: false, percent: pct + 7.2, actionable_in: actionable_after(&l),
                               body: mario(), lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
            let mut b = kaz(0.0);
            b.busy = m.faf - m.startup;
            b.smash_ok = true;
            b.buffer_ok = true;
            let c = best_from(&b, &o, &w, &k, 2, &[K::Utilt1]);
            match c {
                Some(c) => {
                    if c.mv == K::Ewgf { found_ewgf += 1; }
                    println!("après utilt à {pct} % (hitstun {}) : {} ({}), contact {}, valeur {:.0}{}", l.hitstun, data::get(c.mv).name, c.ap.name(), c.hit_frame, c.value, if c.kills { " KILL" } else { "" })
                }
                None => println!("après utilt à {pct} % : rien"),
            }
        }
        assert!(found_ewgf >= 1, "utilt > EWGF trouvé au moins à un %");
    }
    #[test]
    fn smashes_only_in_combos_or_on_shield_break() {

        let w = world();
        let k = know();
        let o = OppState { x: 10.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: 160.0, actionable_in: 60, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let only = |id: K, x: Ctx| if matches!(id, K::Usmash | K::Fsmash | K::Dsmash) { reliab(id, x) } else { 0.0 };
        let kc = Know { reliab: &only, ..know() };
        assert!(best(&kaz(0.0), &o, &w, &kc, 1).is_none(), "pas de smash hors combo");
        let mut b = kaz(0.0);
        b.smash_ok = true;
        let c = best(&b, &o, &w, &kc, 1).expect("smash permis (bouclier cassé / combo)");
        assert!(matches!(c.mv, K::Usmash | K::Fsmash | K::Dsmash));
        let _ = k;
    }
    #[test]
    fn buffers_the_ewgf_during_landing_lag() {

        let w = world();
        let only = |id: K, x: Ctx| if id == K::Ewgf { reliab(id, x) } else { 0.0 };
        let k = Know { reliab: &only, ..know() };
        let o = OppState { x: 11.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: 30.0, actionable_in: 16, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let mut b = kaz(0.0);
        b.busy = 4;
        b.buffer_ok = true;
        let o13 = OppState { actionable_in: 13, ..o };
        println!("buffer : avec 13 f de lag -> {:?}", best(&b, &o13, &w, &k, 1));
        let c = best(&b, &o, &w, &k, 1).expect("EWGF bufferisé");
        assert_eq!(c.mv, K::Ewgf);
        assert!(c.wait < b.busy && c.press == b.busy, "stick pendant le lag, A à la première frame libre : {c:?}");
        assert!(is_buffered(&c, &b));

        b.buffer_ok = false;
        let c2 = best(&b, &o, &w, &k, 1).expect("EWGF après le lag");
        assert!(c2.wait >= b.busy && c2.press > c.press);
    }
    #[test]
    fn uair_under_a_platform() {

        let mut w = world();
        w.plats[0] = (25.0, -10.0, 30.0);
        w.n_plats = 1;
        let o = OppState { x: 4.0, y: 25.0, vx: 0.0, vy: 0.0, grounded: true, percent: 40.0, actionable_in: 16, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let only = |id: K, x: Ctx| if id == K::Uair { reliab(id, x) } else { 0.0 };
        let k = Know { reliab: &only, ..know() };
        let c = best(&kaz(0.0), &o, &w, &k, 1).expect("uair sous la plateforme");
        println!("plateforme : {} ({}), contact {}", data::get(c.mv).name, c.ap.name(), c.hit_frame);
        assert_eq!(c.mv, K::Uair);
        assert!(matches!(c.ap, Ap::ShortHop | Ap::FullHop | Ap::DashJump(_) | Ap::DashFull(_)));
    }
    #[test]
    fn ewgf_into_usmash_when_kazuya_recovers_first() {

        let w = world();
        let m = data::get(K::Ewgf);
        let k = Know { para: Some((33, 26)), ..know() };
        let l = launch(&m.hit_g, 118.0, &mario(), 1.0, true, 0.0, 1.0, false);
        let o = OppState { x: 10.0, y: 0.0, vx: l.vx, vy: l.vy, grounded: false, percent: 135.4, actionable_in: 33 + actionable_after(&l),
                           body: mario(), lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 33, no_para: 0, grav: 0.0, cap: 0.0 };
        let mut b = kaz(0.0);
        b.busy = 26;
        b.smash_ok = true;
        let only = |id: K, x: Ctx| if id == K::Usmash { reliab(id, x) } else { 0.0 };
        let ku = Know { reliab: &only, ..k };
        let c = best(&b, &o, &w, &ku, 1).expect("usmash après l'EWGF");
        assert!(c.value > 100.0, "{c:?}");
    }
    #[test]
    fn chain_moves_kill_at_the_ledge() {

        let w = world();
        let check = |id: K, pct: f32| -> Option<KCand> {
            let only = move |m: K, x: Ctx| if m == id { reliab(m, x) } else { 0.0 };
            let k = Know { reliab: &only, ..know() };
            let o = OppState { x: 60.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: pct, actionable_in: 30, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
            best(&kaz(50.0), &o, &w, &k, 1)
        };
        for id in [K::FlashPunch, K::UFtiltFull] {
            let first = (60..260).step_by(5).find(|p| check(id, *p as f32).map_or(false, |c| c.kills));
            println!("{} : vrai kill (toute DI) au rebord dès {:?} %", data::get(id).name, first);
        }

        for (id, low, high) in [(K::FlashPunch, 60.0f32, 210.0f32), (K::UFtiltFull, 60.0, 160.0)] {
            let lo = check(id, low).expect("touche");
            let hi = check(id, high).expect("touche");
            println!("{} au rebord : {} % -> {:.0}{} ; {} % -> {:.0}{}", data::get(id).name, low, lo.value, if lo.kills { " KILL" } else { "" }, high, hi.value, if hi.kills { " KILL" } else { "" });
            assert!(!lo.kills, "{} ne tue pas à {} %", data::get(id).name, low);
            assert!(hi.kills, "{} tue au rebord à {} %", data::get(id).name, high);
        }
    }
    #[test]
    fn chain_inputs_press_a_again() {

        for (id, n) in [(K::Jab12, 2usize), (K::FlashPunch, 3), (K::UFtiltFull, 4), (K::Utilt12, 2), (K::DFtilt12, 2)] {
            let (steps, _) = cmd::steps_for(id, 0, Ctx::Stand, 0, 0);
            let seq = flat(&steps);
            let presses = seq.windows(2).filter(|w| w[1].attack && !w[0].attack).count() + if seq[0].attack { 1 } else { 0 };
            assert_eq!(presses, n, "{} : {} pressions de A", data::get(id).name, n);
        }
    }
    #[test]
    fn gates_of_hell_kills_with_the_ledge_behind() {

        let w = world();
        let only = |m: K, x: Ctx| if m == K::Gates { reliab(m, x) } else { 0.0 };
        let k = Know { reliab: &only, ..know() };
        let o = |x: f32, pct: f32| OppState { x, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: pct, actionable_in: 30, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let first = (100..300).step_by(5).find(|p| best(&kaz(-58.0), &o(-48.0, *p as f32), &w, &k, 1).map_or(false, |c| c.kills));
        println!("gates of hell, rebord derrière : vrai kill dès {:?} %", first);
        let back = best(&kaz(-58.0), &o(-48.0, 230.0), &w, &k, 1).expect("gates");
        let front = best(&kaz(48.0), &o(58.0, 230.0), &w, &k, 1).expect("gates");
        println!("gates of hell à 230 % : rebord derrière -> {:.0}{} | rebord devant -> {:.0}{}", back.value, if back.kills { " KILL" } else { "" }, front.value, if front.kills { " KILL" } else { "" });
        assert!(back.value > front.value, "rebord dans le dos : plus de valeur");
    }
    #[test]
    fn double_jump_hovers_then_rises() {

        let w = world();
        let k = know();
        let mut b = kaz(0.0);
        b.grounded = false; b.y = 40.0; b.vy = -1.5; b.has_dj = true; b.ctx = None;
        let (p, _) = bot_path(&b, Ap::DoubleJump, 1.0, &w, &k, 0.0);
        let d = k.dj.delay as usize;
        assert!((p[d - 2].1 - p[0].1).abs() < 0.5, "vol plané : {:?}", &p[..d]);
        assert!(p[d + 8].1 > p[d - 1].1 + 10.0, "puis il monte");

        let mut g = kaz(0.0);
        g.ctx = Some(Ctx::Stand);
        let mut w2 = world();
        w2.plats[0] = (24.1, -20.0, 20.0); w2.n_plats = 1;
        let (f, fp) = bot_path(&g, Ap::Ferps, 0.0, &w2, &k, 24.1);
        let top = f.iter().map(|q| q.1).fold(f32::MIN, f32::max);
        let land = f.iter().position(|q| !q.2 && q.1 > 23.0);
        println!("ferps : nair à {}, sommet {:.0}, fastfall à {}, posé sur la plateforme à {:?}", fp.nair, top, fp.ff, land);
        assert!(top > 24.1 && top < 49.0, "monte au-dessus de la plateforme, moins haut qu'un double saut");
        assert!(land.is_some(), "il se pose sur la plateforme");
    }
    #[test]
    fn ferps_tech_chase_on_a_platform() {

        for py in [24.1f32, 25.5] {
            let mut w = world();
            w.plats[0] = (py, -20.0, 20.0); w.n_plats = 1;
            let o = OppState { x: 8.0, y: py, vx: 0.0, vy: 0.0, grounded: true, percent: 50.0, actionable_in: 62, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
            let only = |m: K, x: Ctx| if matches!(m, K::Grab | K::Jab1 | K::Ewgf | K::DFtilt1 | K::Ftilt) { reliab(m, x) } else { 0.0 };
            let k = Know { reliab: &only, ..know() };
            let b = kaz(0.0);
            let c = best(&b, &o, &w, &k, 1).expect("tech chase sur la plateforme");
            println!("plateforme à {} : {} ({}), contact {}, nair {}, fastfall {}, posé à {}", py, data::get(c.mv).name, c.ap.name(), c.hit_frame, c.aux, c.ff, c.land);
            assert_eq!(c.ap, Ap::Ferps);

            let seq = flat(&to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default()).0);
            let a = seq.iter().position(|i| i.attack).unwrap();
            assert_eq!(a as u32, c.aux, "nair à la frame qui coupe le double saut");
            assert!(seq[a].stick_x == 0 && seq[a].stick_y == 0, "nair : stick neutre {:?}", seq[a]);
            let downs: Vec<usize> = (0..c.wait as usize).filter(|&f| seq[f].stick_y < -60).collect();
            println!("  coups de bas (fastfall) : {:?}", downs);
            if c.ff > 0 { assert!(downs.contains(&(c.ff as usize)), "bas tapé au sommet"); } else { assert!(downs.is_empty(), "chute normale"); }
            assert!(downs.windows(2).all(|d| d[1] > d[0] + 1), "bas tapé, pas tenu : {:?}", downs);
            assert!(downs.iter().all(|&f| f as u32 + 2 <= c.land), "rien en bas en arrivant sur la plateforme");
            assert!((c.land as usize..c.wait as usize).all(|f| seq[f] == BotInput::neutral()), "neutre une fois posé");

            assert!(c.land > 0 && c.land < c.hit_frame, "posé sur la plateforme avant le coup");
        }
    }
    #[test]
    fn search_cost_bench() {

        let w = world();
        let k = know();
        let m = data::get(K::Ewgf);
        let l = launch(&m.hit_g, 40.0, &mario(), 1.0, true, 0.0, 1.0, false);
        let o = OppState { x: 10.0, y: 0.0, vx: l.vx, vy: l.vy, grounded: false, percent: 57.4, actionable_in: 32 + actionable_after(&l),
                           body: mario(), lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 32, no_para: 0, grav: 0.0, cap: 0.0 };
        let mut b = kaz(0.0);
        b.busy = 32;
        b.smash_ok = true;
        let t0 = std::time::Instant::now();
        let _ = best_from(&b, &o, &w, &k, 3, &[K::Ewgf]);
        let t1 = t0.elapsed();
        let o2 = OppState { x: 14.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: 40.0, actionable_in: 30, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let t0 = std::time::Instant::now();
        let _ = best_from(&kaz(0.0), &o2, &w, &k, 3, &[]);
        let t2 = t0.elapsed();
        println!("recherche : combo EWGF {:?}, punition {:?}", t1, t2);
    }
    #[test]
    fn rage_drive_by_command_input_in_rage() {

        let k = know();
        let w = world();
        let mut b = kaz(0.0);
        b.rage = true;
        let o = OppState { x: 12.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: 110.0, actionable_in: 30, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let only = |id: K, x: Ctx| if matches!(id, K::RageDrive | K::HeavensDoor | K::Du) { reliab(id, x) } else { 0.0 };
        let kc = Know { reliab: &only, ..know() };
        let c = best(&b, &o, &w, &kc, 1).expect("rage drive");
        assert_eq!(c.mv, K::RageDrive);
        assert!(c.kills, "elle tue à 110 % : {c:?}");
        let (steps, _) = to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default());
        let seq = flat(&steps);
        let first_a = seq.iter().position(|i| i.attack).unwrap();
        assert!(seq[first_a..].iter().take(10).all(|i| i.attack), "A tenu");

        let b2 = kaz(0.0);
        assert!(best(&b2, &o, &w, &kc, 1).map_or(true, |c| c.mv != K::RageDrive));
        let _ = k;
    }
    #[test]
    fn hurtbox_size_matters() {

        let m = data::get(K::Utilt1);
        let big = depth(&m.reach, 1.0, 0.0, 0.0, 8.0, 0.0, 16.0, 22.0);
        let small = depth(&m.reach, 1.0, 0.0, 0.0, 8.0, 0.0, 8.0, 10.0);
        assert!(big > small);
    }
    #[test]
    fn punishes_out_of_shield_without_dropping_it() {

        let k = know();
        let w = world();
        let mut b = kaz(0.0);
        b.in_shield = true;
        b.smash_ok = true;
        let o = OppState { x: 7.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: 60.0, actionable_in: 18, body: mario(), lands_untechable: false, in_move: true, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let c = best(&b, &o, &w, &k, 1).expect("une punition hors bouclier");
        assert!(c.hit_frame <= 16, "rapide hors bouclier : {c:?}");
        let seq = flat(&to_steps(&c, &b, &|_, _| 0, &|_| 0, &k.halt).0);
        let act = seq.iter().position(|i| i.attack || i.special || i.grab || i.jump || i.cstick_y != 0 || i.cstick_x != 0).unwrap();
        assert!(seq[..act].iter().all(|i| i.shield), "bouclier tenu jusqu'à l'option ({}) : {:?}", data::get(c.mv).name, &seq[..act + 1]);

        let only = |id: K, x: Ctx| if id == K::Wings { reliab(id, x) } else { 0.0 };
        let kw = Know { reliab: &only, ..know() };
        let o2 = OppState { x: 5.0, ..o };
        if let Some(up) = best(&b, &o2, &w, &kw, 1) {
            assert_eq!(up.mv, K::Wings);
            assert!(up.hit_frame <= 14, "up B OOS frame ~13 : {up:?}");
        }
    }
}
#[cfg(test)]
mod route_diag {
    use super::*;
    use super::tests::{kaz, know, world, flat, reliab};
    pub fn body(w: f32, g: f32, fs: f32, esc: u32) -> Body { Body { weight: w, gravity: g, fall_speed: fs, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: esc } }

    pub fn after_ewgf(body: Body, pct: f32, para: (u32, u32)) -> (KBot, OppState) { after_ewgf_di(body, pct, para, 0.0) }
    pub fn after_ewgf_di(body: Body, pct: f32, para: (u32, u32), di: f32) -> (KBot, OppState) {
        let m = data::get(K::Ewgf);
        let l = launch(&m.hit_g, pct, &body, 1.0, true, di, 1.0, false);
        let (rel, act) = para;
        let frozen = rel - 1;
        let (rate, rate_t) = physics::speed_up(l.hitstun);
        let o = OppState { x: 10.0, y: 0.0, vx: l.vx, vy: l.vy, grounded: false, percent: pct + 17.4, actionable_in: frozen + actionable_after(&l),
                           body, lands_untechable: false, in_move: false, lying: false, rate, rate_t, frozen, no_para: 0, grav: 0.0, cap: 0.0 };
        let mut b = kaz(0.0);
        b.busy = act - 1;
        b.smash_ok = true;
        b.buffer_ok = true;
        (b, o)
    }

    pub const TERRY_EWGF_18: [f32; 39] = [11.0, 20.0, 26.0, 30.0, 33.0, 35.0, 36.0, 36.0, 37.0, 37.0, 36.0, 36.0, 36.0, 36.0, 35.0, 35.0, 35.0, 34.0, 34.0,
        33.0, 32.0, 32.0, 31.0, 30.0, 29.0, 29.0, 28.0, 27.0, 26.0, 24.0, 23.0, 22.0, 21.0, 20.0, 18.0, 17.0, 15.0, 14.0, 12.0];

    pub fn play_line(b0: &KBot, o0: &OppState, w: &World, k: &Know, hist0: &[K], max: usize) -> (Vec<String>, bool, f32) {
        let (mut b, mut o) = (*b0, *o0);
        let mut h: Vec<K> = hist0.to_vec();
        let mut out = Vec::new();
        for _ in 0..max {

            let mut pick = None;
            if h.last() == Some(&K::CrouchJab) {
                let kill = best_root_ext(&b, &o, w, k, 2, &h, None).filter(|(c, _)| c.kills || c.value >= 500.0);
                if kill.is_none() && o.percent >= 93.0 && std::env::var("TOD_DEBUG").is_ok() {
                    let l = plan_line(&b, &o, w, k, 2, &h);
                    println!("      [{:.0} % : pas de kill en 2 coups : {} | lui x{:+.0} y{:+.0} libre à {} | Kazuya x{:+.0} libre à {} cj_reps {}]", o.percent,
                             l.iter().map(|c| format!("{} [{}] valeur {:.0}{}", data::get(c.mv).name, c.ap.name(), c.value, if c.kills { " KILL" } else { "" })).collect::<Vec<_>>().join(" > "), o.x, o.y, o.actionable_in, b.x, b.busy, b.cj_reps);
                    for only in [K::Ewgf, K::Usmash, K::Du] {
                        let r = best_root_ext(&b, &o, w, k, 2, &h, Some(&[only]));
                        println!("         {} : {}", data::get(only).name, r.map_or("aucun".into(), |(c, _)| format!("[{}] contact {} valeur {:.0}{}", c.ap.name(), c.hit_frame, c.value, if c.kills { " KILL" } else { "" })));
                    }
                }
                pick = kill.or_else(|| if room_behind(&b, &o, w) < LOOP_EXIT_ROOM {

                    best_root_ext(&b, &o, w, k, 3, &h, Some(&[K::Ewgf])).filter(|(c, _)| c.value > 0.0)
                } else { best_root_ext(&b, &o, w, k, 1, &h, Some(&[K::CrouchJab])).filter(|(c, _)| c.value > 0.0) });
            }
            let Some((c, next)) = pick.or_else(|| best_root_ext(&b, &o, w, k, 3, &h, None)) else { break };
            if c.value <= 0.0 { break; }
            let Some((nb, no)) = next else { out.push(format!("{}{}", data::get(c.mv).name, if c.kills { " KILL" } else { "" })); return (out, c.kills, o.percent); };
            out.push(format!("{} [{}] ({:.0}){}", data::get(c.mv).name, c.ap.name(), no.percent, if c.kills { " KILL" } else { "" }));
            if c.kills { return (out, true, no.percent); }
            h.push(c.mv);
            b = nb;
            o = no;
        }
        (out, false, o.percent)
    }

    #[test]
    fn v49_nair_on_its_first_active_frame_is_the_clean_hit() {

        let w = world();
        let k = Know { para: Some((32, 27)), ..know() };
        let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), 30.0, (32, 27));
        let (c, next) = best_root_ext(&b, &o, &w, &k, 1, &[K::Ewgf], Some(&[K::Nair])).expect("un nair");
        let (_, no) = next.expect("il touche");
        let ak = (c.hit_frame + 1).saturating_sub(c.press + data::get(K::Nair).startup);
        println!("nair : frame active {} : +{:.1} %", ak + 1, no.percent - o.percent);
        if ak < 2 { assert!(no.percent - o.percent >= 9.5, "coup propre ou spike à la première frame active : +{:.1} %", no.percent - o.percent); }
    }
    #[test]
    fn v49_knockback_matches_hitstun_read_in_game() {

        let pit = body(96.0, 0.081, 1.48, 3);
        for (id, after, grounded, read) in [(K::Lsk, 93.0f32, false, 60.0f32), (K::Btilt, 78.0, false, 49.0), (K::Lsk, 111.0, true, 62.0)] {
            let m = data::get(id);
            let hit = if grounded { m.hit_g } else { m.hit_a };
            let l = launch(&hit, after - hit.damage * physics::ONE_V_ONE_DAMAGE, &pit, 1.0, grounded, 0.0, 1.0, false);
            let want = physics::nominal_hitstun(read);
            println!("{} à {after} % : modèle {} f, jeu {:.1} f", m.name, l.hitstun, want);
            assert!((l.hitstun as f32 - want).abs() <= 2.5, "{} : {} contre {:.1}", m.name, l.hitstun, want);
        }

        let (sweet, mario) = (data::sweet(K::Nair).unwrap().1, body(98.0, 0.087, 1.5, 3));
        let kb = |pre_ewgf: f32| launch(&sweet, pre_ewgf + 17.4, &mario, 1.0, false, 0.0, 1.0, false).kb;
        assert!(kb(44.0) < physics::TUMBLE_KB && kb(54.0) > physics::TUMBLE_KB, "tumble entre 44 et 54 % : {:.1} / {:.1}", kb(44.0), kb(54.0));
    }
    #[test]
    fn v49_ewgf_nair_windows_match_the_site() {

        let (mut worst, mut dgf) = (0.0f32, 0);
        let names = ["mario", "donkey", "fox", "pikachu", "bowser", "purin", "pichu", "marth", "ganon", "sheik", "kirby", "cloud", "kazuya", "olimar", "incineroar"];
        for (name, wt, g, fs, esc, site) in SITE_ENDGF.iter().filter(|r| names.contains(&r.0)) {
            let bd = body(*wt, *g, *fs, *esc);
            let hi = (0..=40).rev().map(|i| i as f32 * 2.0).find(|p| model_endgf(bd, *p, (32, 27), &[K::Dgf, K::Ewgf, K::Utilt1, K::CrouchJab])).unwrap_or(-1.0);
            if (0..=40).any(|i| model_endgf(bd, i as f32 * 2.0, (32, 27), &[K::Dgf])) { dgf += 1; }
            let smax = site[2].max(site[3]);
            println!("{name:12} site jusqu'à {:.0} % | modèle jusqu'à {:.0} %", smax, hi);
            assert!(hi >= smax - 10.0 && hi <= smax + 4.0, "{name} : modèle {hi} contre {smax} sur le site");
            worst = worst.max((hi - smax).abs());
        }
        println!("écart max {:.0} %, EWGF > nair > DGF trouvé sur {} persos sur {}", worst, dgf, names.len());
        assert!(dgf >= 12, "EWGF > nair > DGF trouvé sur {dgf} persos seulement");
    }
    #[test]
    fn v49_zero_to_death_lines_in_the_simulation() {
        let w = world();
        let hc = crate::brain::kz::HitCalib::default();
        let calib = |id: K, g: bool| hc.factor(id, g);
        let facts = crate::brain::matchup::ComboFacts { dthrow_ewgf: 1, ewgf_nair_dgf: [14.0, 25.0, 48.0, 50.0], ..crate::brain::matchup::ComboFacts::UNKNOWN };
        let k = Know { para: Some((32, 27)), facts, calib: &calib, ..know() };
        let mario = body(98.0, 0.087, 1.5, 3);

        let (b, o) = after_ewgf(mario, 0.0, (32, 27));
        let (l, kill, pct) = play_line(&b, &o, &w, &k, &[K::Ewgf], 22);
        println!("avec l'infini : {} coups, {} à {:.0} %", l.len() + 1, if kill { "tué" } else { "arrêt" }, pct);

        assert!(pct >= 100.0 && pct <= 135.0, "l'infini dans la simulation : {} à {:.0} % : {}", kill, pct, l.join(" > "));
        assert!(l.iter().filter(|x| x.starts_with("crouch jab")).count() >= 6, "par l'infini au crouch jab");

        let k2 = Know { cdc_rel: 0.2, ..k };
        let (b, o) = after_ewgf(mario, 20.0, (32, 27));
        let (l2, _, pct2) = play_line(&b, &o, &w, &k2, &[K::Ewgf], 18);
        println!("sans l'infini : EWGF > {} ({:.0} %)", l2.join(" > "), pct2);
        assert!(l2[0].starts_with("nair") && l2.iter().any(|x| x.starts_with("EWGF")), "EWGF > nair > ... > EWGF : {}", l2.join(" > "));

        assert!(pct2 >= 70.0, "au moins 50 % sur une touche : {:.0}", pct2);
    }
    #[test]
    fn v49_infinite_counts_only_as_much_as_it_works_in_game() {

        let (unproven, proven, failing) = (cj_loop_bonus(0.5, 30.0), cj_loop_bonus(0.9, 30.0), cj_loop_bonus(0.2, 30.0));
        println!("bonus de l'infini à 30 % : pas prouvé {:.1}, prouvé {:.1}, raté en jeu {:.1}", unproven, proven, failing);
        assert!(unproven < 8.0 && proven > 3.0 * unproven && failing < 2.0);
        assert_eq!(cj_loop_bonus(0.9, LOOP_KILL_PCT + 1.0), 0.0);

        let (b, mut o) = after_ewgf(body(98.0, 0.087, 1.5, 3), 0.0, (32, 27));
        o.x = 66.0;
        assert!(room_behind(&b, &o, &world()) < LOOP_EXIT_ROOM);
        o.x = 20.0;
        assert!(room_behind(&b, &o, &world()) > LOOP_EXIT_ROOM);
    }
    #[test]
    fn v49_cdc_crouch_jab_softens_the_down_after_a_down_smash() {
        use smash::lib::lua_const::*;
        let mut c = crate::brain::kz::CdcLearn::default();
        assert_eq!(c.down(), -127);

        c.adapt(*FIGHTER_STATUS_KIND_ATTACK_LW4_START);
        assert!(c.soft == 1 && c.down() > -127 && c.down() <= -80, "bas plus doux, encore accroupi : {}", c.down());
        let w0 = c.wait;

        c.adapt(*FIGHTER_STATUS_KIND_ATTACK_LW3);
        assert!(c.soft == 0 && c.wait == w0 + 1);

        let halt = Halt { cdc_down: -92, ..Halt::default() };
        let cand = KCand { ap: Ap::Cdc, dir: 1.0, mv: K::CrouchJab, facing: 1.0, wait: 12, press: 12, hit_frame: 18, value: 1.0, kills: false, ctx: Ctx::Crouch, aux: 2, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
        let mut b = kaz(0.0);
        b.ctx = Some(Ctx::Crouch);
        let (steps, _) = to_steps(&cand, &b, &|_, _| 0, &|_| 0, &halt);
        let seq = flat(&steps);
        let a = seq.iter().find(|i| i.attack).expect("le A du crouch jab");
        assert_eq!((a.stick_x, a.stick_y), (0, -92));
    }
    #[test]
    fn v68_infinite_cdc_one_frame_of_crouch_dash_then_the_angle() {

        let halt = Halt { inf: Some((0, 0, -30, -90)), ..Halt::default() };
        assert_eq!(halt.cdc_at(), 1);
        let cand = KCand { ap: Ap::Cdc, dir: 1.0, mv: K::CrouchJab, facing: 1.0, wait: 12, press: 12, hit_frame: 18, value: 1.0, kills: false, ctx: Ctx::Crouch, aux: 2, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
        let mut b = kaz(0.0);
        b.ctx = Some(Ctx::Crouch);
        let (steps, _) = to_steps(&cand, &b, &|_, _| 0, &|_| 0, &halt);
        let seq = flat(&steps);

        assert_eq!((seq[4].stick_x, seq[4].stick_y), (90, -90));
        assert_eq!((seq[5].stick_x, seq[5].stick_y), (-30, -90));
        assert!(seq[5..12].iter().all(|i| (i.stick_x, i.stick_y) == (-30, -90) && !i.attack));
        let a = seq.iter().position(|i| i.attack).expect("le A du crouch jab");
        assert_eq!(a, 12);
        assert_eq!((seq[a].stick_x, seq[a].stick_y), (-30, -90));

        let candl = KCand { facing: -1.0, dir: -1.0, ..cand };
        let (steps, _) = to_steps(&candl, &b, &|_, _| 0, &|_| 0, &halt);
        assert_eq!(flat(&steps)[5].stick_x, 30);
    }
    #[test]
    fn v49_demon_god_fist_is_buffered_during_landing_lag() {

        let w = world();
        let only = |m: K, x: Ctx| if m == K::Dgf { reliab(m, x) } else { 0.0 };
        let k = Know { reliab: &only, ..know() };
        let o = OppState { x: 9.0, y: 0.0, vx: 0.0, vy: 0.0, grounded: true, percent: 50.0, actionable_in: 40, body: body(98.0, 0.087, 1.5, 3), lands_untechable: true, in_move: false, lying: false,
                           rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let mut b = kaz(0.0);
        b.busy = 8;
        b.buffer_ok = true;
        let c = best(&b, &o, &w, &k, 1).expect("DGF");
        println!("DGF après un atterrissage (lag 8) : bouton à {}, contact à {}", c.press, c.hit_frame);
        assert_eq!(c.mv, K::Dgf);
        assert!(c.press <= b.busy + 3, "bouton {} : bufferisé pendant le lag", c.press);
        b.buffer_ok = false;
        let c2 = best(&b, &o, &w, &k, 1).expect("DGF");
        assert!(c2.press >= b.busy + 7, "sans buffer : {}", c2.press);
    }
    #[test]
    fn print_nair_dgf_debug() {
        let w = world();
        let bd = body(98.0, 0.087, 1.5, 3);
        for pct in [14.0f32, 25.0, 35.0, 45.0] {
            let only = |m: K, x: Ctx| if m == K::Nair || m == K::Dgf { super::tests::reliab(m, x) } else { 0.0 };
            let k = Know { reliab: &only, para: Some((32, 27)), ..know() };
            let (b, o) = after_ewgf(bd, pct, (32, 27));
            let (opath, oland) = planner::opp_path(&o, &w);
            let limit = hit_limit(&o, oland).min(HORIZON as u32 - 1).min(b.busy + MAX_PLAN_FRAMES);
            println!("=== Mario EWGF à {pct} % (limite {limit})");
            let m = data::get(K::Nair);
            let mut rows: Vec<(i32, String)> = Vec::new();
            for ap in approaches(&b, false, &k, true) {
                for dir in [-1.0f32, 1.0] {
                    let (path, fp) = bot_path(&b, ap, dir, &w, &k, 0.0);
                    let land = landing_in(&b, &path);
                    let Some(ctx) = allowed(m, ap, dir, 1.0, &b) else { continue };
                    for wait in 0..70u32 {
                        let mut br = Vec::new();
                        let Some(c) = try_move_at(&b, &o, &w, &k, m, ap, dir, 1.0, ctx, fp, &path, &opath, limit, land, &[K::Ewgf], &mut br, Some(wait)) else { continue };
                        let Some(x) = br.first() else { continue };
                        let ak = (c.hit_frame + 1).saturating_sub(c.press + m.startup);
                        let d = best_root_ext(&x.nb, &x.nos[0], &w, &k, 1, &[K::Ewgf, K::Nair], Some(&[K::Dgf]));
                        let adv = x.nos[0].actionable_in as i32 - x.nb.busy as i32;
                        let (op2, land2) = planner::opp_path(&x.nos[0], &w);
                        rows.push((adv, format!("  nair [{} {}] bouton {} contact {} (frame active {}, lui y {:+.0}) +{:.1} % v({:.2},{:.2}) libre à {} posé à {:?} | Kazuya libre à {} (x{:+.0} y{:+.0}), lui dans 20 f : x{:+.0} y{:+.0} | avance {} | DGF : {}",
                            ap.name(), dir, c.press, c.hit_frame, ak + 1, opath[c.hit_frame as usize].1, x.nos[0].percent - o.percent, x.nos[0].vx, x.nos[0].vy, x.nos[0].actionable_in, land2, x.nb.busy, x.nb.x, x.nb.y, op2[19].0, op2[19].1, adv,
                            d.map_or("aucun".to_string(), |(d, _)| format!("contact {} valeur {:.0}", d.hit_frame, d.value)))));
                    }
                }
            }
            rows.sort_by_key(|r| -r.0);
            for r in rows.iter().take(8) { println!("{}", r.1); }
            println!("  ... {} nairs possibles, dont {} avec DGF", rows.len(), rows.iter().filter(|r| !r.1.ends_with("aucun")).count());
        }
    }
    #[test]
    fn print_tod_debug() {
        let w = world();
        let hc = crate::brain::kz::HitCalib::default();
        let calib = |id: K, g: bool| hc.factor(id, g);
        let bd = body(98.0, 0.087, 1.5, 3);
        let facts = crate::brain::matchup::ComboFacts { dthrow_ewgf: 1, ewgf_nair_dgf: [14.0, 25.0, 48.0, 50.0], ..crate::brain::matchup::ComboFacts::UNKNOWN };
        let k = Know { para: Some((32, 27)), facts, calib: &calib, ..know() };
        for pct in [0.0f32, 15.0, 30.0] {
            let (b, o) = after_ewgf(bd, pct, (32, 27));
            let (op, land) = planner::opp_path(&o, &w);
            println!("=== Mario, EWGF à {pct} % : libre à {}, posé à {:?}, y aux frames 40..75 par 5 : {:?}", o.actionable_in, land, (8..14).map(|i| format!("{:.0}", op[(i * 5).min(planner::HORIZON - 1)].1)).collect::<Vec<_>>());
            for only in [K::Nair, K::CrouchJab, K::Ewgf, K::Jab1, K::Usmash, K::Dgf] {
                let Some((c, next)) = best_root_ext(&b, &o, &w, &k, 3, &[K::Ewgf], Some(&[only])) else { println!("   {} : aucun", data::get(only).name); continue };
                print!("   {} [{}] bouton {} contact {} (lui y {:+.0}) valeur {:.0}", data::get(c.mv).name, c.ap.name(), c.press, c.hit_frame, op[c.hit_frame as usize].1, c.value);
                if let Some((nb, no)) = next {
                    let (op2, land2) = planner::opp_path(&no, &w);
                    println!(" -> lui {:.0} % x{:+.0} y{:+.0} v({:.2},{:.2}) libre à {} posé à {:?} (untech {}) | Kazuya x{:+.0} y{:+.0} libre à {} ; y de lui +5,+10,+15,+20 : {:.0} {:.0} {:.0} {:.0}",
                             no.percent, no.x, no.y, no.vx, no.vy, no.actionable_in, land2, no.lands_untechable, nb.x, nb.y, nb.busy, op2[4].1, op2[9].1, op2[14].1, op2[19].1);
                    let (l, kill, p2) = play_line(&nb, &no, &w, &k, &[K::Ewgf, c.mv], 14);
                    println!("        suite : {} | {} à {:.0} %", l.join(" > "), if kill { "TUÉ" } else { "arrêt" }, p2);
                } else { println!(); }
            }
        }
    }
    #[test]
    fn print_tod_lines() {
        let w = world();
        let hc = crate::brain::kz::HitCalib::default();
        let calib = |id: K, g: bool| hc.factor(id, g);
        for (name, wt, g, fs, esc, site) in SITE_ENDGF.iter().filter(|r| ["mario", "fox", "bowser", "purin", "pikachu", "dolly", "cloud", "reflet", "pitb", "kirby", "ganon", "samus"].contains(&r.0)) {
            let bd = body(*wt, *g, *fs, *esc);
            let facts = crate::brain::matchup::ComboFacts { dthrow_ewgf: 1, ewgf_nair_dgf: *site, ..crate::brain::matchup::ComboFacts::UNKNOWN };
            let k = Know { para: Some((32, 27)), facts, calib: &calib, ..know() };

            let (b, o) = after_ewgf(bd, 0.0, (32, 27));
            let (l, kill, pct) = play_line(&b, &o, &w, &k, &[K::Ewgf], 18);
            println!("{name} | EWGF à 0 % : {} coups, {} à {:.0} % : EWGF > {}", l.len() + 1, if kill { "TUÉ" } else { "arrêt" }, pct, l.join(" > "));

            let m = data::get(K::CrouchJab);
            let lc = launch(&m.hit_g, 0.0, &bd, 1.0, true, 0.0, 1.0, false);
            let oc = OppState { x: 11.0, y: 0.0, vx: lc.vx, vy: lc.vy, grounded: false, percent: 6.0, actionable_in: actionable_after(&lc),
                                body: bd, lands_untechable: true, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
            let mut bc = kaz(0.0);
            bc.ctx = Some(Ctx::Crouch); bc.crouch_frames = 6; bc.busy = 19; bc.cj_reps = 1; bc.repeat_in = 9; bc.smash_ok = true; bc.buffer_ok = true;
            let (l, kill, pct) = play_line(&bc, &oc, &w, &k, &[K::CrouchJab], 30);
            println!("{name} | crouch jab à 0 % : {} coups, {} à {:.0} % : CJ > {}", l.len() + 1, if kill { "TUÉ" } else { "arrêt" }, pct, l.join(" > "));

            let k2 = Know { cdc_rel: 0.2, ..k };
            let (l, kill, pct) = play_line(&bc, &oc, &w, &k2, &[K::CrouchJab], 30);
            println!("{name} | sans infini, crouch jab à 0 % : {} coups, {} à {:.0} % : CJ > {}", l.len() + 1, if kill { "TUÉ" } else { "arrêt" }, pct, l.join(" > "));
            let (b, o) = after_ewgf(bd, 20.0, (32, 27));
            let (l, kill, pct) = play_line(&b, &o, &w, &k2, &[K::Ewgf], 18);
            println!("{name} | sans infini, EWGF à 20 % : {} coups, {} à {:.0} % : EWGF > {}", l.len() + 1, if kill { "TUÉ" } else { "arrêt" }, pct, l.join(" > "));
        }
    }
    #[test]
    fn v88_cdc_waits_for_the_end_of_the_crouch_jab_and_goes_through_neutral() {

        let mut b = kaz(0.0);
        b.ctx = Some(Ctx::Crouch); b.crouch_frames = 6; b.busy = 19; b.cj_reps = 2; b.repeat_in = 9;
        let k = Know { cdc_from: 3, ..know() };
        assert_eq!(cdc_start(&b, &k), 19);

        let mut l = crate::brain::kz::CdcLearn::default();
        for d in 0..6 { l.dash = d; assert!(l.inf().1 >= 1, "dash {d} : pas de frame au neutre"); }
        l.dash = 0;
        let halt = Halt { inf: Some(l.inf()), ..Halt::default() };
        let c = KCand { ap: Ap::Cdc, dir: 1.0, mv: K::CrouchJab, facing: 1.0, wait: 30, press: 32, hit_frame: 38, value: 1.0, kills: false,
                        ctx: Ctx::Crouch, aux: cdc_start(&b, &k) - 2, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
        let (steps, _) = to_steps(&c, &b, &|_, _| 0, &|_| 0, &halt);
        let mut seq = Vec::new();
        for st in &steps { let (n, i) = match st { Step::Hold(n, i) | Step::Track(n, i) | Step::Aim(n, i, _) | Step::Chase(n, i, _, _) | Step::Under(n, i, _, _, _) => (*n, *i), Step::NairWhen(n, _, _, _) => (*n, BotInput { attack: true, ..BotInput::NEUTRAL }) }; for _ in 0..n { seq.push(i); } }

        assert!(seq[19].stick_x > 0 && seq[19].stick_y < 0, "le dernier 3 à la frame 19 : {:?}", seq[19]);
        assert!(seq[20].stick_x == 0 && seq[20].stick_y == 0 && !seq[20].attack, "neutre à la frame 20 : {:?}", seq[20]);
    }
    #[test]
    fn v92_the_infinite_stops_at_the_edge_of_a_platform() {
        let mut w = world();
        w.plats[0] = (30.0, -20.0, 20.0); w.n_plats = 1;
        let mut b = kaz(0.0); b.y = 30.0;
        let mut o = super::tests::opp(12.0, 30.0, 10.0, 20);
        assert!((room_behind(&b, &o, &w) - 8.0).abs() < 0.01, "plateforme : {}", room_behind(&b, &o, &w));
        assert!(room_behind(&b, &o, &w) < LOOP_EXIT_ROOM);
        o.y = 0.0;
        assert!(room_behind(&b, &o, &w) > 30.0, "au sol : les bords de la scène");
    }
    #[test]
    fn ewgf_flight_matches_the_lab_recording() {
        let w = world();
        let terry = body(108.0, 0.09, 1.48, 3);

        let (_b, o) = after_ewgf(terry, 18.0, (32, 27));
        let (op, land) = planner::opp_path(&o, &w);

        let mut worst = 0.0f32;
        let mut line = String::new();
        for (i, real) in TERRY_EWGF_18.iter().enumerate() {
            let m = op[31 + i].1;
            worst = worst.max((m - real).abs());
            line.push_str(&format!("{:.0}/{:.0} ", m, real));
        }
        println!("hauteur modèle/réel, frame par frame depuis sa libération : {}", line);
        println!("écart max {:.1} | modèle : libre {} f après le contact (réel 73), posé à {:?} | vitesse de départ modèle ({:.2}, {:.2})", worst, o.actionable_in + 1, land, o.vx, o.vy);
        assert!(worst <= 2.0, "le vol de l'EWGF s'écarte du jeu de {:.1} unités", worst);
        assert!((o.actionable_in as i32 + 1 - 73).abs() <= 2, "fin de hitstun : modèle {} contre 73 dans le jeu", o.actionable_in + 1);
    }
    #[test]
    fn midflight_state_read_from_the_game_follows_the_real_flight() {

        let w = world();
        let terry = body(108.0, 0.09, 1.48, 3);
        let mut o = OppState { x: 10.0, y: 11.0, vx: 0.0, vy: 0.0, grounded: false, percent: 34.0, actionable_in: 41, body: terry,
                               lands_untechable: false, in_move: false, lying: false, rate: physics::rate_seq(3.62, 13, 1), rate_t: 12, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        o.set_flight_from_read(-0.42, 11.26, 3.62, 0.0, physics::VERTICAL_FALL_SPEED);
        let (op, _) = planner::opp_path(&o, &w);
        let mut worst = 0.0f32;
        for (i, real) in TERRY_EWGF_18.iter().enumerate().skip(1) { worst = worst.max((op[i - 1].1 - real).abs()); }
        let v: Vec<String> = (0..12).map(|i| format!("{:.0}", op[i].1)).collect();
        println!("modèle depuis l'état lu (frames suivantes) : {} | réel : 20 26 30 33 35 36 36 37 37 36 36 36 | écart max {:.1}", v.join(" "), worst);
        assert!(worst <= 2.0, "depuis l'état lu, le vol s'écarte du jeu de {:.1} unités", worst);

        let mut o2 = OppState { y: 37.0, actionable_in: 33, rate: physics::rate_seq(1.63, 5, 1), rate_t: 4, ..o };
        o2.set_flight_from_read(-0.2, 0.12, 1.63, physics::VERTICAL_FALL_SPEED, physics::VERTICAL_FALL_SPEED);
        let (op2, _) = planner::opp_path(&o2, &w);
        let mut worst2 = 0.0f32;
        for (i, real) in TERRY_EWGF_18.iter().enumerate().skip(9) { worst2 = worst2.max((op2[i - 9].1 - real).abs()); }
        println!("depuis l'état lu 8 frames plus tard : écart max {:.1}", worst2);
        assert!(worst2 <= 2.5, "en plein vol, le modèle s'écarte du jeu de {:.1} unités", worst2);
    }
    #[test]
    fn print_kill_percents_old_vs_new_flight() {
        let w = world();
        println!("blast zones : {:?}", w.bz);
        for (name, bd) in [("Mario", body(98.0, 0.087, 1.5, 3)), ("Terry", body(108.0, 0.09, 1.48, 3)), ("Fox", body(77.0, 0.23, 2.1, 2)), ("Rondoudou", body(68.0, 0.053, 0.98, 3))] {
            for id in [K::Du, K::Usmash, K::Fsmash, K::Bair, K::Lsk, K::Uair, K::Ewgf, K::Dsmash] {
                let m = data::get(id);
                for (x, gr) in [(0.0f32, true), (60.0, true)] {
                    let hit = if gr { m.hit_g } else { m.hit_a };
                    let sm = hit.hs_mul.clamp(0.3, 1.6);
                    let h = Hit { damage: hit.damage, angle: hit.angle, bkb: hit.bkb * sm, kbg: hit.kbg * sm };
                    let facing = if id == K::Bair { -1.0 } else { 1.0 };
                    let find = |new: bool| (0..300).find(|p| {
                        let l = physics::launch_full(&h, *p as f32, &bd, facing, gr, 0.0, 1.0, 1.0);
                        if new { physics::flies_out(x, 0.0, &l, &bd, &w.bz) } else { physics::trajectory(x, 0.0, &l, &bd, l.hitstun.max(1)).iter().any(|(px, py)| *px < w.bz.left || *px > w.bz.right || *py > w.bz.top || *py < w.bz.bottom) }
                    });
                    println!("{name} {} x{} : sans DI, tue à {:?} % (ancien vol) / {:?} % (vol v48)", m.name, x, find(false), find(true));
                }
            }
        }
    }
    #[test]
    fn print_followups_after_ewgf_v48() {
        let w = world();
        let facts = crate::brain::matchup::ComboFacts { dthrow_ewgf: 1, ..crate::brain::matchup::ComboFacts::UNKNOWN };
        for (name, bd, para) in [("Mario", body(98.0, 0.087, 1.5, 3), (32u32, 27u32)), ("Terry", body(108.0, 0.09, 1.48, 3), (32, 27)), ("Fox", body(77.0, 0.23, 2.1, 2), (32, 27))] {
            let k = Know { para: Some(para), facts, ..know() };
            for pct in [0.0f32, 10.0, 18.0, 25.0, 35.0, 45.0, 55.0, 70.0, 90.0, 110.0] {
                let (b, o) = after_ewgf(bd, pct, para);
                let (op, land) = planner::opp_path(&o, &w);
                let c = best_from(&b, &o, &w, &k, 3, &[K::Ewgf]);
                let apex = op.iter().map(|p| p.1).fold(0.0f32, f32::max);
                match c {
                    Some(c) => println!("{name} EWGF à {pct} % : {} ({}), bouton {}, contact {} (lui y {:+.0}), valeur {:.0}{} | sommet {:+.0}, libre à {}, posé à {:?}",
                        data::get(c.mv).name, c.ap.name(), c.press, c.hit_frame, op[c.hit_frame as usize].1, c.value, if c.kills { " KILL" } else { "" }, apex, o.actionable_in, land),
                    None => println!("{name} EWGF à {pct} % : rien | sommet {:+.0}, libre à {}", apex, o.actionable_in),
                }
            }
        }
    }
    #[test]
    fn calibration_vs_game_logs() {

        let dp = body(96.0, 0.11, 1.83, 3);
        let samples: &[(K, f32, bool, u32)] = &[
            (K::Wgf, 17.0, true, 52), (K::Du, 55.0, false, 51), (K::DashAttack, 73.0, false, 45), (K::Lsk, 93.0, false, 60),
            (K::Lsk, 111.0, true, 62), (K::Wgf, 14.0, false, 46), (K::Ewgf, 49.0, false, 49), (K::Ewgf, 18.0, false, 48),
            (K::Jab1, 44.0, false, 15), (K::Btilt, 78.0, false, 49), (K::Wgf, 114.0, true, 54), (K::Nair, 160.0, false, 50),
            (K::Nair, 171.0, true, 72), (K::Nair, 13.0, true, 23),
        ];
        let mut errs = Vec::new();
        for &(id, pct_after, grounded, real) in samples {
            let m = data::get(id);
            let hit = if grounded { m.hit_g } else { m.hit_a };
            let pre = (pct_after - hit.damage * physics::ONE_V_ONE_DAMAGE).max(0.0);
            let l = launch(&hit, pre, &dp, 1.0, grounded, 0.0, 1.0, false);

            let mut hc = hit;
            hc.hs_mul = crate::brain::kz::HitCalib::default().factor(id, grounded);
            let lc = launch(&hc, pre, &dp, 1.0, grounded, 0.0, 1.0, false);

            let d = physics::read_hitstun(lc.hitstun).round() as i32 - real as i32;
            errs.push((id, pct_after, d));
            println!("{:>18} à {:>3.0} % ({}) : modèle {:>3} f, corrigé {:>3} f (compteur lu attendu {:.0}) | jeu {:>3} f | écart {:+} | facteur idéal {:.2}", m.name, pct_after, if grounded { "sol" } else { "air" }, l.hitstun, lc.hitstun, physics::read_hitstun(lc.hitstun), real, d, physics::nominal_hitstun(real as f32) / l.hitstun as f32);
        }
        let big: Vec<_> = errs.iter().filter(|e| e.2.abs() > 6).collect();
        println!("écarts > 6 frames après correction : {}", big.len());
        assert!(big.len() <= 2, "la correction doit coller au jeu : {big:?}");
    }
    #[test]
    fn print_dsmash_kill_debug() {
        let w = world();
        let k = Know { para: Some((23, 26)), ..know() };
        let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), 35.0, (23, 26));
        let (op, land) = planner::opp_path(&o, &w);
        let ys: Vec<String> = (0..64).step_by(4).map(|i| format!("{}:({:.0},{:.0})", i, op[i].0, op[i].1)).collect();
        println!("rate {:.2} rate_t {} libre {} posé {:?} | {}", o.rate, o.rate_t, o.actionable_in, land, ys.join(" "));
        if let Some(c) = best_root(&b, &o, &w, &k, 1, &[K::Ewgf], Some(&[K::Dsmash])) {
            println!("dsmash : contact {} kills {} valeur {:.0} | lui à ({:.0},{:.0})", c.hit_frame, c.kills, c.value, op[c.hit_frame as usize].0, op[c.hit_frame as usize].1);
        }
    }
    #[test]
    fn print_throws_vs_lab() {

        for (name, bd, t, after, v, hs) in [
            ("Terry dthrow 10 %", body(108.0, 0.09, 1.48, 3), data::KThrow::D, 10.0f32, (0.66f32, 1.96f32), 28.0f32),
            ("Terry dthrow 9 %", body(108.0, 0.09, 1.48, 3), data::KThrow::D, 9.0, (0.66, 1.96), 28.0),
            ("Robin dthrow 9 %", body(95.0, 0.089, 1.5, 3), data::KThrow::D, 9.0, (0.0, 0.0), 28.0),
            ("Terry bthrow? 83 %", body(108.0, 0.09, 1.48, 3), data::KThrow::B, 83.0, (8.33, 9.37), 50.0),
            ("Terry fthrow? 83 %", body(108.0, 0.09, 1.48, 3), data::KThrow::F, 83.0, (8.33, 9.37), 50.0),
            ("Terry uthrow? 83 %", body(108.0, 0.09, 1.48, 3), data::KThrow::U, 83.0, (8.33, 9.37), 50.0),
            ("Robin ?throw 69 % F", body(95.0, 0.089, 1.5, 3), data::KThrow::F, 69.0, (7.54, 8.49), 48.0),
            ("Robin ?throw 69 % B", body(95.0, 0.089, 1.5, 3), data::KThrow::B, 69.0, (7.54, 8.49), 48.0),
        ] {
            let td = data::throw(t);
            let pre = (after - td.hit.damage * physics::ONE_V_ONE_DAMAGE).max(0.0);
            let l = launch(&td.hit, pre, &bd, 1.0, td.grounded, 0.0, 1.0, false);
            let (r0, _) = physics::speed_up(l.hitstun);
            let sp = (l.vx * l.vx + l.vy * l.vy).sqrt();
            let rd = (v.0 * v.0 + v.1 * v.1).sqrt();
            println!("{name} : modèle KB {:.1}, angle {:.0}°, vitesse {:.2} (x r0 {:.2} = {:.2}), hitstun {} (lu attendu {:.1}) | jeu : vitesse lue {:.2} (angle {:.0}°), hitstun lu {}",
                     l.kb, l.angle_deg, sp, r0, (sp - 0.051) * r0, l.hitstun, physics::read_hitstun(l.hitstun), rd, v.1.atan2(v.0).to_degrees(), hs);
        }
    }
    #[test]
    fn print_dthrow_ewgf() {

        let w = world();
        let hc = crate::brain::kz::HitCalib::default();
        let calib = |id: K, g: bool| hc.factor(id, g);
        let mut facts = crate::brain::matchup::ComboFacts::UNKNOWN;
        facts.dthrow_ewgf = 1;
        let k = Know { calib: &calib, facts, ..know() };
        let snake = body(106.0, 0.08, 1.73, 1);
        let td = data::throw(data::KThrow::D);
        for pct in [0.0f32, 10.0, 20.0, 30.0] {
            let pre = pct + td.pre * physics::ONE_V_ONE_DAMAGE;
            let l = launch(&td.hit, pre, &snake, 1.0, td.grounded, 0.0, 1.0, false);
            let mut b = kaz(0.0);
            b.busy = td.faf - td.release;
            b.buffer_ok = true;
            let o = OppState { x: td.at.0, y: 2.0, vx: l.vx, vy: l.vy, grounded: false, percent: pre + td.hit.damage * 1.2,
                               actionable_in: actionable_after(&l), body: snake, lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
            let (op, _) = planner::opp_path(&o, &w);
            let ys: Vec<String> = (0..36).step_by(4).map(|i| format!("+{}:({:.0},{:.0})", i + 1, op[i].0, op[i].1)).collect();
            println!("dthrow à {pct} % : vitesse ({:.2}, {:.2}), hitstun {}, libre dans {} | Kazuya libre dans {} | {}", l.vx, l.vy, l.hitstun, o.actionable_in, b.busy, ys.join(" "));
            let only = |m: K, x: Ctx| if m == K::Ewgf { reliab(m, x) } else { 0.0 };
            let ke = Know { reliab: &only, ..k };
            match best_from(&b, &o, &w, &ke, 1, &[K::Grab]) {
                Some(c) => println!("    EWGF : {} attente {} contact {} valeur {:.0}", c.ap.name(), c.wait, c.hit_frame, c.value),
                None => println!("    EWGF : aucun contact simulé"),
            }
        }
    }
    #[test]
    fn print_snake_kill_routes() {

        let w = world();
        let hc = crate::brain::kz::HitCalib::default();
        let calib = |id: K, g: bool| hc.factor(id, g);
        let snake = body(106.0, 0.098, 1.6, 3);
        for pct in [30.0f32, 50.0, 70.0, 90.0] {
            let k = Know { para: Some((31, 28)), calib: &calib, ..know() };
            let (b, o) = after_ewgf(snake, pct, (31, 28));
            let line = plan_line(&b, &o, &w, &k, 3, &[K::Ewgf]);
            let s: Vec<String> = line.iter().map(|c| format!("{}{} ({}, contact {}, {:.0})", data::get(c.mv).name, if c.kills { " KILL" } else { "" }, c.ap.name(), c.hit_frame, c.value)).collect();
            println!("snake {pct:>3} % : EWGF > {}", s.join(" > "));
        }
    }
    #[test]
    fn print_after_nair_state() {

        let w = world();
        let hc = crate::brain::kz::HitCalib::default();
        let calib = |id: K, g: bool| hc.factor(id, g);
        let k = Know { para: Some((31, 28)), calib: &calib, ..know() };
        for pct in [30.0f32, 50.0, 70.0] {
            let (b, o) = after_ewgf(body(106.0, 0.098, 1.6, 3), pct, (31, 28));
            let (op, _) = planner::opp_path(&o, &w);
            let ys: Vec<String> = (0..68).step_by(6).map(|i| format!("{}:({:.0},{:.0})", i, op[i].0 - b.x, op[i].1)).collect();
            println!("{pct} % après EWGF (libre dans {}) : {}", o.actionable_in, ys.join(" "));
            match best_root(&b, &o, &w, &k, 1, &[K::Ewgf], Some(&[K::Nair])) {
                Some(c) => println!("    nair : {} attente {} contact {} valeur {:.0}", c.ap.name(), c.wait, c.hit_frame, c.value),
                None => println!("    nair : aucun"),
            }

            let line = plan_line(&b, &o, &w, &k, 3, &[K::Ewgf]);
            let s: Vec<String> = line.iter().map(|c| format!("{} ({}, attente {}, contact {}, {:.0})", data::get(c.mv).name, c.ap.name(), c.wait, c.hit_frame, c.value)).collect();
            println!("    ligne prof 3 : EWGF > {}", s.join(" > "));

            let (opath, oland) = planner::opp_path(&o, &w);
            let limit = hit_limit(&o, oland);
            let mut branches = Vec::new();
            let toward = if o.x >= b.x { 1.0 } else { -1.0 };
            for ap in approaches(&b, false, &k, true) {
                for dir in [-1.0f32, 1.0] {
                    let (path, fp) = bot_path(&b, ap, dir, &w, &k, 0.0);
                    let land = landing_in(&b, &path);
                    let m = data::get(K::Nair);
                    let Some(ctx) = allowed(m, ap, dir, toward, &b) else { continue };
                    let _ = try_move(&b, &o, &w, &k, m, ap, dir, toward, ctx, fp, &path, &opath, limit, land, &[K::Ewgf], &mut branches);
                }
            }
            for br in branches.iter().take(40) {
                let after = best_from(&br.nb, &br.nos[0], &w, &k, 1, &[K::Ewgf, K::Nair]);
                if br.c.hit_frame >= 56 || after.map_or(false, |a| a.value > 0.0) {
                    println!("      nair {} contact {} (lui y {:.0}) -> Kazuya occupé {} | lui libre {} posé {} | suite : {}", br.c.ap.name(), br.c.hit_frame, br.nos[0].y, br.nb.busy, br.nos[0].actionable_in, br.nos[0].lands_untechable,
                             after.filter(|a| a.value > 0.0).map_or("aucune".to_string(), |a| format!("{} contact {} valeur {:.0}", data::get(a.mv).name, a.hit_frame, a.value)));
                }
            }
            let Some((c, next)) = best_root_ext(&b, &o, &w, &k, 1, &[K::Ewgf], Some(&[K::Nair])) else { println!("{pct} % : pas de nair"); continue };
            let Some((nb, no)) = next else { continue };
            let (opath, oland) = planner::opp_path(&no, &w);
            println!("{pct} % : nair {} contact {} | Kazuya y {:.0} occupé {} sol {} | lui x{:.0} y{:.0} v({:.2},{:.2}) libre dans {} (posé à {:?}, intechable {}) limite {}",
                     c.ap.name(), c.hit_frame, nb.y, nb.busy, nb.grounded, no.x - nb.x, no.y, no.vx, no.vy, no.actionable_in, oland, no.lands_untechable, hit_limit(&no, oland));
            let ys: Vec<String> = (0..40).step_by(4).map(|i| format!("{}:({:.0},{:.0})", i, opath[i].0 - nb.x, opath[i].1)).collect();
            println!("    lui : {}", ys.join(" "));
            for id in [K::Ewgf, K::Utilt1, K::CrouchJab, K::DFtilt1, K::Dgf] {
                let r = best_root(&nb, &no, &w, &k, 1, &[K::Ewgf, K::Nair], Some(&[id]));
                println!("    {} : {}", data::get(id).name, r.map_or("aucun".to_string(), |x| format!("{} attente {} contact {} valeur {:.0}", x.ap.name(), x.wait, x.hit_frame, x.value)));
            }
        }
    }
    #[test]
    fn print_routes_after_ewgf() {
        let w = world();
        for (name, body, win) in [("mario", body(98.0, 0.087, 1.5, 3), [14.0, 25.0, 48.0, 50.0]), ("fox", body(77.0, 0.23, 2.1, 2), [13.0, 19.0, 40.0, 42.0]), ("bowser", body(135.0, 0.125, 1.77, 4), [22.0, 32.0, 62.0, 65.0])] {
            let facts = crate::brain::matchup::ComboFacts { ewgf_nair_dgf: win, ..crate::brain::matchup::ComboFacts::UNKNOWN };
            let k = Know { para: Some((23, 26)), facts, ..know() };
            for pct in [0.0f32, 15.0, 25.0, 35.0, 45.0, 60.0, 80.0, 110.0] {
                let (b, o) = after_ewgf(body, pct, (23, 26));
                let line = plan_line(&b, &o, &w, &k, 3, &[K::Ewgf]);
                let s: Vec<String> = line.iter().map(|c| format!("{} ({}, attente {}, contact {}, {:.0})", data::get(c.mv).name, c.ap.name(), c.wait, c.hit_frame, c.value)).collect();
                println!("{name} {pct:>3} % : EWGF > {}", s.join(" > "));
            }
        }
    }

    #[test]
    fn electric_loop_crouch_jab_after_ewgf() {

        let w = world();
        let robin = body(95.0, 0.084, 1.53, 3);
        let k = Know { para: Some((31, 27)), ..know() };
        let mut found = 0;
        for pct in [0.0f32, 10.0, 20.0, 30.0, 45.0, 60.0, 90.0] {
            let (b, o) = after_ewgf(robin, pct, (31, 27));
            let r = best_root_ext(&b, &o, &w, &k, 1, &[K::Ewgf], Some(&[K::CrouchJab]));
            let line = plan_line(&b, &o, &w, &k, 3, &[K::Ewgf]);
            let s: Vec<String> = line.iter().map(|c| format!("{} ({}, attente {}, contact {})", data::get(c.mv).name, c.ap.name(), c.wait, c.hit_frame)).collect();
            let (op, land) = planner::opp_path(&o, &w);
            println!("{pct:>3} % : crouch jab : {} | meilleur : EWGF > {} | lui posé à {:?}, libre dans {}, y à 40/50/55/60 : {:.0} {:.0} {:.0} {:.0}",
                     r.as_ref().map_or("aucun".to_string(), |(c, _)| format!("{} attente {} contact {} valeur {:.0}", c.ap.name(), c.wait, c.hit_frame, c.value)),
                     s.join(" > "), land, o.actionable_in, op[40].1, op[50].1, op[55].1, op[60].1);
            if let Some((c, _)) = &r {
                let vs: Vec<String> = [-1.0f32, -0.5, 0.5, 1.0].iter().map(|di| {
                    let (_, od) = after_ewgf_di(robin, pct, (31, 27), *di);
                    let (opd, _) = planner::opp_path(&od, &w);
                    format!("DI {:+.1} : {} (x{:+.0} à 60)", di, verify(&b, &od, &w, &k, c).map_or("rate".to_string(), |x| format!("touche ({:.0})", x.value)), opd[60].0 - o.x)
                }).collect();
                println!("      contre la DI : {}", vs.join(" | "));
            }
            if pct <= 30.0 && r.is_some() { found += 1; }
        }
        assert!(found >= 2, "EWGF > crouch jab à bas %");
    }
    #[test]
    fn print_nair_vs_di_after_ewgf() {

        let w = world();
        let robin = body(95.0, 0.084, 1.53, 3);
        let k = Know { para: Some((31, 27)), ..know() };
        for pct in [0.0f32, 15.0, 30.0, 45.0] {
            let (b, o) = after_ewgf(robin, pct, (31, 27));
            for (name, only) in [("nair", K::Nair), ("crouch jab", K::CrouchJab)] {

                let mut out = Vec::new();
                for di0 in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
                    let (_, od) = after_ewgf_di(robin, pct, (31, 27), di0);
                    let Some((c, _)) = best_root_ext(&b, &od, &w, &k, 1, &[K::Ewgf], Some(&[only])) else { out.push(format!("DI {di0:+.1} : rien")); continue };
                    let ok: Vec<&str> = [-1.0f32, -0.5, 0.0, 0.5, 1.0].iter().map(|d| {
                        let (_, odd) = after_ewgf_di(robin, pct, (31, 27), *d);
                        if verify(&b, &odd, &w, &k, &c).map_or(false, |x| x.value > 0.0) { "o" } else { "." }
                    }).collect();
                    out.push(format!("DI {di0:+.1} : {} d{:+} att {} [{}]", c.ap.name(), c.dir, c.wait, ok.join("")));
                }
                let _ = o;
                println!("{pct:>3} % {name} : {}", out.join(" | "));
            }
        }
    }
    #[test]
    fn rar_bair_after_ewgf_at_the_ledge() {

        let w = world();
        let k = Know { para: Some((23, 26)), ..know() };
        let mut found = Vec::new();
        for pct in [90.0f32, 110.0, 130.0, 150.0] {
            let (mut b, mut o) = after_ewgf(body(98.0, 0.087, 1.5, 3), pct, (23, 26));

            b.x = 48.0;
            o.x = 58.0;
            let r = best_root_ext(&b, &o, &w, &k, 1, &[K::Ewgf], Some(&[K::Bair]));
            let line = plan_line(&b, &o, &w, &k, 2, &[K::Ewgf]);
            let s: Vec<String> = line.iter().map(|c| format!("{} ({}, contact {}{})", data::get(c.mv).name, c.ap.name(), c.hit_frame, if c.kills { ", KILL" } else { "" })).collect();
            println!("{pct:>3} % au bord : bair seul : {} | meilleur : EWGF > {}",
                     r.as_ref().map_or("aucun".to_string(), |(c, _)| format!("{} dir {:+} face {:+} attente {} contact {} valeur {:.0}{}", c.ap.name(), c.dir, c.facing, c.wait, c.hit_frame, c.value, if c.kills { " KILL" } else { "" })), s.join(" > "));
            if let Some((c, _)) = &r {
                let (p, _) = bot_path(&b, c.ap, c.dir, &w, &k, 0.0);
                let (op, _) = planner::opp_path(&o, &w);
                let t = c.hit_frame as usize;
                println!("      au contact : Kazuya x{:.0} y{:.0} (en l'air {}) | lui x{:.0} y{:.0}", p[t].0, p[t].1, p[t].2, op[t].0, op[t].1);
            }
            if let Some((c, _)) = r { found.push((pct, c.ap)); }
        }
        assert!(!found.is_empty(), "un bair après l'EWGF au bord à haut %");
    }
    #[test]
    fn print_nair_after_ewgf() {
        let w = world();
        let k = Know { para: Some((23, 26)), ..know() };
        for pct in [15.0f32, 25.0, 35.0, 45.0] {
            let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), pct, (23, 26));
            let (opath, oland) = planner::opp_path(&o, &w);
            let lim = hit_limit(&o, oland);
            let ys: Vec<String> = (20..70).step_by(4).map(|i| format!("{}:{:.0}", i, opath[i].1)).collect();
            println!("mario {pct} % : limite {lim}, actionable {} | lui y : {}", o.actionable_in, ys.join(" "));
            for d in [1u32, 3] {
                match best_root(&b, &o, &w, &k, d, &[K::Ewgf], Some(&[K::Nair])) {
                    Some(c) => println!("   nair (prof {d}) : {} attente {} bouton {} contact {} valeur {:.1}", c.ap.name(), c.wait, c.press, c.hit_frame, c.value),
                    None => println!("   nair (prof {d}) : aucun"),
                }
            }
            for ap in [Ap::ShortHop, Ap::FullHop] {
                let (path, fp) = bot_path(&b, ap, 1.0, &w, &k, 0.0);
                let ys: Vec<String> = (24..70).step_by(4).map(|i| format!("{}:{:.0}", i, path[i].1)).collect();
                println!("   {} : {} (fp {:?})", ap.name(), ys.join(" "), fp.nair);
            }
        }
    }

    #[test]
    fn print_nair_geometry() {
        let w = world();
        let k = Know { para: Some((23, 26)), ..know() };
        let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), 35.0, (23, 26));
        let (opath, oland) = planner::opp_path(&o, &w);
        let lim = hit_limit(&o, oland);
        let m = data::get(K::Nair);
        let (ow, oh, oyoff) = opp_box(&o, &k);
        println!("hurtbox {ow} x {oh} (+{oyoff}), limite {lim}");
        for ap in [Ap::FullHop, Ap::ShortHop] {
            let (path, _) = bot_path(&b, ap, 1.0, &w, &k, 0.0);

            let mut best = (f32::MIN, 0u32, 0u32);
            for delay in 0..30u32 {
                let mut b2 = b; b2.busy = b.busy + delay;
                let (p2, _) = bot_path(&b2, ap, 1.0, &w, &k, 0.0);
                for press in (b2.busy + ks::JUMP_SQUAT)..(b2.busy + 40) {
                    if press as usize + 16 >= HORIZON { break; }
                    if !p2[press as usize].2 { continue; }
                    for t in (press + m.startup - 1)..=(press + m.active_end - 1).min(lim) {
                        let (bx, by, air) = p2[t as usize];
                        if !air { break; }
                        let (ox, oy) = opath[t as usize];
                        let d = depth(&m.reach, 1.0, bx, by, ox, oy + oyoff, ow, oh);
                        if d > best.0 { best = (d, delay, t); }
                    }
                }
            }
            let _ = path;
            println!("{} : meilleur recouvrement {:.1} (saut retardé de {}, contact {})", ap.name(), best.0, best.1, best.2);
        }
    }

    #[test]
    fn print_du_kill_check() {
        let w = world();
        let m = data::get(K::Du);
        for pct in [40.0f32, 60.0, 80.0, 100.0, 120.0] {
            for y in [0.0f32, 20.0, 40.0, 60.0] {
                let mb = body(98.0, 0.087, 1.5, 3);
                let nodi = kills_nodi(&m.hit_a, pct, &mb, 10.0, y, 1.0, false, &w, 1.0, false);
                let l = launch(&m.hit_a, pct, &mb, 1.0, false, 0.0, 1.0, false);
                println!("DU sur mario {pct} % à y {y} : sans DI {} | kb {:.0} vx {:.2} vy {:.2} hitstun {}", nodi, l.kb, l.vx, l.vy, l.hitstun);
            }
        }
    }
    #[test]
    fn print_du_vs_nair() {
        let w = world();
        let k = Know { para: Some((23, 26)), ..know() };
        for pct in [15.0f32, 25.0, 35.0] {
            let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), pct, (23, 26));
            for id in [K::Du, K::Nair, K::Ewgf, K::Uair] {
                for d in [1u32, 2, 3] {
                    if let Some(c) = best_root(&b, &o, &w, &k, d, &[K::Ewgf], Some(&[id])) {
                        let line = plan_line(&b, &o, &w, &k, d, &[K::Ewgf]);
                        let _ = line;
                        println!("mario {pct} % {} prof {d} : {} attente {} contact {} valeur {:.1}", data::get(id).name, c.ap.name(), c.wait, c.hit_frame, c.value);
                    }
                }
            }
        }
    }

    pub const SITE_ENDGF: &[(&str, f32, f32, f32, u32, [f32; 4])] = &[
("mario", 98.0, 0.087, 1.5, 3, [14.0, 25.0, 48.0, 50.0]),
("donkey", 127.0, 0.085, 1.63, 4, [22.0, 32.0, 60.0, 62.0]),
("link", 104.0, 0.096, 1.6, 3, [15.0, 26.0, 51.0, 52.0]),
("samus", 108.0, 0.075, 1.33, 3, [16.0, 26.0, 52.0, 54.0]),
("samusd", 108.0, 0.075, 1.33, 3, [16.0, 26.0, 52.0, 54.0]),
("yoshi", 104.0, 0.08, 1.29, 1, [18.0, 26.0, 51.0, 52.0]),
("kirby", 79.0, 0.064, 1.23, 3, [10.0, 20.0, 41.0, 43.0]),
("fox", 77.0, 0.23, 2.1, 2, [13.0, 19.0, 40.0, 42.0]),
("pikachu", 79.0, 0.095, 1.55, 2, [10.0, 20.0, 41.0, 43.0]),
("luigi", 97.0, 0.083, 1.32, 1, [16.0, 25.0, 48.0, 50.0]),
("ness", 94.0, 0.077, 1.31, 3, [13.0, 23.0, 47.0, 49.0]),
("captain", 104.0, 0.12, 1.865, 3, [15.0, 27.0, 51.0, 52.0]),
("purin", 68.0, 0.053, 0.98, 1, [18.0, 22.0, 36.0, 38.0]),
("peach", 89.0, 0.07, 1.19, 3, [15.0, 25.0, 45.0, 47.0]),
("daisy", 89.0, 0.07, 1.19, 3, [15.0, 25.0, 45.0, 47.0]),
("bowser", 135.0, 0.125, 1.77, 4, [22.0, 32.0, 62.0, 65.0]),
("iceclimbers", 92.0, 0.082, 1.3, 3, [14.0, 24.0, 46.0, 48.0]),
("sheik", 78.0, 0.15, 1.75, 2, [16.0, 21.0, 40.0, 42.0]),
("zelda", 85.0, 0.071, 1.35, 3, [12.0, 21.0, 43.0, 45.0]),
("mariod", 98.0, 0.087, 1.5, 3, [14.0, 25.0, 48.0, 50.0]),
("pichu", 62.0, 0.14, 1.9, 2, [11.0, 19.0, 34.0, 36.0]),
("falco", 82.0, 0.13, 1.8, 2, [15.0, 23.0, 42.0, 44.0]),
("marth", 90.0, 0.075, 1.58, 1, [12.0, 23.0, 45.0, 47.0]),
("lucina", 90.0, 0.075, 1.58, 1, [12.0, 23.0, 45.0, 47.0]),
("younglink", 88.0, 0.096, 1.8, 2, [12.0, 21.0, 44.0, 46.0]),
("ganon", 118.0, 0.108, 1.65, 4, [22.0, 32.0, 56.0, 58.0]),
("mewtwo", 79.0, 0.082, 1.55, 3, [14.0, 24.0, 42.0, 43.0]),
("roy", 95.0, 0.114, 1.8, 3, [14.0, 24.0, 47.0, 49.0]),
("chrom", 95.0, 0.114, 1.8, 3, [14.0, 24.0, 47.0, 49.0]),
("gamewatch", 75.0, 0.08, 1.24, 3, [9.0, 18.0, 39.0, 41.0]),
("metaknight", 80.0, 0.11, 1.66, 2, [13.0, 23.0, 41.0, 43.0]),
("pit", 96.0, 0.081, 1.48, 3, [14.0, 24.0, 48.0, 49.0]),
("pitb", 96.0, 0.081, 1.48, 3, [14.0, 24.0, 48.0, 49.0]),
("szerosuit", 80.0, 0.12, 1.7, 2, [10.0, 21.0, 41.0, 43.0]),
("wario", 107.0, 0.107, 1.61, 3, [16.0, 26.0, 52.0, 54.0]),
("snake", 106.0, 0.08, 1.73, 1, [16.0, 26.0, 52.0, 53.0]),
("ike", 107.0, 0.092, 1.65, 4, [16.0, 26.0, 52.0, 54.0]),
("squirtle", 75.0, 0.128, 1.35, 1, [17.0, 22.0, 39.0, 41.0]),
("ivysaur", 96.0, 0.082, 1.38, 1, [14.0, 24.0, 50.0, 52.0]),
("charizard", 116.0, 0.11, 1.52, 1, [18.0, 28.0, 56.0, 57.0]),
("diddy", 90.0, 0.125, 1.75, 2, [17.0, 25.0, 45.0, 47.0]),
("lucas", 94.0, 0.09, 1.37, 3, [13.0, 23.0, 47.0, 49.0]),
("sonic", 86.0, 0.09, 1.65, 2, [12.0, 22.0, 44.0, 45.0]),
("dedede", 127.0, 0.097, 1.95, 4, [20.0, 30.0, 60.0, 62.0]),
("olimar", 79.0, 0.068, 1.35, 2, [10.0, 20.0, 41.0, 43.0]),
("lucario", 92.0, 0.084, 1.68, 3, [14.0, 24.0, 46.0, 48.0]),
("rob", 106.0, 0.09, 1.6, 3, [16.0, 26.0, 52.0, 53.0]),
("toonlink", 91.0, 0.081, 1.38, 2, [17.0, 26.0, 46.0, 47.0]),
("wolf", 92.0, 0.13, 1.8, 2, [17.0, 27.0, 46.0, 48.0]),
("villager", 92.0, 0.078, 1.32, 1, [13.0, 23.0, 46.0, 48.0]),
("megaman", 102.0, 0.107, 1.8, 3, [15.0, 25.0, 50.0, 52.0]),
("wiifit", 96.0, 0.09, 1.3, 1, [14.0, 24.0, 48.0, 49.0]),
("rosalina", 82.0, 0.062, 1.2, 3, [12.0, 22.0, 42.0, 44.0]),
("littlemac", 87.0, 0.09, 1.95, 1, [12.0, 22.0, 44.0, 46.0]),
("greninja", 88.0, 0.18, 1.85, 2, [17.0, 25.0, 44.0, 46.0]),
("miibrawler", 94.0, 0.192, 1.91, 2, [13.0, 23.0, 47.0, 49.0]),
("miisword", 100.0, 0.106, 1.55, 3, [17.0, 27.0, 49.0, 51.0]),
("miigunner", 104.0, 0.098, 1.45, 3, [18.0, 28.0, 51.0, 52.0]),
("palutena", 91.0, 0.12, 1.55, 3, [17.0, 27.0, 46.0, 47.0]),
("pacman", 95.0, 0.072, 1.35, 1, [14.0, 24.0, 47.0, 49.0]),
("robin", 95.0, 0.089, 1.5, 1, [14.0, 24.0, 47.0, 49.0]),
("shulk", 97.0, 0.098, 1.58, 3, [15.0, 25.0, 48.0, 50.0]),
("bowserjr", 108.0, 0.092, 1.65, 3, [24.0, 34.0, 53.0, 55.0]),
("duckhunt", 86.0, 0.076, 1.65, 1, [12.0, 22.0, 44.0, 45.0]),
("ryu", 103.0, 0.12, 1.6, 1, [15.0, 25.0, 50.0, 52.0]),
("ken", 103.0, 0.12, 1.6, 1, [15.0, 25.0, 50.0, 52.0]),
("cloud", 100.0, 0.098, 1.68, 3, [15.0, 25.0, 49.0, 51.0]),
("corrin", 98.0, 0.092, 1.65, 3, [15.0, 25.0, 48.0, 50.0]),
("bayonetta", 81.0, 0.12, 1.77, 1, [11.0, 21.0, 42.0, 43.0]),
("inkling", 94.0, 0.087, 1.58, 3, [13.0, 23.0, 47.0, 49.0]),
("ridley", 107.0, 0.09, 1.78, 3, [16.0, 26.0, 52.0, 54.0]),
("simon", 107.0, 0.085, 1.85, 3, [16.0, 26.0, 52.0, 54.0]),
("richter", 107.0, 0.085, 1.85, 3, [16.0, 26.0, 52.0, 54.0]),
("krool", 133.0, 0.105, 1.7, 4, [22.0, 32.0, 62.0, 64.0]),
("isabelle", 88.0, 0.07, 1.3, 3, [12.0, 22.0, 44.0, 46.0]),
("incineroar", 116.0, 0.126, 1.76, 3, [18.0, 28.0, 56.0, 57.0]),
("plant", 112.0, 0.14, 1.95, 3, [17.0, 27.0, 54.0, 56.0]),
("joker", 93.0, 0.127, 1.63, 3, [18.0, 28.0, 46.0, 48.0]),
("hero", 101.0, 0.094, 1.57, 3, [19.0, 29.0, 50.0, 51.0]),
("banjo", 106.0, 0.11, 1.76, 1, [16.0, 26.0, 52.0, 53.0]),
("terry", 108.0, 0.09, 1.48, 3, [16.0, 26.0, 52.0, 54.0]),
("byleth", 97.0, 0.089, 1.6, 3, [14.0, 24.0, 48.0, 50.0]),
("minmin", 104.0, 0.11, 1.52, 3, [15.0, 25.0, 51.0, 52.0]),
("steve", 92.0, 0.07, 1.42, 1, [17.0, 27.0, 46.0, 48.0]),
("sephiroth", 79.0, 0.108, 1.84, 3, [17.0, 27.0, 41.0, 43.0]),
("pyra", 98.0, 0.078, 1.62, 3, [16.0, 26.0, 48.0, 50.0]),
("mythra", 92.0, 0.137, 1.87, 2, [15.0, 25.0, 46.0, 48.0]),
("kazuya", 113.0, 0.108, 1.7, 3, [17.0, 27.0, 54.0, 56.0]),
("sora", 85.0, 0.064, 1.44, 3, [15.0, 25.0, 43.0, 45.0])
    ];

    pub fn model_endgf(bd: Body, pct: f32, para: (u32, u32), enders: &[K]) -> bool {
        let w = world();
        let only = |m: K, x: Ctx| if m == K::Nair || enders.contains(&m) { super::tests::reliab(m, x) } else { 0.0 };
        let k = Know { reliab: &only, para: Some(para), ..know() };
        let (b, o) = after_ewgf(bd, pct, para);
        let line = plan_line(&b, &o, &w, &k, 2, &[K::Ewgf]);
        line.len() == 2 && line[0].mv == K::Nair && enders.contains(&line[1].mv) && line[1].value > 0.0
    }
    #[test]
    fn calibrate_ewgf_nair_dgf() {
        let mut err = 0.0f32;
        let mut n = 0;
        for (name, wt, g, fs, esc, site) in SITE_ENDGF.iter().filter(|r| ["mario", "donkey", "fox", "pikachu", "bowser", "purin", "pichu", "marth", "ganon", "sheik", "kirby", "cloud", "kazuya", "olimar", "incineroar"].contains(&r.0)) {
            let bd = body(*wt, *g, *fs, *esc);
            let ok: Vec<f32> = (0..=40).map(|i| i as f32 * 2.0).filter(|p| model_endgf(bd, *p, (23, 26), &[K::Dgf])).collect();
            let ok2: Vec<f32> = (0..=40).map(|i| i as f32 * 2.0).filter(|p| model_endgf(bd, *p, (23, 26), &[K::Dgf, K::Ewgf, K::Utilt1, K::CrouchJab])).collect();
            let lo = ok.first().copied().unwrap_or(-1.0);
            let hi = ok.last().copied().unwrap_or(-1.0);
            let lo2 = ok2.first().copied().unwrap_or(-1.0);
            let hi2 = ok2.last().copied().unwrap_or(-1.0);
            let smax = site[2].max(site[3]);
            println!("{name:12} site {:.0}-{:.0} (régulier {:.0}) | modèle DGF {:.0}-{:.0} ({} points) | avec EWGF/utilt/cjab {:.0}-{:.0}", site[0], smax, site[1], lo, hi, ok.len(), lo2, hi2);
            if lo >= 0.0 { err += (lo - site[1]).abs() + (hi - smax).abs(); n += 1; }
        }
        println!("écart moyen : {:.1} sur {} persos trouvés", if n > 0 { err / n as f32 } else { -1.0 }, n);
    }

    #[test]
    fn bench_combo_searches() {
        let w = world();
        let k = Know { para: Some((23, 26)), ..know() };
        for pct in [25.0f32, 60.0] {
            let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), pct, (23, 26));
            for d in [1u32, 2, 3] {
                let t0 = std::time::Instant::now();
                let _ = best_from(&b, &o, &w, &k, d, &[K::Ewgf]);
                println!("bench après EWGF {pct} % profondeur {d} : {:?}", t0.elapsed());
            }
        }
    }

    #[test]
    fn ewgf_then_nair_as_he_falls() {

        let w = world();
        let facts = crate::brain::matchup::ComboFacts { ewgf_nair_dgf: [14.0, 25.0, 48.0, 50.0], ..crate::brain::matchup::ComboFacts::UNKNOWN };
        let k = Know { para: Some((23, 26)), facts, ..know() };
        let mut found = 0;

        for pct in [35.0f32, 40.0, 45.0] {
            let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), pct, (23, 26));

            let best = best_from(&b, &o, &w, &k, 3, &[K::Ewgf]).expect("une suite");
            println!("après EWGF à {pct} % : {} ({}), bouton {}, contact {}", data::get(best.mv).name, best.ap.name(), best.press, best.hit_frame);
            let Some((c, _)) = best_root_ext(&b, &o, &w, &k, 3, &[K::Ewgf], Some(&[K::Nair])) else { continue };
            println!("      le nair : {} bouton {}, contact {} (valeur {:.0})", c.ap.name(), c.press, c.hit_frame, c.value);
            found += 1;

            let (opath, _) = planner::opp_path(&o, &w);
            let t = c.hit_frame as usize;
            assert!(opath[t].1 < opath[t - 1].1, "nair pendant qu'il retombe");

            let seq = flat(&to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default()).0);
            let j = seq.iter().position(|i| i.jump).expect("saut");

            let free_from = (b.busy as usize).min(j);
            assert!(seq[free_from..j].iter().all(|i| i.stick_x == 0 && !i.attack), "rien avant le saut (pas de marche)");
            assert!(seq[..j].iter().all(|i| !i.attack), "pas de bouton avant le saut");
            let a = seq.iter().position(|i| i.attack).expect("nair");
            assert_eq!(a as u32, c.press, "nair à la frame prévue");
            assert!(seq[a].stick_x.abs() < 30 && seq[a].stick_y.abs() < 30, "nair : stick au neutre {:?}", seq[a]);
            assert!(a as u32 >= j as u32 + ks::JUMP_SQUAT, "en l'air au moment du nair");
        }
        assert!(found >= 2, "le nair à la retombée dans sa fenêtre de % ({} sur 3)", found);
    }
}

#[cfg(test)]
mod v69_diag {
    use super::*;
    use super::route_diag::{after_ewgf, body};
    use super::tests::{know, world};
    #[test]
    fn v69_nair_after_ewgf_by_approach() {
        let w = world();
        let k = Know { para: Some((32, 27)), ..know() };
        for pct in [0.0f32, 20.0, 40.0] {
            let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), pct, (32, 27));
            let (opath, oland) = planner::opp_path(&o, &w);
            let limit = hit_limit(&o, oland).min(HORIZON as u32 - 1).min(b.busy + MAX_PLAN_FRAMES);
            let toward = if o.x >= b.x { 1.0 } else { -1.0 };
            println!("== EWGF à {pct} % : Kazuya libre dans {} f, lui figé {} f, libre dans {} f, limite {}", b.busy, o.frozen, o.actionable_in, limit);
            for t in [30u32, 35, 40, 45, 50, 55] { if (t as usize) < opath.len() { let p = opath[t as usize]; println!("   lui à +{t} : x{:.1} y{:.1}", p.0, p.1); } }
            for ap in approaches(&b, false, &k, true) {
                for dir in [1.0f32, -1.0] {
                    let (path, fp) = bot_path(&b, ap, dir, &w, &k, 0.0);
                    let land = landing_in(&b, &path);
                    let m = data::get(K::Nair);
                    let Some(ctx) = allowed(m, ap, dir, toward, &b) else { continue };
                    let mut br = Vec::new();
                    for (h, tag) in [(&[][..], "sans route"), (&[K::Ewgf][..], "après EWGF")] {
                        if let Some(c) = try_move(&b, &o, &w, &k, m, ap, dir, toward, ctx, fp, &path, &opath, limit, land, h, &mut br) {
                            let (bx, by) = (path[c.hit_frame as usize].0, path[c.hit_frame as usize].1);
                            let falling = c.hit_frame >= 1 && path[c.hit_frame as usize].1 < path[c.hit_frame as usize - 1].1 - 0.05;
                            println!("   {:40} dir {:+} {:10} : contact {} bouton {} valeur {:6.1} | Kazuya y{:.1} {} | lui {:?}", ap.name(), dir, tag, c.hit_frame, c.press, c.value, by, if falling { "descend" } else { "monte" }, c.pred.map(|p| (p[2] as i32, p[3] as i32)));
                            let _ = bx;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod footstool_v73 {
    use super::*;
    use super::route_diag::{after_ewgf, body};
    use super::tests::{know, world};
    fn flat(steps: &[Step]) -> Vec<BotInput> {
        let mut v = Vec::new();
        for s in steps { let (n, i) = match s { Step::Hold(n, i) | Step::Track(n, i) | Step::Aim(n, i, _) | Step::Chase(n, i, _, _) | Step::Under(n, i, _, _, _) => (*n, *i), Step::NairWhen(n, _, _, _) => (*n, BotInput { attack: true, ..BotInput::NEUTRAL }) }; for _ in 0..n { v.push(i); } }
        v
    }
    #[test]
    fn finds_his_head_after_an_ewgf_and_jumps_twice() {
        let w = world();
        let k = Know { para: Some((32, 27)), ..know() };
        let mut found = 0;
        for pct in [40.0f32, 80.0, 120.0] {
            let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), pct, (32, 27));
            let Some(fp) = footstool_search(&b, &o, &w, &k, 0.0) else { println!("{pct} % : pas de footstool"); continue };
            found += 1;
            let t = fp.t;
            let seq = flat(&footstool_steps(&fp, &b));
            println!("{pct} % : {} dir {:+} double saut {:?} saut sur sa tête à {} f", fp.ap.name(), fp.dir, fp.dj_at, t);

            let presses: Vec<usize> = (0..seq.len()).filter(|i| seq[*i].jump && (*i == 0 || !seq[*i - 1].jump)).collect();
            assert!(presses.len() >= 2, "deux sauts : {:?}", presses);
            assert_eq!(*presses.last().unwrap() as u32, t, "le saut sur sa tête part à la frame prévue");
            assert!(seq.iter().all(|i| !i.attack), "pas d'attaque");
        }
        assert!(found >= 2, "footstool trouvé à {} % sur 3", found);
    }
    #[test]
    fn v78_nair_from_the_dash_option_select() {

        let w = world();
        let k = Know { para: Some((32, 27)), ..know() };

        for pct in [20.0f32, 30.0, 40.0] {
            let (mut b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), pct, (32, 27));
            b.busy = 0;
            b.dashing = true;
            b.vx = 1.6;
            b.x = -6.0;
            let mut o = o;
            o.frozen = o.frozen.saturating_sub(26);
            o.actionable_in = o.actionable_in.saturating_sub(26);
            let c = best_root_ext(&b, &o, &w, &k, 1, &[K::Ewgf], Some(&[K::Nair])).map(|x| x.0);
            println!("{pct} % : depuis le dash {:?}", c.map(|x| (x.ap.name(), x.hit_frame, x.value)));

            let (b2, o2) = route_diag::after_ewgf_di(body(98.0, 0.087, 1.5, 3), pct, (32, 27), 1.0);
            let c2 = best_root_ext(&b2, &o2, &w, &k, 2, &[K::Ewgf], Some(&[K::Nair])).map(|x| x.0);
            assert!(c2.map_or(false, |x| x.value > 0.0), "nair au poing, DI vers l'extérieur, à {pct} %");
        }
    }
}

#[cfg(test)]
mod v79_nair_reach {
    use super::*;
    use super::route_diag::{after_ewgf, body};
    use super::tests::{know, world};
    #[test]
    fn nair_still_found_with_the_measured_gap() {

        let w = world();
        let fix = |id: K| if id == K::Nair { -4.0 } else { 0.0 };
        let k = Know { para: Some((32, 27)), reach_fix: &fix, ..know() };
        for pct in [0.0f32, 20.0, 40.0] {
            let (b, o) = after_ewgf(body(98.0, 0.087, 1.5, 3), pct, (32, 27));
            let c = best_root_ext(&b, &o, &w, &k, 1, &[K::Ewgf], Some(&[K::Nair])).map(|x| x.0);
            println!("{pct} % : {:?}", c.map(|x| (x.ap.name(), x.hit_frame, x.value, x.pred)));
            assert!(c.map_or(false, |x| x.value > 0.0), "nair à {pct} %");
        }
    }
}

#[cfg(test)]
mod v97_ewgf_low {
    use super::*;
    use super::route_diag::{after_ewgf_di, body};
    use super::tests::{know, world};
    #[test]
    fn ewgf_at_low_percent_goes_into_the_crouch_jab() {

        let w = world();
        let k = Know { para: Some((32, 27)), inf_min: 10.0, cj_link: 0.95, cdc_rel: 0.95, ..know() };
        for pct in [0.0f32, 5.0, 10.0] {
            for di in [-1.0f32, 0.0, 1.0] {
                let (b, o) = after_ewgf_di(body(108.0, 0.1, 1.6, 3), pct, (32, 27), di);
                let c = best_root_ext(&b, &o, &w, &k, 3, &[K::Ewgf], None).map(|x| x.0);
                println!("{pct} % DI {di} : {:?}", c.map(|c| (data::get(c.mv).name, c.ap.name(), c.hit_frame, c.value as i32)));
                assert_eq!(c.map(|c| c.mv), Some(K::CrouchJab), "EWGF à {pct} %, DI {di}");
            }
        }
    }
}

#[cfg(test)]
mod v353_low_ewgf {
    use super::*;
    use super::route_diag::{after_ewgf_di, body};
    use super::tests::{know, world};

    fn mid(o: &OppState, w: &World, e: u32) -> OppState {
        let f = o.frozen;
        let (path, _) = planner::opp_path(o, w);
        let o0 = OppState { frozen: 0, actionable_in: o.actionable_in - f, ..*o };
        let n = e - f;
        let (vx, vy, grav, cap) = planner::flight_after(&o0, n);
        let rate = planner::rate_at(&o0, n);
        OppState { x: path[e as usize].0, y: path[e as usize].1, vx, vy, grav, cap, rate, rate_t: o0.rate_t.saturating_sub(n), actionable_in: o.actionable_in.saturating_sub(e), frozen: 0, ..*o }
    }
    #[test]
    fn crouch_jab_after_a_low_ewgf_is_only_launched_at_short_range_in_time() {

        let w = world();
        let k = Know { para: Some((32, 27)), inf_min: 10.0, cj_link: 0.95, cdc_rel: 0.95, ..know() };
        for pct in [0.0f32, 10.0] {
            let (b0, mut o) = after_ewgf_di(body(108.0, 0.09, 1.48, 3), pct, (32, 27), 0.0);
            o.x = 11.0;
            let mut found = 0;
            for e in [31u32, 37, 43, 49, 52, 55, 58] {
                let om = mid(&o, &w, e);
                let mut b = b0;
                b.busy = b0.busy.saturating_sub(e);
                let cj = best_root_ext(&b, &om, &w, &k, 1, &[K::Ewgf], Some(&[K::CrouchJab])).map(|x| x.0).filter(|c| c.value > 0.0);
                println!("{pct} % e={e} : {}", cj.map_or("aucun".to_string(), |c| format!("{} attente {} contact {} écart {:.1}", c.ap.name(), c.wait, c.hit_frame, c.gap)));
                if let Some(c) = cj { assert!(c.hit_frame <= 16, "crouch jab prévu {} frames à l'avance", c.hit_frame); found += 1; }
                else { assert!(e < 49 || e > 58 || found > 0 || e < 55, "fenêtre du crouch jab"); }
            }
            assert!(found >= 2, "EWGF à {pct} % : le crouch jab est trouvé dans sa fenêtre ({found})");
        }
    }
}

#[cfg(test)]
mod v366 {

    use super::*;
    use super::tests::{world, kaz, know, opp};
    #[test]
    fn the_dash_attack_never_reads_as_forward_neutral_forward() {

        let b = kaz(0.0);
        let c = KCand { ap: Ap::Dash, dir: 1.0, mv: K::DashAttack, facing: 1.0, wait: 9, press: 9, hit_frame: 23, value: 1.0, kills: false, ctx: Ctx::Stand, aux: 0, land: 0, ff: 0, end: 50, gap: 0.0, pred: None };
        let (steps, press) = to_steps(&c, &b, &|_, _| 0, &|_| 0, &Halt::default());
        let frames: Vec<BotInput> = steps.iter().flat_map(|s| match s { Step::Hold(n, i) | Step::Track(n, i) | Step::Aim(n, i, _) | Step::Chase(n, i, _, _) | Step::Under(n, i, _, _, _) => vec![*i; *n as usize], Step::NairWhen(n, _, _, _) => vec![BotInput { attack: true, ..BotInput::NEUTRAL }; *n as usize] }).collect();
        let xs: Vec<i8> = frames[..=press as usize].iter().map(|i| i.stick_x).collect();
        println!("stick x du dash jusqu'au bouton : {:?}", xs);
        assert!(frames[press as usize].attack, "le bouton A à la frame prévue");
        assert!(xs.iter().all(|x| *x >= 64), "jamais sous le seuil « avant » (64) avant le bouton : {:?}", xs);
        assert_eq!(xs[xs.len() - 1], xs[xs.len() - 2], "le stick ne bouge pas à la frame du bouton");
    }
    #[test]
    fn up_b_kills_after_an_ewgf_at_the_ledge() {

        let (w, k) = (world(), know());
        let mut b = kaz(-56.0); b.facing = -1.0; b.busy = 2;
        let mut found = 0;
        for (ox, oy, vy) in [(-73.0f32, 35.0f32, 1.5f32), (-72.0, 38.0, 0.8), (-74.0, 34.0, 1.5), (-71.0, 30.0, 2.0)] {
            let mut o = opp(ox, oy, 155.0, 50); o.in_move = false; o.vx = -0.3; o.vy = vy;
            let only = [K::WingsAir];
            let c = best_where(&b, &o, &w, &k, &[K::Ewgf], Some(&only[..]), &|x: &KCand| x.kills && !matches!(x.ap, Ap::ShortHop | Ap::DashJump(_)));
            match c {
                Some(c) => { found += 1; println!("lui à x{ox} y{oy} (bord à -70) : {} ({}), contact dans {} f, prévu {:?}", data::get(c.mv).name, c.ap.name(), c.hit_frame, c.pred); }
                None => println!("lui à x{ox} y{oy} (bord à -70) : aucun up B trouvé"),
            }
        }
        assert!(found >= 3, "saut > up B qui tue trouvé au rebord ({found} sur 4)");
    }
}
