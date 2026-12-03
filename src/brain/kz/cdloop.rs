
use super::cmd::{self, Cmd, Ctx as ICtx};
use super::{EarlyKind, KzBrain};
use crate::brain::phases::{Ctx, Plan};
use crate::input::BotInput;
use serde::{Deserialize, Serialize};
use smash::lib::lua_const::*;

pub const AT_DASH: u32 = 5;

pub const AT_BACK: u32 = 5;

pub const AT_CROUCH: u32 = 5;

pub const CMD_WAIT: u64 = 3;

pub const NEUTRAL_MAX: u32 = 4;

pub const DIR_MAX: u32 = 5;

pub const REENTER_MAX: u32 = 10;

pub const BACK_FRONT_MIN: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {

    Cmd,

    Ride,

    Neutral(u32),

    Dir(u32),

    Reenter(u32),

    Open,
}

#[derive(Clone, Copy, Debug)]
pub struct Run {

    pub kind: EarlyKind,

    pub send: EarlyKind,

    pub fwd: f32,
    pub started: u64,

    pub last: u64,
    pub seq: [BotInput; 6],
    pub len: u8,

    pub at: u32,
    pub nn: u32,
    pub phase: Phase,
    pub why: &'static str,

    pub retries: u8,

    pub slow: bool,

    pub pred: Option<u64>,

    pub cx: u8,
    pub pre_n: u32,

    pub old_cd: bool,

    pub chained: u8,

    pub last_f: u32,

    pub seen_new: bool,

    pub old_wait: bool,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct Stats {
    pub ok: [u32; 4],
    pub fail: [u32; 4],

    pub no_start: u32,

    pub resent: u32,

    pub swapped: u32,

    #[serde(default)]
    pub fast: [u32; 2],

    #[serde(default)]
    pub seen: [[u8; 2]; 4],

    #[serde(default)]
    pub on_time: u32,
    #[serde(default)]
    pub late: u32,
    #[serde(default)]
    pub late_frames: u32,
}

pub const PRED_STREAK: u8 = 2;
pub const KIND_NAMES: [&str; 4] = ["dash", "backdash", "accroupi", "relance"];
pub fn kind_slot(k: EarlyKind) -> usize { match k { EarlyKind::Dash => 0, EarlyKind::Back => 1, EarlyKind::Crouch | EarlyKind::Stand => 2 } }
impl Stats {
    pub fn rate(&self, slot: usize) -> f32 { (self.ok[slot] as f32 + 1.0) / ((self.ok[slot] + self.fail[slot]) as f32 + 1.0) }

    pub fn fast_ok(&self) -> bool {
        let (ok, ko) = (self.fast[0], self.fast[1]);
        !(ko >= 3 && ok == 0) && !(ok + ko >= 10 && ko * 5 > ok + ko)
    }
    pub fn summary(&self) -> String {
        let part = |i: usize| format!("{} {}/{}", KIND_NAMES[i], self.ok[i], self.ok[i] + self.fail[i]);
        format!("CDC en boucle fermée : {}, {}, {}, {} (rapide {}/{}) | crouch dash pas parti {} | inputs renvoyés {} | backdash changé en dash {} | direction lue à la frame voulue {} fois, en retard {} fois ({} frames en tout)",
                part(0), part(1), part(2), part(3), self.fast[0], self.fast[0] + self.fast[1], self.no_start, self.resent, self.swapped, self.on_time, self.late, self.late_frames)
    }
}

const DF: BotInput = BotInput { stick_x: 90, stick_y: -90, ..BotInput::NEUTRAL };
const DOWN: BotInput = BotInput { stick_x: 0, stick_y: -127, ..BotInput::NEUTRAL };
fn flip(i: BotInput, fwd: f32) -> BotInput {
    let mut i = i;
    if fwd < 0.0 { i.stick_x = i.stick_x.saturating_neg(); i.cstick_x = i.cstick_x.saturating_neg(); }
    i
}

fn dir_input(k: EarlyKind) -> BotInput {
    match k {
        EarlyKind::Dash => BotInput::stick(1.0, 0.0),
        EarlyKind::Back => BotInput::stick(-1.0, 0.0),
        EarlyKind::Crouch | EarlyKind::Stand => BotInput::stick(-0.71, -0.71),
    }
}

fn legacy_slot(k: EarlyKind, at: u32) -> (usize, usize) {
    let fi = super::EARLY_AT.iter().position(|a| *a >= at).unwrap_or(super::EARLY_FRAMES - 1);
    match k { EarlyKind::Dash => (4, fi), EarlyKind::Back => (6, fi), EarlyKind::Crouch | EarlyKind::Stand => (1, fi) }
}
fn default_at(k: EarlyKind) -> (u32, u32) {
    match k { EarlyKind::Dash => (AT_DASH, 1), EarlyKind::Back => (AT_BACK, 1), EarlyKind::Crouch | EarlyKind::Stand => (AT_CROUCH, 2) }
}

fn is_squat(s: i32) -> bool {
    [*FIGHTER_STATUS_KIND_SQUAT, *FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_STATUS_KIND_SQUAT_F, *FIGHTER_STATUS_KIND_SQUAT_B,
     *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO].contains(&s)
}
fn is_dash(s: i32) -> bool { [*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN].contains(&s) }

pub fn allowed(kind: EarlyKind) -> bool { kind != EarlyKind::Stand }

pub fn start(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, kind: EarlyKind, fwd: f32, why: &'static str) -> Option<BotInput> {
    if !allowed(kind) || kz.cd_run.is_some() { return None; }

    let me = &c.now.me;
    let room = if fwd > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
    if room < CD_ROOM { return None; }

    if me.grounded && is_squat(me.status) && me.facing * fwd < 0.0 { return None; }
    let x = kz.ctx.filter(|x| *x != ICtx::Step)?;
    if kz.cmd.cmd_reliability(Cmd::Cd, x) < 0.3 { return None; }
    let (seq, start) = cmd::cd_frames(kz.cmd.variant(Cmd::Cd, x), x)?;
    if seq.is_empty() || seq.len() > 6 { return None; }
    let frame = c.now.frame_count;
    let mut arr = [BotInput::NEUTRAL; 6];
    for (k, i) in seq.iter().enumerate() { arr[k] = flip(*i, fwd); }
    let (at, nn) = default_at(kind);
    kz.cmd.expect_cmd(Cmd::Cd, frame + start as u64, c.now.me.status, x);
    let cx = x as usize;
    let [d, streak] = kz.cd_loop.seen[cx];

    let pred = (streak >= PRED_STREAK && c.now.me.can_act && kz.lat.measured()).then_some(d as u64);

    let lat = kz.latency();
    let armed = seq.first().map_or(false, |i| cmd::Reader623::dir(i.stick_x as i32, i.stick_y).0) && me.facing * fwd > 0.0 && kz.reader.armed(me.facing, frame).is_some();
    let (len, pred, phase) = if lat >= 5 && kz.lat.measured() && c.now.me.can_act {
        let fire = if armed { 0 } else { seq.len() - 1 };
        (if armed { 1 } else { seq.len() }, Some((fire as u32 + lat) as u64), Phase::Open)
    } else { (seq.len(), pred, Phase::Cmd) };
    kz.cd_run = Some(Run { kind, send: kind, fwd, started: frame, last: frame.saturating_sub(1), seq: arr, len: len as u8, at, nn, phase, why, retries: 0, slow: false,
                           pred, cx: cx as u8, pre_n: 0, old_cd: false, chained: 0, last_f: 0, seen_new: false, old_wait: false });
    kz.cancel_trace = Some(legacy_slot(kind, at));
    announce(c, kz, why, kind);
    take_over(kz, plan);
    step(c, kz, plan)
}

pub fn start_in_cd(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, kind: EarlyKind, at_min: u32, why: &'static str) -> Option<BotInput> {
    if !allowed(kind) || kz.cd_run.is_some() || c.now.me.status != *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP { return None; }
    let frame = c.now.frame_count;
    let (at, nn) = default_at(kind);
    let fwd = c.now.me.facing;
    kz.cd_run = Some(Run { kind, send: kind, fwd, started: frame, last: frame.saturating_sub(1), seq: [BotInput::NEUTRAL; 6], len: 0, at: at.max(at_min), nn, phase: Phase::Ride, why, retries: 0, slow: false, pred: None, cx: 3, pre_n: 0, old_cd: false, chained: 0, last_f: 0, seen_new: false, old_wait: false });
    kz.cancel_trace = Some(legacy_slot(kind, at.max(at_min)));
    announce(c, kz, why, kind);
    take_over(kz, plan);
    step(c, kz, plan)
}

pub fn start_reentry(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, why: &'static str) -> Option<BotInput> {
    if kz.cd_run.is_some() || c.now.me.status != *FIGHTER_STATUS_KIND_DASH { return None; }
    let frame = c.now.frame_count;
    let fwd = c.now.me.facing;
    kz.cd_run = Some(Run { kind: EarlyKind::Dash, send: EarlyKind::Dash, fwd, started: frame, last: frame.saturating_sub(1), seq: [BotInput::NEUTRAL; 6], len: 0, at: 0, nn: 0,
                           phase: Phase::Reenter(0), why, retries: 0, slow: !kz.cd_loop.fast_ok(), pred: None, cx: 3, pre_n: 0, old_cd: false, chained: 0, last_f: 0, seen_new: false, old_wait: false });
    announce(c, kz, why, EarlyKind::Dash);
    take_over(kz, plan);
    step(c, kz, plan)
}

fn announce(c: &Ctx, kz: &mut KzBrain, why: &'static str, kind: EarlyKind) {
    if kz.last_reason != Some(why) {
        crate::log!("[kazuyabot] f{} {} (crouch dash -> {}, piloté par le jeu) (distance {:.0})", c.now.frame_count, why, KIND_NAMES[kind_slot(kind)], c.now.distance_x());
        kz.last_reason = Some(why);
    }
}

fn take_over(kz: &mut KzBrain, plan: &mut Plan) {
    *plan = Plan::Idle;
    kz.commit = None;
    kz.gate = None;
    kz.early_watch = None;
    kz.rescue_cancel = None;
    kz.cd_watch = None;
    kz.wave_watch = None;
    kz.motion_lock = 0;
}

fn finish(kz: &mut KzBrain) { kz.cd_run = None; kz.cancel_trace = None; }

fn fail(c: &Ctx, kz: &mut KzBrain, r: &Run, slot: usize, what: &str) {
    let p = &c.now.me;
    kz.cd_loop.fail[slot] += 1;
    kz.cd_fail_frame = c.now.frame_count;
    if kz.cd_loop_logged < 60 {
        kz.cd_loop_logged += 1;
        crate::log!("[kazuyabot] f{} CDC RATÉ ({} -> {}) : {} | Kazuya : {} (frame {} du crouch dash, drapeau neutre {}) | stick lu par le jeu ({:.1}, {:.1}) | lui à x{:+.0} | {} | trace :{}",
                    c.now.frame_count, r.why, KIND_NAMES[slot], what, cmd::status_name(p.status), kz.step_frame, if kz.flags.step_neutral { "oui" } else { "non" },
                    p.stick_x, p.stick_y, (c.now.opponent.pos_x - p.pos_x) * p.facing, kz.cd_loop.summary(), kz.cd_trace_last);
    }
}

pub fn step(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let mut r = kz.cd_run?;
    let p = &c.now.me;
    let frame = c.now.frame_count;

    if r.last + 1 != frame { finish(kz); return None; }

    if p.in_hitstun() || p.is_held() || !p.grounded || p.at_ledge { finish(kz); return None; }
    let in_cd = p.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
    let f = kz.step_frame;

    let lat = kz.latency();
    let out: BotInput;

    if r.phase == Phase::Cmd {
        let k = frame.saturating_sub(r.started);

        let mut in_cd = in_cd;
        if r.old_cd {
            let prev_f = r.last_f;
            r.last_f = f;
            if in_cd && k >= 1 && f < prev_f {

                r.old_cd = false;
            } else if in_cd {
                if k > lat as u64 + 4 {
                    fail(c, kz, &r, kind_slot(r.send), "CDC enchaîné : l'annulation du précédent n'a pas été lue");
                    finish(kz);
                    return None;
                }
                in_cd = false;
            } else {
                r.old_cd = false;
                if !verdict(c, kz, &r) { finish(kz); return None; }
            }
        }
        if in_cd {

            let cx = (r.cx as usize).min(3);
            let [d, n] = kz.cd_loop.seen[cx];
            let kk = k.min(250) as u8;
            kz.cd_loop.seen[cx] = if d == kk { [d, n.saturating_add(1)] } else { [kk, 1] };

            if r.pre_n > 0 && r.pred != Some(k) { r.pre_n = 0; }
            r.phase = if r.pre_n > 0 { Phase::Neutral(r.pre_n) } else { Phase::Ride };
        }
        else if k < r.len as u64 { return emit(kz, r, plan, frame, r.seq[k as usize]); }
        else if let Some(d) = r.pred.filter(|_| k <= r.len as u64 + CMD_WAIT + lat as u64) {

            let read = k as i64 - d as i64 + 1 + lat as i64;
            if read >= 2 && read + r.nn as i64 >= r.at as i64 && k < d + 2 {
                r.pre_n += 1;
                return emit(kz, r, plan, frame, BotInput::NEUTRAL);
            }
            if k >= d + 2 { r.pred = None; }
            return emit(kz, r, plan, frame, if r.pre_n > 0 { BotInput::NEUTRAL } else { flip(DF, r.fwd) });
        }
        else if k < r.len as u64 + CMD_WAIT + lat as u64 {

            return emit(kz, r, plan, frame, flip(DF, r.fwd));
        } else {
            kz.cd_loop.no_start += 1;
            if kz.cd_loop_logged < 60 {
                kz.cd_loop_logged += 1;
                crate::log!("[kazuyabot] f{} CDC abandonné ({}) : le crouch dash n'est pas parti {} frames après sa commande (Kazuya : {}) : aucune annulation envoyée",
                            frame, r.why, CMD_WAIT + lat as u64, cmd::status_name(p.status));
            }
            finish(kz);
            return None;
        }
    }
    if r.phase == Phase::Open {
        let k = frame.saturating_sub(r.started);
        let d = r.pred.unwrap_or(0);

        if r.old_wait {
            if in_cd { r.old_wait = false; r.last_f = f; }
            else if k > lat as u64 + 4 {
                kz.cd_loop.no_start += 1;
                if kz.cd_loop_logged < 60 {
                    kz.cd_loop_logged += 1;
                    crate::log!("[kazuyabot] f{} CDC enchaîné abandonné ({}) : le crouch dash précédent n'est pas parti à la frame calculée (Kazuya : {})", frame, r.why, cmd::status_name(p.status));
                }
                finish(kz);
                return None;
            }
        }

        else if r.old_cd {
            let prev_f = r.last_f;
            r.last_f = f;
            if in_cd && f < prev_f { r.old_cd = false; }
            else if in_cd {
                if k > lat as u64 + 4 {
                    fail(c, kz, &r, kind_slot(r.send), "CDC enchaîné : l'annulation du précédent n'a pas été lue");
                    finish(kz);
                    return None;
                }
            } else {
                r.old_cd = false;
                if !verdict(c, kz, &r) { finish(kz); return None; }
            }
        }
        let new_cd = in_cd && !r.old_cd;
        if new_cd { r.seen_new = true; r.fwd = p.facing; }
        if r.seen_new && !in_cd {

            verdict(c, kz, &r);
            finish(kz);
            return None;
        }

        let read = k as i64 + lat as i64 - d as i64 + 1;

        let lo = 2i64.max(r.at as i64 - r.nn as i64 - if lat >= 5 && !r.old_cd && r.chained == 0 { 1 } else { 0 });
        let at = r.at as i64;
        if !r.seen_new && read > (at + 1 + 2).max(lat as i64 + 2) {

            let give_up = r.chained == 0 || k > r.len as u64 + CMD_WAIT + lat as u64 + 4;
            if give_up && !in_cd {
                kz.cd_loop.no_start += 1;
                if r.chained == 0 && kz.cd_loop_logged < 60 {
                    kz.cd_loop_logged += 1;
                    crate::log!("[kazuyabot] f{} CDC abandonné ({}) : le crouch dash n'est pas parti à la frame calculée (Kazuya : {})", frame, r.why, cmd::status_name(p.status));
                }
                finish(kz);
                return None;
            }
            r.phase = Phase::Cmd;
            r.pred = None;
            r.pre_n = 0;
            r.started = frame.saturating_sub(r.len as u64);
            return emit(kz, r, plan, frame, flip(DF, r.fwd));
        }

        if read >= at + 1 && !r.seen_new && !r.old_cd && lat >= 5 && r.retries == 0 && matches!(r.send, EarlyKind::Crouch) && chain_ok(c, kz, &r, lat) {
            if let Some(mut next) = chained_run(c, kz, &r) {
                next.old_wait = true;
                next.fwd = r.fwd;
                for (k2, i) in next.seq.iter_mut().enumerate() { if k2 < next.len as usize { *i = flip(flip(*i, c.now.me.facing), r.fwd); } }
                let fire = next.len.saturating_sub(1) as u64;
                next.pred = Some(fire + lat as u64);
                next.phase = Phase::Open;
                kz.cd_run = Some(next);
                if kz.cd_loop_logged < 40 {
                    kz.cd_loop_logged += 1;
                    crate::log!("[kazuyabot] f{} CDC enchaîné n°{} sans attendre l'image (délai des inputs {} f)", frame, next.chained, lat);
                }
                return step(c, kz, plan);
            }
        }
        if read >= at + 1 && r.seen_new {

            if chain_ok(c, kz, &r, lat) {
                if let Some(next) = chained_run(c, kz, &r) {
                    kz.cd_run = Some(next);
                    return step(c, kz, plan);
                }
            }
            r.phase = Phase::Dir(2);
            return emit(kz, r, plan, frame, flip(dir_input(r.send), r.fwd));
        }
        let out = if (k as usize) < r.len as usize { r.seq[k as usize] }
            else if read < lo { flip(DF, r.fwd) }
            else if read < at { BotInput::NEUTRAL }
            else { flip(dir_input(r.send), r.fwd) };
        return emit(kz, r, plan, frame, out);
    }
    match r.phase {
        Phase::Open => unreachable!(),
        Phase::Cmd => unreachable!(),
        Phase::Ride => {
            if !in_cd { finish(kz); return None; }

            r.fwd = p.facing;
            if kz.flags.step_neutral {

                if f + lat >= r.at { out = send_dir(c, kz, &mut r); r.phase = Phase::Dir(1); }
                else { out = BotInput::NEUTRAL; }
            } else if f + r.nn + lat >= r.at {
                out = BotInput::NEUTRAL;
                r.phase = Phase::Neutral(1);
            } else {
                out = flip(DF, r.fwd);
            }
        }
        Phase::Neutral(n) => {
            if !in_cd { let slot = kind_slot(r.kind); fail(c, kz, &r, slot, "le crouch dash a fini avant l'annulation"); finish(kz); return None; }

            let timed = r.retries == 0 && n >= r.nn && f + lat >= r.at;
            if timed || (kz.flags.step_neutral && n >= r.nn && f + 1 >= r.at) {
                out = send_dir(c, kz, &mut r);
                r.phase = Phase::Dir(1);
            } else if n >= r.nn + NEUTRAL_MAX + lat {
                let slot = kind_slot(r.kind);
                fail(c, kz, &r, slot, "le jeu n'a jamais lu le neutre");
                finish(kz);
                return None;
            } else {
                if n >= r.nn && !kz.flags.step_neutral && n == r.nn { kz.cd_loop.resent += 1; }
                out = BotInput::NEUTRAL;
                r.phase = Phase::Neutral(n + 1);
            }
        }
        Phase::Dir(n) => {
            if !in_cd {
                verdict(c, kz, &r);
                finish(kz);
                return None;
            }

            if n == 2 && r.retries == 0 && matches!(r.send, EarlyKind::Crouch) && chain_ok(c, kz, &r, lat) {
                if let Some(next) = chained_run(c, kz, &r) {
                    kz.cd_run = Some(next);
                    if r.chained == 0 || kz.cd_loop_logged < 40 {
                        if r.chained == 0 { kz.cd_loop_logged += 1; }
                        crate::log!("[kazuyabot] f{} CDC enchaîné n°{} (délai des inputs {} f : commande envoyée pendant l'annulation)", frame, next.chained, lat);
                    }
                    return step(c, kz, plan);
                }
            }
            if n >= DIR_MAX + 2 * lat {
                let slot = kind_slot(r.send);
                fail(c, kz, &r, slot, "la direction n'a rien donné (il glisse)");
                finish(kz);
                return None;
            }

            if n >= lat + 1 && !kz.flags.step_neutral {
                r.retries += 1;
                kz.cd_loop.resent += 1;
                r.phase = Phase::Neutral(0);
                return emit(kz, r, plan, frame, BotInput::NEUTRAL);
            }
            out = match r.send {

                EarlyKind::Crouch | EarlyKind::Stand => {
                    if n < 3 + lat { flip(dir_input(EarlyKind::Crouch), r.fwd) } else { DOWN }
                }

                _ => {
                    let period = lat + 3;
                    if n % period == period - 1 { r.retries += 1; kz.cd_loop.resent += 1; BotInput::NEUTRAL } else { send_dir(c, kz, &mut r) }
                }
            };
            r.phase = Phase::Dir(n + 1);
        }
        Phase::Reenter(n) => {
            if in_cd {
                kz.cd_loop.ok[3] += 1;
                kz.wave.record(0, true);

                if !r.slow { if n <= 4 + lat { kz.cd_loop.fast[0] += 1; } else { kz.cd_loop.fast[1] += 1; } }
                finish(kz);
                return None;
            }
            if !is_dash(p.status) || n >= REENTER_MAX + lat {
                if !r.slow {

                    kz.cd_loop.fast[1] += 1;
                    if kz.cd_loop_logged < 60 {
                        kz.cd_loop_logged += 1;
                        crate::log!("[kazuyabot] f{} relance rapide du wavedash refusée par le jeu ({}/{} réussies) : {}", frame, kz.cd_loop.fast[0], kz.cd_loop.fast[0] + kz.cd_loop.fast[1],
                                    if kz.cd_loop.fast_ok() { "nouvel essai au prochain dash" } else { "abandonnée, la façon prouvée (avant, bas, bas-avant) seulement" });
                    }
                } else {
                    kz.wave.record(0, false);
                    fail(c, kz, &r, 3, "le crouch dash n'est pas reparti du dash");
                }
                finish(kz);
                return None;
            }
            let fwd = flip(BotInput::stick(1.0, 0.0), r.fwd);
            out = if r.slow {

                match n { 0 | 1 => fwd, 2 => DOWN, _ => flip(DF, r.fwd) }
            } else {

                let k = n.saturating_sub(lat);
                match (n, k) {
                    (0, _) => DOWN,
                    (_, 0..=3) => flip(DF, r.fwd),
                    (_, 4) => { kz.cd_loop.resent += 1; fwd }
                    (_, 5) => fwd,
                    (_, 6) => DOWN,
                    _ => flip(DF, r.fwd),
                }
            };
            r.phase = Phase::Reenter(n + 1);
        }
    }
    emit(kz, r, plan, frame, out)
}

fn emit(kz: &mut KzBrain, mut r: Run, plan: &mut Plan, frame: u64, i: BotInput) -> Option<BotInput> {
    r.last = frame;
    kz.cd_run = Some(r);

    if !matches!(plan, Plan::Idle) { *plan = Plan::Idle; }
    kz.commit = None;
    Some(i)
}

fn send_dir(c: &Ctx, kz: &mut KzBrain, r: &mut Run) -> BotInput {
    let p = &c.now.me;
    if r.send == EarlyKind::Back {
        let front = (c.now.opponent.pos_x - p.pos_x) * p.facing;
        let game_side_ok = kz.cmd_lr == 0.0 || kz.cmd_lr.signum() == p.facing.signum();
        if front < BACK_FRONT_MIN || !game_side_ok || !c.now.opponent.valid {
            r.send = EarlyKind::Dash;
            kz.cd_loop.swapped += 1;
        }
    }
    flip(dir_input(r.send), p.facing)
}

fn verdict(c: &Ctx, kz: &mut KzBrain, r: &Run) -> bool {
    let p = &c.now.me;
    let s = p.status;
    let frame = c.now.frame_count;
    let slot = kind_slot(r.send);
    let ok = match r.send {
        EarlyKind::Dash => is_dash(s),
        EarlyKind::Back => s == *FIGHTER_DEMON_STATUS_KIND_DASH_BACK,
        EarlyKind::Crouch | EarlyKind::Stand => is_squat(s),
    };
    let (m, fi) = legacy_slot(r.send, r.at);
    let turned = [*FIGHTER_STATUS_KIND_TURN, *FIGHTER_STATUS_KIND_TURN_DASH, *FIGHTER_DEMON_STATUS_KIND_TURN_AUTO].contains(&s);
    if ok {
        kz.cd_loop.ok[slot] += 1;

        let read = kz.step_frame_last;

        let want = r.at.max(2u32.max(1 + kz.latency()) + r.nn);
        if read <= want { kz.cd_loop.on_time += 1; } else { kz.cd_loop.late += 1; kz.cd_loop.late_frames += read - want; }
        kz.early.record(m, fi, Some(r.send), false, r.send, s, frame);
        let n = kz.cd_loop.ok[slot];
        if n <= 3 || n % 25 == 0 {
            crate::log!("[kazuyabot] f{} CDC réussi ({} -> {}) à la frame {} du crouch dash{} | {}", frame, r.why, KIND_NAMES[slot], kz.step_frame_last + 1,
                        if r.retries > 0 { format!(", direction renvoyée {} fois", r.retries) } else { String::new() }, kz.cd_loop.summary());
        }
    } else {
        let got = if is_dash(s) { Some(EarlyKind::Dash) } else if s == *FIGHTER_DEMON_STATUS_KIND_DASH_BACK { Some(EarlyKind::Back) } else if is_squat(s) { Some(EarlyKind::Crouch) } else { None };
        kz.early.record(m, fi, got, turned, r.send, s, frame);
        fail(c, kz, r, slot, if turned { "demi-tour (il ne regardait plus l'adversaire)" } else { "un autre statut est sorti" });
    }
    ok
}

pub const CHAIN_LAT: u32 = 2;

pub const CHAIN_MAX: u8 = 8;

fn chain_ok(c: &Ctx, kz: &KzBrain, r: &Run, lat: u32) -> bool {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let fwd = me.facing;
    let room = if fwd > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
    let behind = if fwd > 0.0 { me.pos_x - c.stage.edge_left } else { c.stage.edge_right - me.pos_x };
    kz.lat.measured() && lat >= CHAIN_LAT && r.chained < CHAIN_MAX && room >= CD_ROOM + 8.0 && behind > 18.0

        && o.valid && !o.in_hitstun()
        && (if lat >= 3 { (!o.grounded || o.lag_left == 0) && c.now.distance_x() >= 16.0 } else { o.grounded && o.lag_left == 0 && c.now.distance_x() >= 26.0 })
        && (o.pos_x - me.pos_x) * fwd > 0.0
        && kz.cmd.cmd_reliability(Cmd::Cd, ICtx::Crouch) >= 0.5

        && (c.now.frame_count.wrapping_mul(2654435761) >> 11) % 8 != 0
}

fn chained_run(c: &Ctx, kz: &KzBrain, r: &Run) -> Option<Run> {
    let x = ICtx::Crouch;
    let (seq, _) = cmd::cd_frames(kz.cmd.variant(Cmd::Cd, x), x)?;
    if seq.is_empty() || seq.len() > 6 { return None; }
    let fwd = c.now.me.facing;
    let mut arr = [BotInput::NEUTRAL; 6];
    for (k, i) in seq.iter().enumerate() { arr[k] = flip(*i, fwd); }
    let (at, nn) = default_at(EarlyKind::Crouch);
    let cx = x as usize;
    let [d, streak] = kz.cd_loop.seen[cx];

    let pred = (streak >= PRED_STREAK && kz.lat.measured()).then_some(d as u64);
    let frame = c.now.frame_count;
    Some(Run { kind: EarlyKind::Crouch, send: EarlyKind::Crouch, fwd, started: frame, last: frame.saturating_sub(1), seq: arr, len: seq.len() as u8, at, nn,
               phase: if pred.is_some() { Phase::Open } else { Phase::Cmd }, why: r.why, retries: 0, slow: false, pred, cx: cx as u8, pre_n: 0, old_cd: true, chained: r.chained + 1, last_f: kz.step_frame, seen_new: false, old_wait: false })
}

pub fn wave_ok(kz: &KzBrain, need: f32, room: f32) -> bool {
    need > WAVE_MIN_NEED && room > WAVE_MIN_ROOM && kz.wave.usable() && kz.cd_loop.rate(0) >= 0.5 && kz.cd_loop.rate(3) >= 0.5
}

pub const WAVE_MIN_NEED: f32 = 12.0;

pub const CD_ROOM: f32 = 22.0;

pub const WAVE_MIN_ROOM: f32 = 30.0;
