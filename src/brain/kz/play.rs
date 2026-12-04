
use crate::brain::phases::Step;
use crate::brain::kz::cmd::{self, Cmd, Ctx as ICtx};
use crate::brain::kz::data::{self, stats as ks, K};
use crate::brain::kz::plan::{self, Ap, KBot, KCand, Know};
use crate::brain::kz::{cdloop, CdWatch, Commit, EarlyKind, EarlyWatch, KzBrain, RefWatch, Want, Watch};
use crate::brain::opponent_model::OpponentModel;
use crate::brain::phases::{self, Ctx, Plan};
use crate::brain::planner::OppState;
use crate::brain::projectiles::{self, Proj};
use crate::brain::rng::Rng;
use crate::brain::selfmix::SelfModel;
use crate::game_state::{FighterSnapshot, Frame, Phase};
use crate::input::BotInput;
use smash::lib::lua_const::*;

fn n() -> BotInput { BotInput::neutral() }
fn st(x: f32, y: f32) -> BotInput { BotInput::stick(x, y) }

fn toward(c: &Ctx) -> f32 { let d = c.now.opponent.pos_x - c.now.me.pos_x; if d.abs() < 1.0 { c.now.me.facing } else { d.signum() } }

fn cmd_fwd(c: &Ctx, kz: &KzBrain) -> f32 { if kz.cmd_lr != 0.0 { kz.cmd_lr.signum() } else { toward(c) } }

const DF: BotInput = BotInput { stick_x: 90, stick_y: -90, ..BotInput::NEUTRAL };

pub fn busy(p: &FighterSnapshot) -> u32 {

    if p.status == *FIGHTER_STATUS_KIND_GUARD_OFF {
        if p.can_act { return 0; }
        let rate = if p.motion_rate > 0.05 { p.motion_rate } else { 7.0 / 11.0 };
        let done = (p.motion_frame.max(0.0) / rate).round() as u32;
        return ks::SHIELD_DROP.saturating_sub(done + 1);
    }

    if p.shield_stun && !p.can_act { return p.lag_left.max(1); }
    if p.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP { return 0; }
    if p.can_act || super::free_status(p.status) { 0 } else { p.anim_left }
}

fn is_dashing(p: &FighterSnapshot) -> bool {
    [*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_TURN_DASH].contains(&p.status)
}

fn is_running(p: &FighterSnapshot) -> bool { is_dashing(p) || p.status == *FIGHTER_STATUS_KIND_RUN_BRAKE }

pub fn busy_kz(c: &Ctx, kz: &KzBrain) -> u32 {
    let p = &c.now.me;
    let b = busy(p);
    if b == 0 { return 0; }
    kz.busy_left(p, c.now.frame_count).unwrap_or(b)
}

pub fn kbot(c: &Ctx, kz: &KzBrain) -> KBot {
    let p = &c.now.me;
    let mut b = busy_kz(c, kz);

    if p.shield_stun && !p.can_act && b > 0 { b -= 1; }

    let facing_away = p.grounded && p.facing * toward(c) < 0.0 && c.now.distance_x() > 1.0;
    let rolling = [*FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B].contains(&p.status);

    let walk_back = [*FIGHTER_DEMON_STATUS_KIND_WALK_BACK, *FIGHTER_DEMON_STATUS_KIND_WALK_BRAKE_BACK].contains(&p.status);
    if p.status != *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP && (rolling || facing_away || walk_back) { b += if walk_back && !facing_away { 3 } else { 5 }; }

    let parry_free = c.parried && p.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE && p.can_act;

    let ctx = if b > 0 {
        if !p.grounded { None }
        else if super::current_move(p).map_or(false, |m| matches!(data::get(m).how, data::How::Crouch(..))) { Some(ICtx::Crouch) }
        else { Some(ICtx::Stand) }
    } else if parry_free { Some(ICtx::Stand) } else { kz.ctx };

    let in_cj = p.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2;
    let kb = KBot { x: p.pos_x, y: p.pos_y, vx: p.speed_x, vy: p.speed_y, facing: p.facing, grounded: p.grounded,
           has_dj: p.grounded || p.jumps_left > 0, busy: b, in_shield: p.in_shield && !parry_free,
           crouch_frames: kz.crouch_frames, rage: kz.rage, wings_ok: kz.wings_ok, ctx, step_frame: kz.step_frame,
           dashing: is_dashing(p),
           cj_reps: if in_cj { kz.cj_hits.max(1) } else { 0 },
           repeat_in: if in_cj { (16.0 - p.motion_frame).max(0.0) as u32 } else { 0 },
           smash_ok: kz.smash_ok, buffer_ok: buffer_ok(p), early_ok: early_ok(p),
           jump_k: if kz.jump.rising_full(p) { kz.jump.k } else { 0 }, air_k: kz.jump.air_k(p), jump_held: kz.jump_sent,
           lsk_risk: c.now.frame_count.saturating_sub(kz.prev_flick_at) <= LSK_WINDOW };
    advance_bot(kb, kz, kz.lat_extra())
}

fn advance_bot(mut kb: KBot, kz: &KzBrain, n: u32) -> KBot {
    if n == 0 { return kb; }
    kb.busy = kb.busy.saturating_sub(n);
    kb.repeat_in = kb.repeat_in.saturating_sub(n);
    if kb.crouch_frames > 0 { kb.crouch_frames += n; }
    if kb.ctx == Some(ICtx::Step) {
        let dir = if kb.facing >= 0.0 { 1.0 } else { -1.0 };
        for f in kb.step_frame + 1..=kb.step_frame + n { kb.x += dir * kz.cd.disp_at(f); }
        kb.step_frame += n;

        if kb.step_frame >= data::cd::END { kb.ctx = Some(ICtx::Crouch); kb.step_frame = 0; kb.crouch_frames = 1; }
    } else if kb.grounded {
        kb.x += kb.vx * n as f32;
    } else {
        for _ in 0..n {

            if kb.jump_k > 0 && (kb.jump_k as usize) < ks::FULL_HOP_RISE.len() {
                kb.vy = ks::FULL_HOP_RISE[kb.jump_k as usize] * kz.jump.scale();
                kb.jump_k += 1;
            } else {
                kb.jump_k = 0;
                kb.vy = (kb.vy - ks::GRAVITY).max(-ks::FALL_SPEED);
            }
            kb.x += kb.vx;
            kb.y += kb.vy;
        }
    }
    kb
}

fn early_ok(p: &FighterSnapshot) -> bool {
    if p.in_shield { return false; }
    let s = p.status;
    if [*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_DAMAGE, *FIGHTER_STATUS_KIND_GUARD_OFF,
        *FIGHTER_STATUS_KIND_CATCH_WAIT, *FIGHTER_STATUS_KIND_CATCH_PULL, *FIGHTER_STATUS_KIND_CATCH_DASH_PULL,
        *FIGHTER_STATUS_KIND_CATCH_ATTACK].contains(&s) { return false; }
    !super::current_move(p).map_or(false, plan::has_followup)
}

fn buffer_ok(p: &FighterSnapshot) -> bool {
    if !p.grounded || p.in_shield || p.in_hitstun() || p.status == *FIGHTER_STATUS_KIND_GUARD_OFF { return false; }

    if [*FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_DEMON_STATUS_KIND_ATTACK_COMBO, *FIGHTER_DEMON_STATUS_KIND_FLASH_PUNCH].contains(&p.status) { return false; }
    if [*FIGHTER_STATUS_KIND_ESCAPE, *FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B].contains(&p.status) { return false; }
    super::current_move(p).is_some() || [*FIGHTER_STATUS_KIND_LANDING, *FIGHTER_STATUS_KIND_LANDING_LIGHT,
        *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR, *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL].contains(&p.status)
}

pub(crate) fn terry_chain_lag(c: &Ctx) -> Option<u32> {
    if !c.mu.name.eq_ignore_ascii_case("terry") { return None; }
    let o = &c.now.opponent;
    if o.in_hitstun() || o.is_held() || o.lag_left == 0 { return None; }

    if [0x10d0840804u64, 0x1451318744].contains(&o.motion) { return Some(if o.pos_y < 3.0 { 25 } else { 15 }); }
    None
}

pub(crate) fn opp_now(c: &Ctx, kz: &KzBrain) -> OppState {
    let mut o = c.opp_state();
    let s = &c.now.opponent;

    let (r, rt) = kz.opp_speedup(s);

    let game_r = s.speed_up > 1.01 && s.speed_up < 8.0 && s.in_hitstun() && !s.in_hitlag;
    let next = crate::brain::physics::rate_seq(r, rt, 1);
    let next_t = if next > 1.0 { rt.saturating_sub(1) } else { 0 };
    o.rate = if game_r { crate::brain::physics::rate_seq(r, rt, 2) } else { next };
    o.rate_t = if o.rate > 1.0 { rt.saturating_sub(if game_r { 2 } else { 1 }) } else { 0 };

    if !s.grounded && s.in_hitstun() && !s.in_hitlag {
        let (g, cap) = kz.fly_gravity(&c.body);

        let r = if s.speed_up > 1.01 && s.speed_up < 8.0 { s.speed_up } else { 1.0 };

        o.set_flight_from_read(s.speed_x, s.speed_y, if r > 1.0 { next.max(1.0) } else { 1.0 }, g, cap);

        if s.hitstun_left > 0.0 && r > 1.0 && !s.frozen && !s.is_shield_broken() {

            o.actionable_in = crate::brain::physics::hitstun_frames_next(s.hitstun_left, next, next_t).max(s.lag_left);
        }
    }

    if let Some(extra) = terry_chain_lag(c) { o.actionable_in += extra; o.in_move = true; }

    if let Some(d) = power_dunk(c).filter(|d| d.t_dunk <= 0.0) {
        if let Some((kl, xl)) = dunk_landing(&d, 0.0) {
            if xl > c.stage.edge_left && xl < c.stage.edge_right {
                o.actionable_in = ((kl + d.t_dunk).max(0.0) + 22.0) as u32;
                o.in_move = true;
            }
        }
    }
    advance_opp(o, &c.world(), kz.lat_extra())
}

fn advance_opp(o: OppState, w: &crate::brain::planner::World, n: u32) -> OppState {
    if n == 0 { return o; }

    let o = OppState { no_para: o.no_para.saturating_sub(n), ..o };
    if o.frozen >= n { return OppState { frozen: o.frozen - n, actionable_in: o.actionable_in.saturating_sub(n), ..o }; }
    if o.frozen > 0 {

        let rest = OppState { frozen: 0, actionable_in: o.actionable_in.saturating_sub(o.frozen), no_para: o.no_para + (n - o.frozen), ..o };
        return advance_opp(rest, w, n - o.frozen);
    }
    let (path, land) = crate::brain::planner::opp_path(&o, w);
    let i = (n as usize - 1).min(crate::brain::planner::HORIZON - 2);
    let (x, y) = path[i];
    let (x0, y0) = if i == 0 { (o.x, o.y) } else { path[i - 1] };
    let landed = land.map_or(false, |l| l <= n);
    let (rate, rate_t) = if o.rate_t > n { (crate::brain::planner::rate_at(&o, n), o.rate_t - n) } else { (1.0, 0) };

    if !o.grounded && !o.in_move && !landed {
        let (vx, vy, grav, cap) = crate::brain::planner::flight_after(&o, n);
        return OppState { x, y, vx, vy, grav, cap, actionable_in: o.actionable_in.saturating_sub(n), rate, rate_t, ..o };
    }
    OppState { x, y, vx: x - x0, vy: if landed || o.grounded { 0.0 } else { y - y0 }, grounded: o.grounded || landed,
               actionable_in: o.actionable_in.saturating_sub(n), rate, rate_t, ..o }
}

pub fn lead_of(kz: &KzBrain, id: K, x: ICtx) -> u32 {
    match Cmd::of(id) { Some(c) => cmd::lead_of(id, kz.cmd.variant(c, x), x).unwrap_or(data::get(id).lead), None => data::get(id).lead }
}

pub fn with_know<R>(kz: &KzBrain, only: Option<&[K]>, f: impl FnOnce(&Know) -> R) -> R {

    let wgs_combo = kz.wgs_nair_at != 0 && kz.cur_frame <= kz.wgs_nair_at + 300;

    let fair_after_ewgf = kz.last_hit_mv == Some(K::Ewgf) && kz.cur_frame <= kz.last_hit_at + 70;
    let blocked = |id: K| (matches!(id, K::Ewgf | K::Wgf) && kz.cur_frame < kz.ewgf_block_until) || (id == K::DevilFist && wgs_combo) || (id == K::Fair && fair_after_ewgf);

    let ewgf_pen = |id: K, x: ICtx, r: f32| if id == K::Ewgf && x == ICtx::Crouch { r * r * r } else if id == K::Ewgf && x == ICtx::Walk { r * r } else { r };

    let rd_out = |id: K| kz.rd_risky && matches!(id, K::RageDrive | K::Grab);
    let reliab = |id: K, x: ICtx| if only.map_or(true, |o| o.contains(&id)) && !blocked(id) && !rd_out(id) { ewgf_pen(id, x, kz.cmd.reliability(id, x)) } else { 0.0 };
    let stale = |id: K| kz.stale.factor(id);
    let dx = |id: K| kz.dx(id);
    let lead = |id: K, x: ICtx| lead_of(kz, id, x);
    let cd = |fr: u32| kz.cd.disp_at(fr);
    let calib = |id: K, g: bool| kz.calib.factor(id, g);

    let links = |a: K, b: K| if only.is_some() { 1.0 } else { kz.links.factor(&kz.opp_name, a, b) };
    let reach_fix = |id: K| kz.reach_delta(id);

    let pct_links = |a: K, b: K, p: f32| if only.is_some() { 1.0 } else if phys_blocks(a, b, p, &kz.opp_name, kz.my_pct()) { 0.0 } else { kz.book.factor(&kz.opp_name, a, b, p) };
    let k = Know { root_max_wait: u32::MAX, reliab: &reliab, stale: &stale, dx: &dx, lead: &lead, cd: &cd, size: kz.opp_size, links: &links, reach_fix: &reach_fix,
                   cdc_wait: kz.cdc_use().0, cdc_from: kz.cdc.from_cj, cdc_rel: kz.cdc.reliability(), landing_keeps: kz.landing_keeps(), halt: kz.halt_model(), cj_link: kz.loops.link(),
                   para: kz.para_learned(), buffer_rel: kz.cmd.buffer_reliability(), dj: kz.dj.model(), facts: kz.facts, calib: &calib, fh_scale: kz.jump.scale(), low_h: kz.opp_low_h, lift: kz.jump.lift(), cj_pairs: kz.cdc.pairs && kz.cdc_use().3 == 1, inf_min: kz.cdc.min_pct(), pct_links: &pct_links, sweet_margin: kz.spike_margin_now(), dash_nair: kz.dash_nair, demo: crate::brain::kz::demo_template_at(&kz.demos, Some(&demo_after(kz)), kz.opp_pct_eff).map(|d| (d.0, d.1, d.2)), demo_ff: crate::brain::kz::demo_template_at(&kz.demos, Some(&demo_after(kz)), kz.opp_pct_eff).map_or(-1, |d| d.3), ferps_ok: only.is_some() || (kz.ferps_ok_now() && kz.last_hit_mv == Some(K::Ewgf)) };
    f(&k)
}

fn search(c: &Ctx, kz: &KzBrain, o: &OppState, depth: u32) -> Option<KCand> {
    let b = kbot(c, kz);
    let w = c.world();
    let hist = kz.combo_hist.clone();
    with_know(kz, None, |k| plan::best_from(&b, o, &w, k, depth, &hist))
}

fn search_punish(c: &Ctx, kz: &KzBrain, o: &OppState, depth: u32) -> Option<KCand> { search_punish_only(c, kz, o, depth, None) }

fn search_punish_only(c: &Ctx, kz: &KzBrain, o: &OppState, depth: u32, only: Option<&[K]>) -> Option<KCand> { search_punish_keep(c, kz, o, depth, only, None) }

fn search_punish_keep(c: &Ctx, kz: &KzBrain, o: &OppState, depth: u32, only: Option<&[K]>, keep: Option<&dyn Fn(&KCand) -> bool>) -> Option<KCand> {
    search_punish_from(c, kz, o, depth, only, keep, false)
}

fn search_punish_from(c: &Ctx, kz: &KzBrain, o: &OppState, depth: u32, only: Option<&[K]>, keep: Option<&dyn Fn(&KCand) -> bool>, free_now: bool) -> Option<KCand> {
    let mut b = kbot(c, kz);
    if free_now { b.busy = 0; b.in_shield = false; b.ctx = Some(ICtx::Stand); b.crouch_frames = 0; b.dashing = false; b.buffer_ok = true; }
    if o.actionable_in >= data::get(K::Usmash).startup + 2 { b.smash_ok = true; }

    let opp_shield = c.now.opponent.in_shield;

    let sliding_back = c.now.me.speed_x * (c.now.me.pos_x - c.now.opponent.pos_x).signum() > 0.3;
    let oos_grab = b.in_shield && !free_now && !opp_shield && c.now.opponent.grounded && o.actionable_in >= ks::SHIELD_GRAB + 3 && !sliding_back;
    let w = c.world();
    let hist = kz.combo_hist.clone();

    let sure = c.now.opponent.lag_sure;

    let dsmash_ok = sure && o.actionable_in >= data::get(K::Dsmash).startup + 6 && !b.in_shield && !c.now.me.in_shield;
    let reliab = |id: K, x: ICtx| match id {
        K::Fsmash => 0.0,
        K::Dsmash if !dsmash_ok => 0.0,
        K::Ewgf | K::Wgf if kz.cur_frame < kz.ewgf_block_until => 0.0,
        K::RageDrive | K::Grab if kz.rd_risky => 0.0,
        K::Grab if oos_grab || kz.parry_grab => kz.cmd.reliability(id, x),
        K::Grab | K::Gates if !opp_shield || c.now.opponent.percent >= 80.0 => 0.0,
        K::Ewgf if x == ICtx::Crouch => { let r = kz.cmd.reliability(id, x); r * r * r }
        K::Ewgf if x == ICtx::Walk => { let r = kz.cmd.reliability(id, x); r * r }
        _ => kz.cmd.reliability(id, x),
    };
    let stale = |id: K| kz.stale.factor(id);
    let dx = |id: K| kz.dx(id);
    let lead = |id: K, x: ICtx| lead_of(kz, id, x);
    let cd = |fr: u32| kz.cd.disp_at(fr);
    let calib = |id: K, g: bool| kz.calib.factor(id, g);
    let links = |a: K, b: K| kz.links.factor(&kz.opp_name, a, b);
    let reach_fix = |id: K| kz.reach_delta(id);
    let pct_links = |a: K, b: K, p: f32| if phys_blocks(a, b, p, &kz.opp_name, kz.my_pct()) { 0.0 } else { kz.book.factor(&kz.opp_name, a, b, p) };
    let k = Know { root_max_wait: u32::MAX, reliab: &reliab, stale: &stale, dx: &dx, lead: &lead, cd: &cd, size: kz.opp_size, links: &links, reach_fix: &reach_fix,
                   cdc_wait: kz.cdc_use().0, cdc_from: kz.cdc.from_cj, cdc_rel: kz.cdc.reliability(), landing_keeps: kz.landing_keeps(), halt: kz.halt_model(), cj_link: kz.loops.link(),
                   para: kz.para_learned(), buffer_rel: kz.cmd.buffer_reliability(), dj: kz.dj.model(), facts: kz.facts, calib: &calib, fh_scale: kz.jump.scale(), low_h: kz.opp_low_h, lift: kz.jump.lift(), cj_pairs: kz.cdc.pairs && kz.cdc_use().3 == 1, inf_min: kz.cdc.min_pct(), pct_links: &pct_links, sweet_margin: kz.spike_margin_now(), dash_nair: kz.dash_nair, demo: crate::brain::kz::demo_template_at(&kz.demos, Some(&demo_after(kz)), kz.opp_pct_eff).map(|d| (d.0, d.1, d.2)), demo_ff: crate::brain::kz::demo_template_at(&kz.demos, Some(&demo_after(kz)), kz.opp_pct_eff).map_or(-1, |d| d.3), ferps_ok: kz.ferps_ok_now() && kz.last_hit_mv == Some(K::Ewgf) };
    if let Some(kp) = keep { return plan::best_where(&b, o, &w, &k, &hist, only, kp); }
    match only { Some(on) => plan::best_root(&b, o, &w, &k, depth, &hist, Some(on)), None => plan::best_from(&b, o, &w, &k, depth, &hist) }
}

fn prefer_ewgf(c: &Ctx, kz: &KzBrain, os: &OppState, best: Option<KCand>, ok: &dyn Fn(&KCand) -> bool) -> Option<KCand> {
    if best.as_ref().map_or(false, |b| b.kills || matches!(b.mv, K::Ewgf | K::Wgf)) { return best; }
    let only = [K::Ewgf, K::Wgf];
    if let Some(e) = search_punish_only(c, kz, os, 2, Some(&only[..])).filter(|e| e.value > 0.0 && ok(e)) { return Some(e); }

    if let Some(e) = search_punish_keep(c, kz, os, 1, Some(&only[..]), Some(ok)) { return Some(e); }

    if best.as_ref().map_or(false, |b| matches!(b.mv, K::Uair | K::Fair | K::Bair | K::Dair)) {
        let nair = [K::Nair];
        if let Some(e) = search_punish_only(c, kz, os, 2, Some(&nair[..])).filter(|e| e.value > 0.0 && ok(e) && e.hit_frame <= 16) { return Some(e); }
    }

    let pct = c.now.opponent.percent;
    let cur = best.as_ref().map_or(0.0, |b| reward_of(kz, b.mv, pct, b.kills));
    if cur < 20.0 {
        let mut opts: Vec<(K, f32)> = [K::CrouchJab, K::Dgf, K::DevilFist, K::Utilt1].iter()
            .map(|m| (*m, reward_of(kz, *m, pct, false))).filter(|x| x.1 > cur + 4.0).collect();
        opts.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (mv, _) in opts {
            let one = [mv];
            if let Some(e) = search_punish_keep(c, kz, os, 1, Some(&one[..]), Some(ok)) { return Some(e); }
        }
    }

    best.filter(|b| b.kills || !matches!(b.mv, K::Lsk | K::FlashPunch | K::Utilt12 | K::UFtiltFull) )
}

pub fn steps_of(cand: &KCand, b: &KBot, kz: &KzBrain) -> (Vec<Step>, u32) {
    let variant = |id: K, x: ICtx| Cmd::of(id).map(|cm| kz.cmd.variant(cm, x)).unwrap_or(0);
    let cdv = |x: ICtx| kz.cmd.variant(Cmd::Cd, x);
    plan::to_steps(cand, b, &variant, &cdv, &kz.halt_model())
}

pub(crate) fn launch(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, cand: &KCand, why: &str, read: Option<u32>) -> BotInput {

    if cand.mv == K::DevilFist && kz.wgs_nair_at != 0 && c.now.frame_count <= kz.wgs_nair_at + 300 {
        if kz.last_reason != Some("side B refusé après le Wind God Step") {
            kz.last_reason = Some("side B refusé après le Wind God Step");
            crate::log!("[kazuyabot] f{} side B refusé ({}) : combo d'un Wind God Step : DGF ou EWGF seulement", c.now.frame_count, why);
        }
        return n();
    }

    if kz.lab_plat_spot.is_some() && c.now.me.pos_y > 6.0 && matches!(cand.mv, K::DFtilt1 | K::DFtilt12) { return n(); }

    if matches!(cand.mv, K::Ewgf | K::Wgf) && c.now.me.status == *FIGHTER_STATUS_KIND_SQUAT_RV { return n(); }

    let crouch_fix;
    let cand = if matches!(cand.mv, K::Ewgf | K::Wgf) && cand.ctx != ICtx::Crouch
        && [*FIGHTER_STATUS_KIND_SQUAT, *FIGHTER_STATUS_KIND_SQUAT_WAIT].contains(&c.now.me.status) {
        crouch_fix = KCand { ctx: ICtx::Crouch, ..*cand };
        &crouch_fix
    } else { cand };

    {
        let me = &c.now.me;

        let backing = [*FIGHTER_DEMON_STATUS_KIND_DASH_BACK, *FIGHTER_DEMON_STATUS_KIND_WALK_BACK].contains(&me.status);
        if me.grounded && backing && cand.wait <= 1 && !matches!(cand.mv, K::Usmash | K::WingsAir) {
            let b0 = kbot(c, kz);
            if matches!(want_of(cand, &b0), Want::Stand | Want::Walk | Want::Crouch | Want::Dash) {
                if kz.last_reason != Some("backdash en cours : j'attends sa fin") {
                    kz.last_reason = Some("backdash en cours : j'attends sa fin");
                    crate::log!("[kazuyabot] f{} {} pas lancé pendant le backdash (il sortirait mal) : stick au neutre, il part dès que Kazuya est debout", c.now.frame_count, data::get(cand.mv).name);
                }

                static BK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                static BK0: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                let f = c.now.frame_count;
                if f != BK.load(std::sync::atomic::Ordering::Relaxed) + 1 { BK0.store(f, std::sync::atomic::Ordering::Relaxed); }
                BK.store(f, std::sync::atomic::Ordering::Relaxed);
                if f < BK0.load(std::sync::atomic::Ordering::Relaxed) + 25 { return n(); }
            }
        }

        let dash_ap = matches!(cand.ap, Ap::Dash | Ap::DashJump(_) | Ap::Rar(_)) || matches!(cand.ap, Ap::DashFull(d) if d > 0);
        if me.grounded && dash_ap && !is_dashing(me) && cand.dir * me.facing < 0.0 && data::get(cand.mv).kind != data::Kind::Air {

            static REF: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            static REF0: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            use std::sync::atomic::Ordering::Relaxed;
            let f = c.now.frame_count;
            if f != REF.load(Relaxed) + 1 { REF0.store(f, Relaxed); }
            REF.store(f, Relaxed);
            if f < REF0.load(Relaxed) + 12 {
                if kz.last_reason != Some("dash dans mon dos = backdash : pas lancé") {
                    kz.last_reason = Some("dash dans mon dos = backdash : pas lancé");
                    crate::log!("[kazuyabot] f{} {} en dash pas lancé : la cible est dans mon dos (ce serait un backdash) : je me retourne d'abord", f, data::get(cand.mv).name);
                }
                return BotInput::stick(cand.dir.signum() * 0.4, 0.0);
            }
        }
    }

    if matches!(cand.mv, K::Grab | K::Gates) && c.now.opponent.status == *FIGHTER_STATUS_KIND_JUMP_SQUAT && !c.now.opponent.in_hitstun() {
        crate::log!("[kazuyabot] f{} {} pas lancé : il est en jumpsquat (il décolle), le grab partirait dans le vide", c.now.frame_count, data::get(cand.mv).name);
        kz.read_cooldown = c.now.frame_count + 3;
        return n();
    }

    if cand.mv == K::Ewgf && c.now.opponent.pos_y < c.now.me.pos_y - 8.0 {
        kz.ewgf_block_until = c.now.frame_count + 8;
        crate::log!("[kazuyabot] f{} EWGF pas lancé : il est {:.0} plus bas (le coup passe au-dessus)", c.now.frame_count, c.now.me.pos_y - c.now.opponent.pos_y);
        return n();
    }

    if matches!(cand.mv, K::Ewgf | K::Wgf) {
        let o = &c.now.opponent;
        let contact = cand.hit_frame as f32 + kz.lat_extra() as f32;
        if o.invuln && !o.in_hitstun() {
            let left = kz.invuln_end.iter().find(|x| x.0 == o.motion).map(|x| x.1)
                .unwrap_or(invuln_end_default(o.status).unwrap_or(26.0)) - o.motion_frame;
            if contact < left + 1.0 {
                kz.ewgf_block_until = c.now.frame_count + 8;
        crate::log!("[kazuyabot] f{} EWGF pas lancé : il est intangible encore {:.0} f, contact dans {:.0} f", c.now.frame_count, left, contact);
                return n();
            }
        }

        if !o.grounded && o.in_hitstun() && o.is_tumbling() && !o.frozen && kz.paralysis_elapsed(c.now.frame_count).is_none() {
            if let Some(land) = opp_land_in(c) {
                if (land as f32) < contact - 1.0 && !kz.opp_cant_tech() {
                    kz.ewgf_block_until = c.now.frame_count + 8;
        crate::log!("[kazuyabot] f{} EWGF pas lancé : il se pose dans {} f (contact dans {:.0} f) : il peut tech (intangible), j'attends de voir", c.now.frame_count, land, contact);
                    return n();
                }
            }
        }
        let free_air = !o.grounded && !o.in_hitstun() && !o.frozen && !o.in_hitlag && kz.paralysis_elapsed(c.now.frame_count).is_none();
        if free_air {
            let dy_hit = cand.pred.map_or(o.pos_y - c.now.me.pos_y, |p| p[3] - p[1]);
            let t = contact.max(1.0);
            let vy_hit = o.speed_y - ks::GRAVITY * t;
            let rising_at_hit = vy_hit > 0.3;

            if (!rising_at_hit && dy_hit > 20.0) || (rising_at_hit && dy_hit > 4.0) {
                kz.ewgf_block_until = c.now.frame_count + 8;
        crate::log!("[kazuyabot] f{} EWGF pas lancé : au contact il sera à {:+.0} de haut{} : il passerait au-dessus", c.now.frame_count,
                            dy_hit, if rising_at_hit { " et monterait encore" } else { "" });
                return n();
            }
        }
    }

    if kz.combo_hist.last() == Some(&K::Ewgf) && cand.mv == K::Usmash && !c.now.opponent.grounded && !cand.kills
        && !ewgf_usmash_time(c) && !kz.in_usmash_chase && !why.starts_with("MACRO") {
        kz.in_usmash_chase = true;
        let r = try_now(c, kz, plan, &[K::Nair], 14, 6, "EWGF > up smash ne tue pas encore : nair, le combo continue (side B / confirm)");
        kz.in_usmash_chase = false;
        if let Some(i) = r { return i; }
    }
    if kz.combo_hist.last() == Some(&K::Ewgf) && cand.mv == K::Usmash && !c.now.opponent.grounded && (ewgf_usmash_time(c) || cand.kills)
        && (c.now.opponent.in_hitstun() || c.now.opponent.frozen) && c.now.me.grounded && !kz.in_usmash_chase {
        kz.in_usmash_chase = true;
        let r = usmash_chase(c, kz, plan, K::Ewgf, K::Usmash);
        kz.in_usmash_chase = false;
        if let Some((i, launched)) = r {
            if launched { crate::log!("[kazuyabot] f{} après l'EWGF : up smash par la macro (suivi de sa DI) au lieu de l'up smash prévu ({})", c.now.frame_count, why); }
            return i;
        }
    }

    let edge_fair = cand.mv == K::Fair && why.starts_with("rien de mieux après l'EWGF au rebord");
    if !edge_fair && kz.combo_hist.last() == Some(&K::Ewgf) && matches!(cand.mv, K::Bair | K::Fair | K::Uair) && !c.now.opponent.grounded
        && (c.now.opponent.in_hitstun() || c.now.opponent.frozen) && c.now.me.grounded && !kz.in_usmash_chase {

        if !ewgf_usmash_time(c) {
            kz.in_usmash_chase = true;
            let r = try_now(c, kz, plan, &[K::Nair], 14, 6, "après l'EWGF avant le % de kill : nair (vers side B / confirm), pas d'up smash");
            kz.in_usmash_chase = false;
            if let Some(i) = r { return i; }
            if !cand.kills { return n(); }
        }
        kz.in_usmash_chase = true;
        let r = usmash_chase(c, kz, plan, K::Ewgf, K::Usmash);
        kz.in_usmash_chase = false;
        if let Some((i, true)) = r {
            crate::log!("[kazuyabot] f{} après l'EWGF : up smash sur sa chute au lieu de {}", c.now.frame_count, data::get(cand.mv).name);
            return i;
        }

        if !cand.kills { return n(); }
    }

    {
        let o = &c.now.opponent;
        let combo_why = why.starts_with("combo") || why.starts_with("route maîtrisée") || why.starts_with("suite") || why == "recalé";
        if combo_why && o.in_hitstun() && !o.frozen && !o.in_hitlag && !stuck_down(o) && o.hitstun_left > 0.0 && kz.paralysis_elapsed(c.now.frame_count).is_none() {

            let (contact, hs_left) = if kz.lat_extra() > 0 { (cand.hit_frame as f32, hs_plan(c, kz)) } else { (cand.hit_frame as f32, o.hitstun_left) };
            let nair_ewgf = cand.mv == K::Ewgf && kz.combo_hist.last() == Some(&K::Nair) && kz.last_spike.map_or(false, |(f, sp)| f >= kz.nair_hit_at && sp);
            if contact > hs_left + if nair_ewgf { 3.0 } else { 1.0 } {
                if kz.last_reason != Some("pas true") {
                    kz.last_reason = Some("pas true");
                    crate::log!("[kazuyabot] f{} {} PAS lancé : pas true (contact dans {:.0} f, son hitstun finit dans {:.0} f)", c.now.frame_count, data::get(cand.mv).name, contact, hs_left);
                }
                if matches!(cand.mv, K::Ewgf | K::Wgf) { kz.ewgf_block_until = c.now.frame_count + 8; }
                return n();
            }
        }
    }

    {
        let o = &c.now.opponent;
        let gap = (o.pos_x - c.now.me.pos_x).abs().min(cand.pred.map_or(f32::MAX, |p| (p[2] - c.now.me.pos_x).abs()));
        let opener = !(o.in_hitstun() || o.frozen || combo_down(c, kz)) && kz.macro_next.is_none();
        if cand.mv == K::DevilFist && o.grounded && c.now.me.grounded && !cand.kills && opener && gap < 20.0 && !kz.in_fist_swap {
            kz.in_fist_swap = true;
            let r = try_now(c, kz, plan, &[K::Ewgf], 14, 6, "side B de trop près (il le traverserait, trop loin pour le sature) : EWGF");
            kz.in_fist_swap = false;
            if let Some(i) = r { return i; }
        }
    }
    kz.loop_watch = false;
    kz.situ_enter(why, c.now.frame_count);
    kz.sits.note(data::get(cand.mv).name);
    if why != "combo recalé" { kz.combo_retimes = 0; kz.combo_miss = 0; }
    if why != "recalé" { kz.read_retimes = 0; }
    let b = kbot(c, kz);

    let rd_cand;
    let cand = if cand.mv == K::Grab && kz.rage && b.grounded {
        match read_cand(c, kz, &[K::RageDrive], 14, 3).filter(|r| r.kills) {
            Some(r) => { crate::log!("[kazuyabot] f{} grab -> RAGE DRIVE À L'INPUT (elle tue)", c.now.frame_count); rd_cand = r; &rd_cand }
            None => cand,
        }
    } else { cand };
    let gates_cand;
    let cand = if cand.mv == K::Grab && b.grounded && !b.dashing && !kz.rage && matches!(cand.ap, Ap::Wait | Ap::Walk)
        && kz.cmd.reliability(K::Gates, ICtx::Stand) > 0.5 {
        let o = &c.now.opponent;
        let pk = pick_throw(c, kz, c.now.me.pos_x, c.now.me.pos_y, toward(c), o.percent);

        let gk = read_cand(c, kz, &[K::Gates], 12, 2).filter(|g| g.kills);
        if let Some(g) = gk {
            crate::log!("[kazuyabot] f{} grab -> GATES OF HELL (il tue, rebord dans le dos)", c.now.frame_count);
            gates_cand = g; &gates_cand
        } else if !pk.rd && pk.t == data::KThrow::B && o.percent >= 80.0 {

            let mut g = *cand; g.mv = K::Gates; g.ctx = ICtx::Stand;
            crate::log!("[kazuyabot] f{} grab -> GATES OF HELL (le lancer voulu était le back throw)", c.now.frame_count);
            gates_cand = g; &gates_cand
        } else if !pk.rd && !cand.kills && !c.now.me.in_shield && gates_pays(kz, o.percent) {

            let mut g = *cand; g.mv = K::Gates; g.ctx = ICtx::Stand;
            crate::log!("[kazuyabot] f{} grab -> GATES OF HELL (à {:.0} % il rapporte plus que le lancer : +{:.0} contre +{:.0}, mesuré)", c.now.frame_count, o.percent,
                        reward_of(kz, K::Gates, o.percent, false), reward_of(kz, K::Grab, o.percent, false));
            gates_cand = g; &gates_cand
        } else { cand }
    } else { cand };
    let (mut steps, mut press) = steps_of(cand, &b, kz);

    if cand.mv == K::Usmash && !c.now.opponent.grounded && kz.combo_hist.last() == Some(&K::Ewgf) && b.grounded {
        let mut w = *cand;
        w.ap = Ap::Wait;
        w.ctx = ICtx::Stand;
        let lead = lead_of(kz, K::Usmash, ICtx::Stand);
        w.wait = cand.press.saturating_sub(lead);
        w.press = w.wait + lead;
        let (mut s2, p2) = steps_of(&w, &b, kz);

        let contact = c.now.frame_count + cand.hit_frame as u64 + if kz.lat_extra() > 0 { kz.lat_extra() as u64 + 1 } else { 0 };
        if let Some(Step::Hold(n0, i0)) = s2.first().copied() {
            if n0 > 0 && !i0.attack && !i0.special && !i0.jump && i0.stick_x == 0 && i0.stick_y == 0 {
                let pred_x = cand.pred.map_or(c.now.opponent.pos_x, |p| p[2]);
                s2[0] = Step::Under(n0, i0, 1.5, contact, pred_x);
                crate::log!("[kazuyabot] f{} usmash après l'EWGF : il suit SA DI jusqu'au bouton ({} f, en dash s'il est loin), contact f{}", c.now.frame_count, n0, contact);
                steps = s2;
                press = p2;
            }
        }
    }

    let lat = kz.latency() as u64;
    let fi_of = |at: u32| crate::brain::kz::EARLY_AT.iter().position(|f| *f == at).unwrap_or(0);
    if b.ctx == Some(ICtx::Step) && cand.ctx != ICtx::Step && cand.ap == Ap::Wait && kz.early_watch.is_none() {
        let h = kz.halt_model();
        let crouch = cand.ctx == ICtx::Crouch;
        if let Some(at) = h.stop_at(b.step_frame, crouch) {
            let m = if crouch { h.crouch_m } else { h.stand_m };
            let idx = at.saturating_sub(b.step_frame + 1) as u64;
            let hold = crate::brain::kz::early_hold(m) as u64;
            kz.early_watch = Some(EarlyWatch { m, fi: fi_of(at), at: c.now.frame_count + idx + hold + lat + 2,
                                               want: if crouch { EarlyKind::Crouch } else { EarlyKind::Stand } });
            kz.rescue_cancel = Some((if crouch { EarlyKind::Crouch } else { EarlyKind::Stand }, c.now.frame_count + idx + lat + 2));
            kz.cancel_trace = Some((m, fi_of(at)));
        }
    }

    if cand.ap == Ap::Cdc && kz.early_watch.is_none() {
        let h = kz.halt_model();
        let s0 = cand.aux as u64;

        let idx = s0 + 2 + h.cdc_at().saturating_sub(1) as u64;
        let hold = crate::brain::kz::early_hold(h.crouch_m) as u64;

        if h.inf.is_none() {
            kz.early_watch = Some(EarlyWatch { m: h.crouch_m, fi: fi_of(h.crouch_at), at: c.now.frame_count + idx + hold + lat + 2, want: EarlyKind::Crouch });
            kz.cancel_trace = Some((h.crouch_m, fi_of(h.crouch_at)));
        }
        if h.inf.is_none() { kz.rescue_cancel = Some((EarlyKind::Crouch, c.now.frame_count + idx + lat + 2)); }
    }

    if cand.mv == K::Grab && b.rage {
        let o = &c.now.opponent;
        let bx = o.pos_x - 8.0 * cand.facing;
        let pick = pick_throw(c, kz, bx, c.now.me.pos_y, cand.facing, o.percent);
        if !pick.rd {
            let td = data::throw(pick.t);
            steps.push(Step::Hold(10, st(td.stick.0 * cand.facing, td.stick.1)));
        }
    }
    let frame = c.now.frame_count;

    let committed = first_commit(&steps).map_or(cand.wait, |i| i.min(cand.wait));
    if plan::is_buffered(cand, &b) { kz.cmd.expect_buffered(cand.mv, frame + press as u64, c.now.me.status, cand.ctx); }
    else { kz.cmd.expect(cand.mv, frame + press as u64, c.now.me.status, cand.ctx); }

    let oc = &c.now.opponent;
    let in_combo = oc.in_hitstun() || oc.frozen || oc.in_hitlag || kz.paralysis_elapsed(frame).is_some();
    let prev = if in_combo { kz.combo_hist.last().copied() } else { None };

    let lx = kz.lat_extra() as u64;

    let sweet_d = if cand.mv == K::Nair && !oc.grounded && in_combo && kz.slip.is_none() {
        cand.pred.and_then(|p| plan::nair_sweet_depth(cand.facing, p[0], p[1], p[2], p[3], kz.opp_size.0, kz.opp_size.1))
    } else { None };
    kz.watch = Some(Watch { mv: cand.mv, press_at: frame + press as u64 + lx, hit_at: frame + cand.hit_frame as u64 + lx,
                            facing: cand.facing, opp_pct: c.now.opponent.percent, press_x: None, measured: false, prev, came_out: false,
                            pred: cand.pred, real: None, sweet_d });
    kz.commit = Some(Commit { mv: cand.mv, ap: cand.ap, inputs_at: frame + committed as u64, press_at: frame + press as u64,
                              value: cand.value, read: read.is_some(), stuck: read.unwrap_or(0), started: frame,
                              hit_at: frame + cand.hit_frame as u64 + lx, ctx: cand.ctx, air: data::get(cand.mv).kind == data::Kind::Air,
                              want: want_of(cand, &b), facing: cand.facing, dir: cand.dir });
    arm_gate(kz, cand, &b, &steps, press, frame);

    kz.chain_active = data::chain(cand.mv).map(|_| (cand.mv, frame + press as u64, false));

    if cand.ap == Ap::Cdc && cand.mv == K::CrouchJab { kz.cdc_watch = Some(frame + press as u64 + lat); kz.cdc_cd_seen = false; kz.cdc_from_cj = b.cj_reps > 0; }
    kz.stats.planned += 1;
    if cand.mv == K::Ewgf { kz.stats.ewgf += 1; }
    if cand.kills { kz.stats.kills_confirmed += 1; }
    let o = &c.now.opponent;
    let likely = !cand.kills && cand.value >= plan::LIKELY_KILL_VALUE - 60.0;

    let seen = cand.pred.map_or(String::new(), |a| format!(" | prévu au contact : moi x{:.1} y{:.1}, lui x{:.1} y{:.1}", a[0], a[1], a[2], a[3]));
    crate::log!("[kazuyabot] f{} plan -> {}{} : {} ({}, input {}, contact dans {} f) | lui {:.0}% x{:.0} y{:.0} {} | moi {:.0}% x{:.0} y{:.0} {}{}{}",
        frame, if cand.mv == K::HeavensDoor && b.rage { "rage drive (bas B)" } else { data::get(cand.mv).name }, if cand.kills { " (KILL)" } else if likely { " (KILL s'il DI mal)" } else { "" }, why, cand.ap.name(), cand.ctx.name(), cand.hit_frame,
        o.percent, o.pos_x, o.pos_y, cmd::status_name(o.status), c.now.me.percent, c.now.me.pos_x, c.now.me.pos_y, cmd::status_name(c.now.me.status), if b.rage { " | RAGE" } else { "" }, seen);

    let offstage = data::get(cand.mv).kind == data::Kind::Air && c.stage.offstage(o.pos_x, o.pos_y);
    if offstage { kz.stats.offstage += 1; }
    *plan = if offstage { Plan::absolute(steps, true).replan_on_hit().allow_offstage() } else { Plan::absolute(steps, true).replan_on_hit() };
    phases::run_plan(plan, c.f).unwrap_or_default()
}

pub(crate) const ENGAGE_STUCK: u32 = 20;

pub(crate) const GATE_ON: bool = true;

pub(crate) const GATE_WAIT: u64 = 2;

fn input_at(steps: &[Step], idx: u32) -> Option<BotInput> {
    let mut t = 0u32;
    for s in steps {
        let (n, i) = match s { Step::Hold(n, i) | Step::Track(n, i) | Step::Aim(n, i, _) | Step::Chase(n, i, _, _) | Step::Under(n, i, _, _, _) => (*n, *i), Step::NairWhen(n, _, _, _) => (*n, BotInput { attack: true, ..BotInput::NEUTRAL }) };
        if idx < t + n { return Some(i); }
        t += n;
    }
    None
}

pub(crate) fn arm_gate(kz: &mut KzBrain, cand: &KCand, b: &KBot, steps: &[Step], press: u32, frame: u64) {
    kz.gate = None;
    if !GATE_ON || cand.mv != K::Ewgf || cand.ctx == ICtx::Step || kz.lat_extra() != 0 || plan::is_buffered(cand, b) || press == 0 { return; }
    let (Some(pi), Some(prev)) = (input_at(steps, press), input_at(steps, press - 1)) else { return };
    if !(pi.attack && pi.stick_y < -60 && !prev.attack && prev.stick_x == pi.stick_x && prev.stick_y == pi.stick_y) { return; }
    let lead = cmd::lead_of(K::Ewgf, kz.cmd.variant(Cmd::Ewgf, cand.ctx), cand.ctx).unwrap_or(3).min(press);
    kz.gate = Some(crate::brain::kz::Gate623 { started: frame, first: frame + (press - lead) as u64, press_at: frame + press as u64,
                                               facing: cand.facing, pressed: None, press: pi });
}

pub(crate) fn gate_crouch(c: &Ctx, kz: &mut KzBrain, i: BotInput) -> BotInput {
    let frame = c.now.frame_count;
    let p = &c.now.me;
    let Some(cm) = kz.commit else { kz.cj_gate = None; return i };
    let crouch_move = matches!(cm.mv, K::CrouchJab | K::Tombstone | K::Csk) && matches!(cm.ap, Ap::Wait | Ap::Walk);
    if !crouch_move || !p.grounded || p.in_hitstun() || kz.lat_extra() != 0 || i.shield || i.jump || i.special || i.grab { kz.cj_gate = None; return i; }
    let attacking_now = [*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_1, *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2].contains(&p.status);
    let full = p.status == *FIGHTER_STATUS_KIND_SQUAT_WAIT;
    match kz.cj_gate {
        Some((st, until, None, press)) if st == cm.started => {
            if attacking_now { kz.cj_gate = None; return i; }
            if full {
                kz.cj_gate = Some((st, until, Some(frame), press));
                let delta = frame as i64 - cm.press_at as i64;
                if let Some(w) = kz.watch.as_mut() { if w.mv == cm.mv { w.press_at = frame; w.hit_at = (w.hit_at as i64 + delta).max(0) as u64; } }
                if let Some(c2) = kz.commit.as_mut() { c2.press_at = frame; }
                kz.cj_gate_n += 1;
                if kz.cj_gate_n <= 12 { crate::log!("[kazuyabot] f{} {} : Kazuya complètement accroupi {} frame(s) plus tard que prévu -> bouton maintenant", frame, data::get(cm.mv).name, delta.max(0)); }
                return press;
            }
            if frame > until { kz.cj_gate = None; return i; }
            BotInput { attack: false, ..press }
        }
        Some((st, _, Some(at), press)) if st == cm.started => {
            if frame == at + 1 { press } else { if frame > at + 3 { kz.cj_gate = None; } BotInput { attack: false, ..i } }
        }
        _ => {
            kz.cj_gate = None;

            if i.attack && i.stick_y < -60 && !full && !attacking_now && frame + 1 >= cm.press_at && frame <= cm.press_at + 2 {
                kz.cj_gate = Some((cm.started, frame + 10, None, i));
                return BotInput { attack: false, ..i };
            }
            i
        }
    }
}

pub(crate) fn gate_623(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, i: BotInput) -> BotInput {
    let Some(mut g) = kz.gate else { return i };
    let frame = c.now.frame_count;
    let p = &c.now.me;
    let mine = kz.commit.map_or(false, |cm| cm.mv == K::Ewgf && cm.started == g.started);
    if !mine || p.in_hitstun() || frame > g.press_at + GATE_WAIT + 2 || i.shield || i.jump || i.special || i.grab { kz.gate = None; return i; }
    if frame <= g.first { return i; }
    let hold = BotInput { attack: false, ..g.press };
    if let Some(at) = g.pressed {

        return if frame == at + 1 { g.press } else { hold };
    }

    if i.stick_y > -60 { kz.gate = None; return i; }
    let cd = p.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
    let press = |kz: &mut KzBrain, g: &mut crate::brain::kz::Gate623, kind: usize| {
        g.pressed = Some(frame);
        kz.gate_stats[kind] += 1;
        let delta = frame as i64 - g.press_at as i64;
        if delta != 0 {
            if let Some(w) = kz.watch.as_mut() { if w.mv == K::Ewgf { w.press_at = frame; w.hit_at = (w.hit_at as i64 + delta).max(0) as u64; } }
            if let Some(cm) = kz.commit.as_mut() { cm.press_at = frame; }
            if kz.gate_stats[1] + kz.gate_stats[2] <= 12 {
                crate::log!("[kazuyabot] f{} EWGF : crouch dash vu {} frame(s) {} que prévu -> bouton maintenant (frame {} du crouch dash)",
                            frame, delta.abs(), if delta < 0 { "plus tôt" } else { "plus tard" }, kz.step_frame);
            }
        }
        kz.gate = Some(*g);
    };
    if frame < g.press_at {

        if cd && kz.step_frame <= 1 { press(kz, &mut g, 1); return g.press; }
        return i;
    }
    if cd {
        let kind = if frame == g.press_at { 0 } else { 2 };
        press(kz, &mut g, kind);
        return g.press;
    }
    if frame < g.press_at + GATE_WAIT { return hold; }

    kz.gate = None;
    kz.gate_stats[3] += 1;
    kz.stats.cancelled += 1;
    crate::log!("[kazuyabot] f{} EWGF abandonné sans bouton : pas de crouch dash {} frames après la commande (statut : {})",
                frame, GATE_WAIT, cmd::status_name(p.status));
    kz.cmd.fail_now(p.status, frame);
    kz.commit = None;
    kz.watch = None;
    *plan = Plan::Idle;
    n()
}

pub(crate) fn reader_gate(c: &Ctx, kz: &mut KzBrain, i: BotInput) -> BotInput {
    let frame = c.now.frame_count;
    let p = &c.now.me;
    let Some(cm) = kz.commit else { kz.rgate = None; return i };
    if cm.mv != K::Ewgf { kz.rgate = None; return i; }
    if let Some(g) = kz.rgate {
        if g.started != cm.started || frame > g.until || p.in_hitstun() || i.shield || i.jump || i.special || i.grab { kz.rgate = None; }
        else { return if frame == g.at + 1 { g.press } else { BotInput { attack: false, ..g.press } }; }
    }
    if frame >= cm.press_at || cm.press_at - frame > 4 || p.in_hitstun() || !p.grounded { return i; }
    if i.attack || i.special || i.grab || i.jump || i.shield { return i; }
    if !matches!(cmd::ctx_of(p), Some(ICtx::Stand | ICtx::Walk | ICtx::Crouch)) { return i; }
    let face: f32 = if p.facing >= 0.0 { 1.0 } else { -1.0 };
    if cm.facing * face < 0.0 { return i; }
    if !cmd::Reader623::dir(i.stick_x as i32 * face as i32, i.stick_y).0 { return i; }
    let Some(t2) = kz.reader.armed(p.facing, frame) else { return i };
    kz.gate = None;
    let first = kz.last_reason != Some("ewgf : commande déjà en mémoire du jeu");
    kz.last_reason = Some("ewgf : commande déjà en mémoire du jeu");
    if cm.press_at - t2 <= cmd::READ_T2 {
        if first {
            kz.rgate_stats[0] += 1;
            crate::log!("[kazuyabot] f{} EWGF : le jeu a déjà « avant, bas » en mémoire (bas depuis {} f) : le premier avant de la commande ferait partir le crouch dash sans le A -> bas gardé, bas-avant + A à la frame prévue (dans {} f)",
                        frame, frame - t2, cm.press_at - frame);
        }
        return BotInput { stick_x: 0, stick_y: -127, ..n() };
    }
    let press = BotInput { stick_x: (90.0 * face) as i8, stick_y: -90, attack: true, ..n() };
    let delta = frame as i64 - cm.press_at as i64;
    if let Some(w) = kz.watch.as_mut() { if w.mv == K::Ewgf { w.press_at = (w.press_at as i64 + delta).max(0) as u64; w.hit_at = (w.hit_at as i64 + delta).max(0) as u64; } }
    let old_press = cm.press_at;
    if let Some(m) = kz.commit.as_mut() { m.press_at = frame; m.hit_at = (m.hit_at as i64 + delta).max(0) as u64; }
    kz.rgate = Some(crate::brain::kz::ReaderGate { started: cm.started, at: frame, until: old_press + 1, press });
    kz.rgate_stats[1] += 1;
    crate::log!("[kazuyabot] f{} EWGF : le jeu a déjà « avant, bas » en mémoire (bas depuis {} f, éteinte avant la frame prévue du bouton) -> bas-avant + A maintenant ({} f plus tôt que prévu)",
                frame, frame - t2, -delta);
    press
}

pub(crate) fn invuln_end_default(status: i32) -> Option<f32> {
    if status == *FIGHTER_STATUS_KIND_PASSIVE || status == *FIGHTER_STATUS_KIND_PASSIVE_FB { Some(20.0) }
    else if status == *FIGHTER_STATUS_KIND_ESCAPE_F { Some(15.0) }
    else if status == *FIGHTER_STATUS_KIND_ESCAPE_B { Some(16.0) }
    else if status == *FIGHTER_STATUS_KIND_DOWN_STAND { Some(22.0) }
    else if status == *FIGHTER_STATUS_KIND_DOWN_STAND_FB { Some(24.0) }
    else if status == *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK { Some(34.0) }
    else { None }
}

pub(crate) fn want_of(cand: &KCand, b: &KBot) -> Want {
    let m = data::get(cand.mv);

    if b.in_shield || (b.ctx == Some(ICtx::Step) && cand.ctx != ICtx::Step) { return Want::Any; }
    if matches!(cand.ap, Ap::Cdc | Ap::Rep | Ap::Ferps | Ap::Idj | Ap::Rar(_) | Ap::TurnJump(_)) { return Want::Any; }

    if matches!(m.how, data::How::Special(..)) && m.kind != data::Kind::Air { return Want::Special; }
    if m.kind == data::Kind::Air {
        return match cand.ap {
            Ap::Drift | Ap::DoubleJump | Ap::Djc => Want::Air,
            Ap::DashJump(_) => Want::Dash,
            Ap::DashFull(d) if d > 0 => Want::Dash,
            Ap::FullFF(d) if d > 0 && d < 100 => Want::Dash,
            _ => Want::Ground,
        };
    }
    match cand.ap {
        Ap::Dash => Want::Dash,
        Ap::Walk => Want::Walk,
        Ap::Cd => if b.ctx == Some(ICtx::Step) { Want::Step } else { Want::Any },
        Ap::Wait => {

            if cand.mv == K::DashAttack || (cand.mv == K::Grab && b.dashing && b.ctx.is_none()) { return Want::Dash; }
            match cand.ctx { ICtx::Stand => Want::Stand, ICtx::Walk => Want::Walk, ICtx::Crouch => Want::Crouch, ICtx::Step => Want::Step }
        }
        _ => Want::Any,
    }
}

pub(crate) fn state_is(want: Want, p: &FighterSnapshot) -> bool {
    let s = p.status;
    let standing = [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_WALK, *FIGHTER_STATUS_KIND_WALK_BRAKE, *FIGHTER_STATUS_KIND_TURN,
                    *FIGHTER_DEMON_STATUS_KIND_WALK_BRAKE_BACK, *FIGHTER_STATUS_KIND_OTTOTTO, *FIGHTER_STATUS_KIND_OTTOTTO_WAIT].contains(&s);
    let crouching = [*FIGHTER_STATUS_KIND_SQUAT, *FIGHTER_STATUS_KIND_SQUAT_WAIT].contains(&s);
    let rising = s == *FIGHTER_STATUS_KIND_SQUAT_RV;
    let dashing = [*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_TURN_DASH].contains(&s);
    let moving_other = [*FIGHTER_STATUS_KIND_RUN_BRAKE, *FIGHTER_STATUS_KIND_TURN_RUN, *FIGHTER_STATUS_KIND_TURN_RUN_BRAKE,
                        *FIGHTER_DEMON_STATUS_KIND_DASH_BACK, *FIGHTER_DEMON_STATUS_KIND_WALK_BACK, *FIGHTER_DEMON_STATUS_KIND_TURN_RUN_BACK,
                        *FIGHTER_DEMON_STATUS_KIND_TURN_AUTO, *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO].contains(&s);
    let shield = [*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_OFF, *FIGHTER_STATUS_KIND_GUARD_DAMAGE].contains(&s);
    let step = s == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
    let squat_jump = s == *FIGHTER_STATUS_KIND_JUMP_SQUAT;
    match want {
        Want::Any => true,
        Want::Air => !p.grounded,
        Want::Ground => p.grounded && !squat_jump,
        Want::Special => p.grounded && !(shield || step || squat_jump),
        Want::Stand | Want::Walk => p.grounded && !(crouching || rising || dashing || moving_other || shield || step || squat_jump),
        Want::Crouch => p.grounded && !(standing || rising || dashing || moving_other || shield || step || squat_jump),
        Want::Step => step,
        Want::Dash => p.grounded && dashing,
    }
}

pub(crate) const STATE_STREAK_FRAMES: u64 = 30;

pub(crate) fn state_gate(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, i: BotInput) -> BotInput {
    let Some(cm) = kz.commit else { return i };
    let frame = c.now.frame_count;
    if frame != cm.inputs_at || cm.want == Want::Any || !matches!(plan, Plan::Running { .. }) { return i; }
    let p = &c.now.me;
    if p.in_hitstun() || p.is_held() { return i; }

    let in_squat = p.status == *FIGHTER_STATUS_KIND_JUMP_SQUAT;
    if busy_kz(c, kz) > 0 && !in_squat && !matches!(cm.want, Want::Step | Want::Dash | Want::Air) { return i; }
    let m = data::get(cm.mv);

    if c.parried && p.can_act && p.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE && p.facing * cm.facing >= 0.0 { kz.state_streak = (frame, 0); return i; }

    if cm.mv == K::Usmash && p.grounded && !in_squat && !p.in_shield { kz.state_streak = (frame, 0); return i; }

    if cm.mv == K::WingsAir && p.grounded && !in_squat && !p.in_shield { kz.state_streak = (frame, 0); return i; }

    let dropped = p.status == *FIGHTER_STATUS_KIND_GUARD_OFF && matches!(cm.want, Want::Stand | Want::Walk | Want::Ground | Want::Special);
    let state_ok = dropped || state_is(cm.want, p);

    let turned = matches!(cm.want, Want::Stand | Want::Walk | Want::Crouch) && m.kind != data::Kind::Air
        && !matches!(m.how, data::How::Cmd) && p.facing * cm.facing < 0.0;
    if state_ok && !turned { kz.state_streak = (frame, 0); return i; }

    let (last, so_far) = kz.state_streak;
    let streak = if frame.saturating_sub(last) <= STATE_STREAK_FRAMES { so_far + 1 } else { 1 };
    kz.state_streak = (frame, streak);

    if streak >= 3 && matches!(cm.mv, K::Ewgf | K::Wgf) { kz.ewgf_block_until = frame + 10; }
    if streak >= 3 && !matches!(cm.mv, K::Ewgf | K::Wgf) {
        kz.state_streak = (frame, 0);
        crate::log!("[kazuyabot] f{} contrôle d'état ignoré (3 plans de suite annulés) : {} part quand même, Kazuya est : {} (voulu : {}{})",
                    frame, m.name, cmd::status_name(p.status), cm.want.name(), if turned { ", face à lui" } else { "" });
        return i;
    }
    kz.stats.cancelled += 1;
    kz.state_cancels += 1;
    if kz.state_cancels <= 40 {
        crate::log!("[kazuyabot] f{} plan annulé avant son input : {} demande Kazuya {}{}, il est : {} -> aucun bouton, nouvelle décision",
                    frame, m.name, cm.want.name(), if turned { " face à lui (il lui tourne le dos)" } else { "" }, cmd::status_name(p.status));
    }
    if cm.read { kz.read_cooldown = frame + 2; }

    let keep_crouch = cm.want == Want::Crouch && p.grounded
        && [*FIGHTER_STATUS_KIND_SQUAT, *FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO].contains(&p.status);
    let lat = kz.latency() as u64;
    if lat >= 3 && !keep_crouch { kz.settle_until = frame + lat; }
    kz.commit = None;
    kz.watch = None;
    kz.gate = None;
    kz.cmd.cancel();
    *plan = Plan::Idle;
    if keep_crouch { return BotInput { stick_y: -127, ..n() }; }

    BotInput { stick_x: i.stick_x.clamp(-64, 64), ..n() }
}

fn first_commit(steps: &[Step]) -> Option<u32> {
    let mut t = 0u32;
    for s in steps {
        let (n, i) = match s { Step::Hold(n, i) | Step::Track(n, i) | Step::Aim(n, i, _) | Step::Chase(n, i, _, _) | Step::Under(n, i, _, _, _) => (*n, *i), Step::NairWhen(n, _, _, _) => (*n, BotInput { attack: true, ..BotInput::NEUTRAL }) };
        if i.jump || i.attack || i.special || i.grab || i.shield || i.cstick_x != 0 || i.cstick_y != 0 || i.stick_y < -60 { return Some(t); }
        t += n;
    }
    None
}

fn react(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, what: &'static str, steps: Vec<Step>) -> BotInput {
    kz.situ_enter(what, c.now.frame_count);
    kz.sits.note(what);
    if kz.last_reason != Some(what) {
        crate::log!("[kazuyabot] f{} {} (distance {:.0})", c.now.frame_count, what, c.now.distance_x());
        kz.last_reason = Some(what);
    }
    kz.commit = None;
    *plan = Plan::seq(steps, toward(c), false).replan_on_hit();
    phases::run_plan(plan, c.f).unwrap_or_default()
}

fn learn_calibration(c: &Ctx, kz: &mut KzBrain) {
    if kz.calib_pending.is_empty() { return; }
    let pending = std::mem::take(&mut kz.calib_pending);
    for (id, grounded, pct_after, hs) in pending {
        let m = data::get(id);

        if data::sweet(id).is_some() || data::late(id, 99).is_some() { continue; }
        let hit = if grounded { m.hit_g } else { m.hit_a };
        if hit.damage <= 0.0 && hit.bkb <= 0.0 { continue; }
        let dmg = hit.damage * crate::brain::physics::ONE_V_ONE_DAMAGE * if kz.rage { ks::RAGE_DAMAGE } else { 1.0 };
        let pre = (pct_after - dmg).max(0.0);

        let l = plan::launch(&hit, pre, &c.body, 1.0, grounded, 0.0, 1.0, kz.rage);
        if l.hitstun < 6 { continue; }

        let ratio = crate::brain::physics::nominal_hitstun(hs) / l.hitstun as f32;
        let (n, f) = kz.calib.learn(id, grounded, ratio);
        if kz.calib_logged < 20 && (n <= 2 || n % 5 == 0) {
            kz.calib_logged += 1;
            crate::log!("[kazuyabot] calibration : {} à {:.0} % ({}) : hitstun lu {:.0} f, modèle {} f -> facteur {:.2} ({} mesures)",
                        m.name, pct_after, if grounded { "au sol" } else { "en l'air" }, hs, l.hitstun, f, n);
        }
    }
}

const PLAT_DOWN_MAX: i8 = -84;
const PLAT_DOWN_STEP: i16 = 20;
fn platform_down(c: &Ctx, kz: &mut KzBrain, mut i: BotInput) -> BotInput {
    let p = &c.now.me;
    let w = c.world();
    let on_plat = p.grounded && w.plats[..w.n_plats.min(4)].iter().any(|&(py, x0, x1)| (p.pos_y - py).abs() < 1.5 && p.pos_x >= x0 - 1.0 && p.pos_x <= x1 + 1.0);

    if on_plat {
        if kz.commit.is_some() {
            if i.stick_y < PLAT_DOWN_MAX { let k = (PLAT_DOWN_MAX as f32 / i.stick_y as f32).max(0.7); i.stick_x = (i.stick_x as f32 * k) as i8; i.stick_y = PLAT_DOWN_MAX; }
        } else { (i.stick_x, i.stick_y) = plat_ramp(kz.plat_prev_y, i.stick_x, i.stick_y); }
    }
    kz.plat_prev_y = i.stick_y;
    i
}

pub fn plat_ramp(prev_y: i8, x: i8, y: i8) -> (i8, i8) {
    let floor = (prev_y as i16 - PLAT_DOWN_STEP).max(PLAT_DOWN_MAX as i16) as i8;
    if y >= floor || y >= 0 { return (x, y); }

    let k = (floor as f32 / y as f32).max(0.7);
    ((x as f32 * k) as i8, floor)
}

fn auto_fastfall(c: &Ctx, kz: &mut KzBrain, plan: &Plan, mut i: BotInput) -> BotInput {
    let p = &c.now.me;
    let frame = c.now.frame_count;
    let busy_input = i.jump || i.attack || i.special || i.shield || i.grab || i.cstick_x != 0 || i.cstick_y != 0;
    if p.grounded || p.in_hitstun() || p.at_ledge || p.is_held() || matches!(plan, Plan::Running { .. }) || busy_input { return i; }
    if c.stage.offstage(p.pos_x, p.pos_y) || p.speed_y > -0.05 || p.speed_y < -(ks::FAST_FALL - 0.2) { return i; }
    let Some(fl) = c.world().floor_at(p.pos_x, p.pos_y) else { return i };
    if p.pos_y - fl < 6.0 { return i; }

    if frame.saturating_sub(kz.ff_tap) <= 1 || kz.ff_tap == 0 || frame > kz.ff_tap + 40 {
        if kz.ff_tap == 0 || frame > kz.ff_tap + 40 { kz.ff_tap = frame; }
        i.stick_x = 0;
        i.stick_y = -127;
    }
    i
}

fn dunk_block_log(c: &Ctx) {
    use std::sync::Mutex;
    static ST: Mutex<Option<(u64, f32, Option<u64>, Option<u64>)>> = Mutex::new(None);
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    let Ok(mut st) = ST.lock() else { return };
    if let Some((at, h, kf, of)) = *st {
        let kf = kf.or(((me.can_act && me.status != *FIGHTER_STATUS_KIND_GUARD_DAMAGE) || me.status == *FIGHTER_STATUS_KIND_WAIT).then_some(frame));
        let of = of.or((o.can_act && o.grounded).then_some(frame));
        if let (Some(k), Some(t)) = (kf, of) {
            crate::log!("[kazuyabot] f{} MESURE Power Dunk sur mon bouclier : Terry {:+.0} au-dessus au contact : lui libre {} f après, moi {} f après -> avantage {} de {} f",
                        frame, h, t - at, k - at, if t > k { "à MOI" } else { "à LUI" }, (t as i64 - k as i64).abs());
            *st = None;
        } else if frame > at + 90 || frame < at { *st = None; } else { *st = Some((at, h, kf, of)); }
        return;
    }
    if me.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE && me.in_hitlag && DUNK_FALL.contains(&o.motion) && c.mu.name.eq_ignore_ascii_case("terry") {
        *st = Some((frame, o.pos_y - me.pos_y, None, None));
    }
}

pub const LEDGE_REACT: u64 = 15;

pub fn ledge_react_ok(c: &Ctx) -> bool {
    use std::sync::atomic::{AtomicU64, AtomicI32, Ordering::Relaxed};
    static ST: AtomicI32 = AtomicI32::new(-1);
    static SINCE: AtomicU64 = AtomicU64::new(0);
    static SEEN: AtomicU64 = AtomicU64::new(0);
    let o = &c.now.opponent;
    let frame = c.now.frame_count;
    let cliff = [*FIGHTER_STATUS_KIND_CLIFF_CLIMB, *FIGHTER_STATUS_KIND_CLIFF_ESCAPE, *FIGHTER_STATUS_KIND_CLIFF_ATTACK,
                 *FIGHTER_STATUS_KIND_CLIFF_JUMP1, *FIGHTER_STATUS_KIND_CLIFF_JUMP2].contains(&o.status);
    if !cliff { ST.store(-1, Relaxed); return true; }

    let last = SEEN.swap(frame, Relaxed);
    if ST.load(Relaxed) != o.status || frame < last || frame > last + 2 {

        let same_jump = ST.load(Relaxed) == *FIGHTER_STATUS_KIND_CLIFF_JUMP1 && o.status == *FIGHTER_STATUS_KIND_CLIFF_JUMP2 && frame <= last + 2;
        ST.store(o.status, Relaxed);
        if !same_jump { SINCE.store(frame, Relaxed); crate::log!("[kazuyabot] f{} ledgetrap : son option de rebord commence : réponse dans {} frames (temps de réaction)", frame, LEDGE_REACT); }
    }
    frame >= SINCE.load(Relaxed) + LEDGE_REACT
}

pub fn decide(c: &Ctx, kz: &mut KzBrain, op: &mut OpponentModel, me_mix: &mut SelfModel, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    let i0 = decide_raw(c, kz, op, me_mix, plan, rng);

    let mut i = net_tilt(c, kz, i0);

    if let Some(j) = dunk_parry(c, kz) { return net_tilt(c, kz, j); }

    if let Some(j) = bk_offstage_dodge(c, kz) { i = j; *plan = Plan::Idle; }
    let me = &c.now.me;
    if i.shield && !me.grounded && !me.at_ledge && me.pos_y < 15.0 && c.stage.offstage(me.pos_x, me.pos_y) && me.status != *FIGHTER_STATUS_KIND_ESCAPE_AIR {
        let to_stage = (c.stage.center() - me.pos_x).signum();
        let recovery_dodge = i.stick_y > 20 && (i.stick_x as f32) * to_stage > 20.0;
        if !recovery_dodge {
            use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
            static SAID: AtomicU64 = AtomicU64::new(0);
            let frame = c.now.frame_count;
            if SAID.swap(frame, Relaxed) + 30 < frame || SAID.load(Relaxed) < 30 {
                crate::log!("[kazuyabot] f{} AIRDODGE REFUSÉ hors de la scène (hauteur {:.0}, raison : {}) : il coûterait le retour ; la recovery continue", frame, me.pos_y, kz.last_reason.unwrap_or("?"));
            }
            i.shield = false;
            if matches!(plan, Plan::Running { .. }) { *plan = Plan::Idle; }

            i.stick_x = (to_stage * 100.0) as i8; i.stick_y = i.stick_y.max(0);
        }
    }
    i
}

fn bk_offstage_dodge(c: &Ctx, kz: &mut KzBrain) -> Option<BotInput> {
    const BK: [u64; 3] = [0x10d0840804, 0x1451318744, 0x1282644000];
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if !c.mu.name.eq_ignore_ascii_case("terry") { return None; }
    let to_stage = (c.stage.center() - me.pos_x).signum();
    let dodge = BotInput { shield: true, ..st(to_stage * 0.8, 0.5) };
    if kz.bk_dodge_at != 0 && frame <= kz.bk_dodge_at + 1 { return Some(dodge); }
    if me.grounded || me.at_ledge || me.in_hitstun() || me.is_held() || !c.stage.offstage(me.pos_x, me.pos_y) { return None; }
    if kz.my_airdodge_used || me.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR || !(me.jumps_left > 0 || kz.wings_ok) { return None; }
    if !BK.contains(&o.motion) || o.in_hitstun() { return None; }
    let dx = me.pos_x - o.pos_x;
    let coming = o.speed_x * dx.signum();
    if coming < 1.0 || (o.pos_y - me.pos_y).abs() > 16.0 { return None; }

    let eta = ((dx.abs() - 8.0).max(0.0) / coming.max(1.0)).ceil();
    let lat = kz.latency() as f32;
    if eta > lat + 4.0 || frame < kz.bk_dodge_at + 40 { return None; }
    kz.bk_dodge_at = frame;
    kz.sits.note("airdodge sur son Burn Knuckle hors scène");
    kz.last_reason = Some("airdodge sur son Burn Knuckle hors scène");
    crate::log!("[kazuyabot] f{} BURN KNUCKLE hors de la scène : il arrive dans {:.0} f (lui à {:+.0},{:+.0}) : AIRDODGE vers le rebord", frame, eta, o.pos_x - me.pos_x, o.pos_y - me.pos_y);
    Some(dodge)
}
fn dunk_parry(c: &Ctx, kz: &mut KzBrain) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if c.parried { kz.dunk_parry_until = 0; return None; }
    if frame < kz.dunk_parry_until && !me.in_hitstun() { return Some(n()); }
    if !me.grounded || me.in_hitstun() || me.is_held() { return None; }
    let guarding = me.in_shield || me.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE;
    if !guarding { return None; }
    let d = power_dunk(c)?;

    let fall = Dunk { t_dunk: d.t_dunk, dir: d.dir, x0: d.x0, y0: d.y0, rise: None };
    let eta = dunk_hits(&fall, &|_t| (me.pos_x, me.pos_y))?;
    let lat = kz.latency() as f32;
    let stun = if me.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE || me.shield_stun { me.lag_left as f32 } else { 0.0 };

    let g = eta - lat.max(stun) + 1.0;
    if (0.5..=3.0).contains(&g) && frame > kz.dunk_parry_at + 40 {
        kz.dunk_parry_at = frame;
        kz.dunk_parry_until = frame + 5;
        crate::log!("[kazuyabot] f{} PARRY du Power Dunk : bouclier lâché pour sa descente (contact dans {:.0} f, frame {:.0} du relâchement ; lui à {:+.0},{:+.0})",
                    frame, eta, g, o.pos_x - me.pos_x, o.pos_y - me.pos_y);
        return Some(n());
    }

    if frame > kz.dunk_parry_at + 40 { return Some(BotInput { shield: true, ..n() }); }
    None
}
fn decide_raw(c: &Ctx, kz: &mut KzBrain, op: &mut OpponentModel, me_mix: &mut SelfModel, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    dunk_block_log(c);
    kz.me_grounded_now = c.now.me.grounded && c.now.me.status != *FIGHTER_STATUS_KIND_JUMP_SQUAT;
    kz.stage_edges = (c.stage.edge_left, c.stage.edge_right);
    kz.stage_id = c.stage.id;
    kz.cur_frame = c.now.frame_count;
    kz.opp_reach = op.attack_range;
    kz.opp_land_aerial = if op.landing.samples >= 4 { op.landing.probabilities().get(1).copied().unwrap_or(-1.0) } else { -1.0 };
    kz.opp_ad_escape = if op.escape.samples >= 6 { op.escape.probabilities().iter().take(4).sum() } else { 0.0 };
    {
        let me = &c.now.me;
        let ahead = if me.facing >= 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
        kz.rd_risky = kz.rage && ahead < 30.0 && c.stance.stock_lead <= 0;
    }

    if let Some((t0, px, py)) = kz.ferps_pred {
        let o = &c.now.opponent;
        if c.now.frame_count > t0 + 150 { kz.ferps_pred = None; }

        else if kz.last_hit_at > t0 + 2 { kz.ferps_pred = None; }
        else if o.speed_y <= 0.0 && kz.ferps_prev_oy >= py && o.pos_y <= py + 0.5 {
            let err = (o.pos_x - px).clamp(-10.0, 10.0);
            let sid = c.stage.id;
            let (m, n) = match kz.ferps_xerr.iter_mut().find(|r| r.0 == sid) {
                Some(r) => { let n = (r.2 + 1).min(20); r.1 += (err - r.1) / n as f32; r.2 = n; (r.1, n) }
                None => { kz.ferps_xerr.push((sid, err, 1)); (err, 1) }
            };
            crate::log!("[kazuyabot] f{} Ferps apprise : prévu x{:.0}, réel x{:.0} (écart {:+.1}) -> correction sur cette map {:+.1} ({} mesures)", c.now.frame_count, px, o.pos_x, err, m, n);
            kz.ferps_pred = None;
            kz.save();
        }
    }
    kz.ferps_prev_oy = c.now.opponent.pos_y;
    crate::input::LAT_NOW.store(kz.latency() as u32, std::sync::atomic::Ordering::Relaxed);
    { let lab = crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed);
      crate::brain::kz::FERPS_J_SHIFT.store(kz.ferps_shift_for(c.stage.id, lab), std::sync::atomic::Ordering::Relaxed); }
    kz.situ_tick(c.now.me.in_hitstun(), c.now.frame_count);
    sits_tick(c, kz);
    net_evidence(c, kz);

    if let Some((k, at)) = kz.def_pending {
        let f = c.now.frame_count;
        if k == 9 && c.now.me.shield_stun && f <= at + 40 { kz.def_stats[9].0 += 1; kz.def_pending = None; }
        else if c.now.me.in_hitstun() && f <= at + 40 {
            kz.def_stats[k as usize].0 += 1; kz.def_stats[k as usize].1 += 1; kz.def_pending = None;
            crate::log!("[kazuyabot] f{} défense : ce choix s'est fait punir (il s'en souvient contre lui)", f);
        } else if f > at + 40 { kz.def_stats[k as usize].0 += 1; kz.def_pending = None; }
    }
    learn_calibration(c, kz);

    if c.now.frame_count == kz.gates_done_at + 1 {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let dx = o.pos_x - me.pos_x;
        if me.grounded && !me.in_hitstun() && dx.abs() > 25.0 && dx.abs() < 110.0 && (o.pos_y - me.pos_y).abs() < 30.0 && !o.in_shield {
            let dir = dx.signum();
            let mut steps = Vec::new();
            if me.facing * dir < 0.0 { steps.push(Step::Hold(2, BotInput::stick(dir * 0.35, 0.0))); steps.push(Step::Hold(1, n())); }
            steps.push(Step::Hold(1, BotInput { special: true, ..n() }));
            steps.push(Step::Hold(30, n()));
            *plan = Plan::absolute(steps, false);
            crate::log!("[kazuyabot] f{} après le Gates of Hell : Devil Blaster vers lui (à {:.0}), il couvre ses options", c.now.frame_count, dx.abs());
            return phases::run_plan(plan, c.f).unwrap_or_default();
        }
    }

    {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let frame = c.now.frame_count;
        let sent = kz.btn_sent_at <= frame && kz.btn_sent_at + 2 >= frame;
        let calm = !me.in_hitstun() && !me.at_ledge && !c.stage.offstage(me.pos_x, me.pos_y) && !o.in_hitstun() && !o.frozen && !o.is_held() && !o.is_lying()
            && !o.at_ledge && !c.stage.offstage(o.pos_x, o.pos_y) && !c.stance.opp_invincible;
        if sent || frame < 5 { kz.idle_neutral = 0; }
        else if calm { kz.idle_neutral = kz.idle_neutral.saturating_add(1); }
        else { kz.idle_neutral = kz.idle_neutral.min(60); }

        if kz.idle_neutral == 480 && !kz.in_bench {
            crate::log!("[kazuyabot] f{} ANOMALIE : 8 s de neutral calme sans un seul coup envoyé | moi {} à x{:.0}, lui {} à {:.0} (lag {}, bouclier {}) | dernière raison : {}", frame,
                        cmd::status_name(me.status), me.pos_x, cmd::status_name(o.status), c.now.distance_x(), o.lag_left, o.in_shield, kz.last_reason.unwrap_or("-"));
        }
    }

    nair_resync(c, kz, plan);

    if let Some(i) = confirm_step(c, kz, plan) { me_mix.track_hits(c.now); return reader_gate(c, kz, i); }

    let (fake_now, fake_f, faked);
    let c = if shield_in_flight(c, kz) {
        let raise = |f: &Frame| { let mut g = *f; g.me.in_shield = true; g.me.status = *FIGHTER_STATUS_KIND_GUARD; g.me.can_act = true; g.me.shield_stun = false; g };
        fake_now = raise(c.now); fake_f = raise(c.f);
        faked = Ctx { stance: c.stance, f: &fake_f, now: &fake_now, mu: c.mu, stage: c.stage, body: c.body, opp_airdodge_used: c.opp_airdodge_used,
                      parried: c.parried, opp_moves: c.opp_moves };
        &faked
    } else { c };
    let mut i = decide_inner(c, kz, op, me_mix, plan, rng);

    if i.stick_y < 0 && !i.attack && !i.special && !i.jump && kz.commit.is_none() && !matches!(plan, Plan::Running { .. }) && ferps_window(c, kz) {
        if kz.last_reason != Some("ferps : pas accroupi") {
            crate::log!("[kazuyabot] f{} Ferps possible après l'EWGF : je reste debout (pas accroupi : le RAR doit pouvoir partir)", c.now.frame_count);
            kz.last_reason = Some("ferps : pas accroupi");
        }
        i.stick_y = 0;
    }

    if !matches!(plan, Plan::Running { is_combo: true, .. }) && !c.now.opponent.in_hitstun() { phys_links_step(c, kz); }
    i = unstick(c, kz, plan, rng, i);
    i = state_gate(c, kz, plan, i);
    i = gate_623(c, kz, plan, i);
    i = reader_gate(c, kz, i);
    i = gate_crouch(c, kz, i);

    if me_mix.tech_press.is_none() { i = auto_fastfall(c, kz, plan, i); }
    i = platform_down(c, kz, i);

    let p = &c.now.me;
    let combo = matches!(plan, Plan::Running { is_combo: true, .. });
    let command = i.stick_y < -60 || kz.ctx == Some(ICtx::Step);
    if p.grounded && p.pos_y.abs() < 1.0 && !combo && !i.jump && !plan.is_offstage_ok() && !command {
        let x = i.stick_x as f32 / 127.0;
        let to_edge = if x < 0.0 { p.pos_x - c.stage.edge_left } else { c.stage.edge_right - p.pos_x };
        if x.abs() > 0.45 && to_edge < 8.0 { i.stick_x = 0; }
    }

    let guard = [*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_DAMAGE].contains(&p.status);

    let frame = c.now.frame_count;

    let dash_now = [*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_TURN_DASH].contains(&p.status) && p.motion_frame <= 3.0;
    if i.shield && !guard && p.grounded && (frame.saturating_sub(kz.flick_at) <= FLICK_WINDOW || dash_now) {
        i.shield = false; i.stick_x = 0; i.stick_y = 0;
    }

    let quiet = !i.jump && !i.special && !i.attack && !i.grab && i.cstick_x == 0 && i.cstick_y == 0;

    let parry_free = c.parried && p.can_act && p.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE;
    if guard && !parry_free && !i.shield && quiet && (i.stick_x.unsigned_abs() > 30 || i.stick_y < -30) {
        i.stick_x = 0;
        if i.stick_y < -30 { i.stick_y = 0; }
    }

    i = release_guard(i, quiet && p.grounded, frame, kz.shield_sent_at, kz.shield_sent_from);

    if let Some(cm) = kz.commit {
        if cm.mv == K::Bair && !p.grounded && i.cstick_x != 0 && (i.cstick_x as f32) * p.facing > 0.0 && kz.last_reason != Some("bair sorti en fair") {
            kz.last_reason = Some("bair sorti en fair");
            crate::log!("[kazuyabot] f{} DEMI-TOUR RATÉ : le bair part face à lui (il sortira en fair) | Kazuya x{:.0} y{:.0}, lui x{:.0} y{:.0}", frame, p.pos_x, p.pos_y, c.now.opponent.pos_x, c.now.opponent.pos_y);
        }
    }

    if kz.ctx == Some(ICtx::Step) { kz.cd_seen_at = frame; }
    let squat = [*FIGHTER_STATUS_KIND_SQUAT, *FIGHTER_STATUS_KIND_SQUAT_WAIT].contains(&p.status);

    let idle = kz.cd_run.is_none() && kz.commit.is_none() && kz.gate.is_none() && !matches!(plan, Plan::Running { .. }) && frame >= kz.motion_lock;
    if idle && quiet && p.grounded && squat && kz.cd_seen_at != 0 && frame <= kz.cd_seen_at + 20 && i.stick_y < -100 && i.stick_x.unsigned_abs() < 30 && !i.shield {
        i.stick_x = if p.facing >= 0.0 { -90 } else { 90 };
        i.stick_y = -90;
    }

    let wings = i.special && i.stick_y > 60 && i.stick_x.unsigned_abs() < 60;
    let recovering = c.stage.offstage(p.pos_x, p.pos_y) || p.at_ledge;
    let planned_wings = kz.watch.map_or(false, |w| matches!(w.mv, K::Wings | K::WingsAir));
    if wings && !recovering && !planned_wings && p.grounded && c.now.opponent.lag_left == 0 && !c.now.opponent.in_hitstun() {
        i.special = false; i.stick_y = 0;
    }
    i
}

pub(crate) fn shield_in_flight(c: &Ctx, kz: &KzBrain) -> bool {
    let me = &c.now.me;
    let frame = c.now.frame_count;
    kz.shield_sent_at != 0 && frame > kz.shield_sent_from && frame < kz.shield_sent_from + kz.latency() as u64
        && me.grounded && !me.in_shield && !me.in_hitstun() && !me.is_held() && me.status != *FIGHTER_STATUS_KIND_JUMP_SQUAT && busy(me) == 0
}

pub fn release_guard(mut i: BotInput, applies: bool, frame: u64, sent_at: u64, sent_from: u64) -> BotInput {
    if !applies || i.shield || sent_at == 0 || frame <= sent_at { return i; }
    let since = frame - sent_at;
    let held = sent_at.saturating_sub(sent_from) + 1;
    if since <= 1 + 4u64.saturating_sub(held) && (i.stick_x.unsigned_abs() > 30 || i.stick_y < -30) {
        i.stick_x = 0;
        if i.stick_y < -30 { i.stick_y = 0; }
    }
    i
}

fn unstick(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, rng: &mut Rng, i: BotInput) -> BotInput {
    let (p, o) = (&c.now.me, &c.now.opponent);
    let silent = !i.jump && !i.special && !i.attack && !i.grab && !i.shield && i.cstick_x == 0 && i.cstick_y == 0
        && i.stick_x.unsigned_abs() < 20 && i.stick_y.unsigned_abs() < 20;
    let free = p.grounded && !p.in_hitstun() && busy(p) == 0 && !p.at_ledge && !matches!(plan, Plan::Running { .. });
    let calm = !o.in_hitstun() && !o.frozen && o.lag_left == 0 && !c.stance.opp_invincible && !kz.in_bench;
    if !(silent && free && calm) { kz.idle_frames = 0; return i; }
    kz.idle_frames += 1;
    if kz.idle_frames < 30 { return i; }
    kz.idle_frames = 0;
    let frame = c.now.frame_count;
    crate::log!("[kazuyabot] f{} garde-fou : 30 frames sans rien faire ({}, lui à {:+.0},{:+.0}) : je bouge",
                frame, cmd::status_name(p.status), o.pos_x - p.pos_x, o.pos_y - p.pos_y);
    let range = ewgf_range(kz);
    let d = c.now.distance_x();

    let teeter = [*FIGHTER_STATUS_KIND_OTTOTTO, *FIGHTER_STATUS_KIND_OTTOTTO_WAIT].contains(&p.status);
    if teeter { kz.gap_block = frame + 600; }
    if d > range + 8.0 && frame >= kz.gap_block {
        let target = (o.pos_x - toward(c) * range * 0.9).clamp(c.stage.edge_left + 12.0, c.stage.edge_right - 12.0);
        return move_to(c, kz, plan, target, "garde-fou : approche");
    }

    if d <= range + 8.0 {
        if let Some(i) = try_now(c, kz, plan, &[K::Ewgf, K::CrouchJab, K::DFtilt1, K::Jab1], 20, 8, "garde-fou : il est à portée, j'engage") { return i; }
    }
    kz.dance_until = 0;
    space_dance(c, kz, plan, rng, true)
}

fn decide_inner(c: &Ctx, kz: &mut KzBrain, op: &mut OpponentModel, me_mix: &mut SelfModel, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    let now = c.now;
    let me = &now.me;
    let o = &now.opponent;

    if let Some(i) = phases::survival(c, op, me_mix, plan, rng, kz.latency()) { kz.cmd.cancel(); kz.commit = None; kz.cd_watch = None; return i; }

    if let Some(i) = second_nair_out(c, kz, plan) { return i; }

    if let Some(i) = dunk_defense(c, kz, plan) { return i; }
    if let Some(i) = air_defense(c, kz, plan) { return i; }
    if let Some(i) = wind_god_step(c, kz, plan) { return i; }
    if let Some(i) = jab12_followup(c, kz, plan) { return i; }
    if let Some(i) = ledge_cj_fall(c, kz, plan) { return i; }
    let past = (me.pos_x - c.stage.edge_right).max(c.stage.edge_left - me.pos_x);

    let combo_ok = o.in_hitstun() && kz.wings_ok && (o.pos_x - me.pos_x).abs() < 40.0 && (o.pos_y - me.pos_y).abs() < 40.0
        && ((past < 18.0 && me.pos_y > 10.0) || (me.jumps_left > 0 && past < 45.0 && me.pos_y > -15.0));
    if !me.grounded && !me.at_ledge && c.stage.offstage(me.pos_x, me.pos_y) && !plan.is_offstage_ok() && !combo_ok {
        *plan = Plan::Idle;
        kz.cmd.cancel();
        kz.commit = None;
        return recover(c, kz);
    }
    kz.last_recovery = None;

    if c.stance.opp_invincible && me.grounded && !me.in_hitstun() && busy(me) == 0 && !me.is_held() {

        if let Some(i) = urgent_projectile(c, kz, plan) { return i; }
        if let Some(i) = wave_guard(c, kz, plan) { return i; }
        let d = (o.pos_x - me.pos_x).abs();
        if kz.last_reason != Some("il est invulnérable (respawn) : je le fuis") {
            kz.last_reason = Some("il est invulnérable (respawn) : je le fuis");
            crate::log!("[kazuyabot] f{} il est invulnérable (respawn) : aucun coup, je garde 45 de distance", now.frame_count);
        }

        let closing = (-o.speed_x * toward(c)).max(0.0) * 10.0;
        if d < 26.0 + closing.min(24.0) + kz.lat_extra().saturating_sub(1) as f32 * 1.5 && (o.pos_y - me.pos_y).abs() < 34.0 && !c.stance.low_shield {
            if let Some(i) = dodge_grab(c) { return i; }

            if let Some(i) = net_contact(c, kz, plan) { return i; }
            if kz.last_reason != Some("respawn : il arrive, bouclier") {
                kz.last_reason = Some("respawn : il arrive, bouclier");
                crate::log!("[kazuyabot] f{} il est invulnérable et il arrive (distance {:.0}) : bouclier tenu, pas de fuite dos à lui", now.frame_count, d);
            }
            return BotInput { shield: true, ..n() };
        }
        if d < 45.0 {
            let away = if (me.pos_x - o.pos_x).abs() < 1.0 { (c.stage.center() - me.pos_x).signum() } else { (me.pos_x - o.pos_x).signum() };
            let room = if away > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };

            if room < 20.0 {
                if kz.last_reason != Some("respawn : dans le coin, je l'attends en garde") {
                    kz.last_reason = Some("respawn : dans le coin, je l'attends en garde");
                    crate::log!("[kazuyabot] f{} il est invulnérable et je suis dans le coin ({:.0} derrière moi) : pas de fuite vers lui, je l'attends en garde", now.frame_count, room);
                }
                return n();
            }
            return st(away, 0.0);
        }
        return n();
    }

    let on_plat = me.grounded && me.pos_y > 8.0 && busy(me) == 0 && !me.in_hitstun() && !me.in_shield;
    if on_plat && o.pos_y < me.pos_y - 12.0 && !o.in_hitstun() && !c.stance.opp_invincible && now.frame_count >= kz.plat_drop_at + 60
        && kz.commit.is_none() && !matches!(plan, Plan::Running { .. }) && (o.pos_x - me.pos_x).abs() < 70.0 {
        kz.plat_drop_at = now.frame_count;
        let dir = if (o.pos_x - me.pos_x).abs() < 1.0 { me.facing.signum() } else { (o.pos_x - me.pos_x).signum() };
        crate::log!("[kazuyabot] f{} sur la plateforme, lui en dessous : plat drop en crouch dash (CDC-DB : avant, bas, bas-avant, neutre, bas-arrière)", now.frame_count);
        kz.sits.note("plat drop en crouch dash");
        *plan = Plan::seq(vec![Step::Hold(1, st(1.0, 0.0)), Step::Hold(1, st(0.0, -1.0)), Step::Hold(1, st(1.0, -1.0)),
                               Step::Hold(1, n()), Step::Hold(4, st(-1.0, -1.0)), Step::Hold(2, n())], dir, false).replan_on_hit();
        return phases::run_plan(plan, c.f).unwrap_or_default();
    }

    if let Some(i) = dunk_ground(c, kz, plan) { return i; }
    let special = [*FIGHTER_STATUS_KIND_SPECIAL_LW, *FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_HI].contains(&o.status)
        || (own_special(o.status) && o.lag_left > 0);
    if special && !o.grounded && o.speed_y < 0.0 && me.grounded && !me.in_hitstun() && busy(me) == 0
        && (o.pos_x - me.pos_x).abs() < 30.0 && o.pos_y - me.pos_y > -2.0 && o.pos_y - me.pos_y < 50.0 {
        let away = if (me.pos_x - o.pos_x).abs() < 1.0 { (c.stage.center() - me.pos_x).signum() } else { (me.pos_x - o.pos_x).signum() };
        let room = if away > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };

        if let Some(i) = try_now(c, kz, plan, &[K::Ewgf], 20, 12, "EWGF dans son spécial qui tombe") {
            kz.sits.note("EWGF dans son spécial qui tombe");
            return i;
        }
        if kz.last_reason != Some("son spécial tombe sur moi") {
            kz.last_reason = Some("son spécial tombe sur moi");
            crate::log!("[kazuyabot] f{} il tombe sur moi en {} : pas encore d'EWGF qui le touche : je recule, puis je punis son atterrissage", now.frame_count, cmd::status_name(o.status));
        }
        kz.sits.note("recule devant son spécial qui tombe");
        return st(if room > 15.0 { away } else { -away }, 0.0);
    }

    if [*FIGHTER_STATUS_KIND_CATCH_WAIT, *FIGHTER_STATUS_KIND_CATCH_PULL, *FIGHTER_STATUS_KIND_CATCH_DASH_PULL].contains(&me.status) {
        return hold_grab(c, kz, plan);
    }
    kz.throw_done = false;

    if !(kz.cs_ewgf_at != 0 && now.frame_count < kz.cs_ewgf_at + 20 && kz.commit.map_or(false, |cm| cm.mv == K::Ewgf)) && !matches!(plan, Plan::Running { is_combo: true, .. }) {
        if let Some(i) = crack_shoot_ewgf(c, kz, plan) { return i; }
    }
    if let Some(i) = tether_defense(c, kz, plan) { return i; }
    if let Some(i) = urgent_projectile(c, kz, plan) { return i; }

    if let Some(i) = wave_guard(c, kz, plan) { return i; }

    if c.parried && me.grounded && !me.in_hitstun() {
        kz.shield_hold = 0; kz.shield_hit_at = 0; kz.keep_since = 0;

        {

            if now.frame_count > kz.parry_seen + 1 { kz.parry_key = (o.motion, o.motion_frame.max(0.0) as u64); }
            kz.parry_seen = now.frame_count;
        }

        let stunned = me.in_hitlag || ([*FIGHTER_STATUS_KIND_GUARD_DAMAGE, *FIGHTER_STATUS_KIND_GUARD_OFF, *FIGHTER_STATUS_KIND_GUARD].contains(&me.status) && !me.can_act);
        let launched = kz.parry_launch_at != 0 && now.frame_count >= kz.parry_launch_at && now.frame_count < kz.parry_launch_at + 40;
        if stunned && !launched {
            if kz.last_reason != Some("parry : j'attends d'être libre") {
                kz.last_reason = Some("parry : j'attends d'être libre");
                crate::log!("[kazuyabot] f{} PARRY : j'attends la fin de l'état « bouclier touché » (aucun bouton avant : il sortirait de travers), puis la punition", now.frame_count);
            }
            *plan = Plan::Idle; kz.commit = None; kz.watch = None; kz.cmd.cancel();
            return n();
        }

        {

            let other = o.motion != kz.parry_key.0 || (o.motion_frame.max(0.0) as u64) + 1 < kz.parry_key.1;
            let coming = other && o.lag_left > 0 && !o.in_hitstun() && o.grounded && now.distance_x() < 26.0
                && crate::brain::movedb::lookup(c.opp_moves, o.motion).map_or(false, |m| o.motion_frame < m.first as f32 - 0.5);
            if coming && !launched {
                if kz.last_reason != Some("parry : son coup suivant arrive, bouclier") {
                    kz.last_reason = Some("parry : son coup suivant arrive, bouclier");
                    crate::log!("[kazuyabot] f{} PARRY : son coup suivant arrive déjà (0x{:x}, frame {:.0}) : bouclier, parry à nouveau, la punition après", now.frame_count, o.motion, o.motion_frame);
                }
                *plan = Plan::Idle; kz.commit = None; kz.watch = None; kz.cmd.cancel();
                return BotInput { shield: true, ..n() };
            }
        }
        if !launched && kz.commit.is_none() && busy(me) == 0 && !matches!(plan, Plan::Running { is_combo: true, .. }) {
            let os = opp_now(c, kz);

            let free_in = os.actionable_in.saturating_sub(lag_overcount(o));
            let ok = |b: &KCand| b.hit_frame + 1 < free_in;
            let keep = |b: &KCand| b.value > 3.0 && ok(b) && (b.kills || !matches!(b.mv, K::Bair | K::Lsk | K::FlashPunch | K::Utilt12 | K::UFtiltFull | K::Dtilt
                                                                                  | K::Usmash | K::Dsmash | K::Fsmash | K::Grab | K::Gates | K::DashAttack));
            let kill = search_punish_keep(c, kz, &os, 1, None, Some(&|b: &KCand| keep(b) && b.kills));
            let ewgf_only = [K::Ewgf, K::Wgf];
            let ewgf = if kill.is_some() { None } else { search_punish_keep(c, kz, &os, 1, Some(&ewgf_only[..]), Some(&|b: &KCand| b.value > 0.0 && ok(b))) };

            let back = (o.pos_x - me.pos_x) * me.facing < 0.0;
            if back && me.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE {
                if kz.last_reason != Some("parry de dos : bouclier pour se retourner") {
                    kz.last_reason = Some("parry de dos : bouclier pour se retourner");
                    crate::log!("[kazuyabot] f{} PARRY de dos : une frame de bouclier pour se retourner, puis la punition", now.frame_count);
                }
                *plan = Plan::Idle; kz.cmd.cancel();
                return BotInput { shield: true, ..n() };
            }
            let other = if kill.is_some() || ewgf.is_some() { None } else { search_punish_keep(c, kz, &os, 1, None, Some(&keep)) };

            let grab = if kill.is_some() || ewgf.is_some() || o.in_shield { None } else {
                kz.parry_grab = true;
                let only_grab = [K::Grab];
                let g = search_punish_keep(c, kz, &os, 1, Some(&only_grab[..]), Some(&|b: &KCand| b.value > 0.0 && ok(b)));
                kz.parry_grab = false;
                g.filter(|g| o.percent < 80.0 || other.as_ref().map_or(true, |x| g.value > x.value))
            };
            let best = kill.or(ewgf).or(grab).or(other);
            if let Some(p) = best {
                crate::log!("[kazuyabot] f{} PARRY : punition : {} (contact dans {} f, il est libre dans {} f)", now.frame_count, data::get(p.mv).name, p.hit_frame, os.actionable_in);
                kz.sits.note("parry > punition");
                kz.parry_launch_at = now.frame_count;
                return launch(c, kz, plan, &p, "PARRY : punition", None);
            } else {
                if kz.last_reason != Some("parry : rien à temps") {
                    kz.last_reason = Some("parry : rien à temps");
                    crate::log!("[kazuyabot] f{} PARRY : aucune punition n'arrive à temps (il est libre dans {} f, à {:.0}) : bouclier gardé (le relâcher = 11 frames à découvert)", now.frame_count, free_in, now.distance_x());
                }

                if free_in <= 14 && now.distance_x() < 26.0 && o.grounded {
                    *plan = Plan::Idle; kz.cmd.cancel();
                    return BotInput { shield: true, ..n() };
                }
            }
        }
    }

    let parry_go = c.parried && kz.commit.is_some();
    if now.frame_count < kz.shield_hold && o.grounded && !attacking(o.status) && !special_live(c) && projectile_threat(c, kz).is_none() { kz.shield_hold = 0; }

    if me.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE { kz.shield_hit_at = now.frame_count; }
    let since_hit = now.frame_count.saturating_sub(kz.shield_hit_at);

    let his_lag = o.lag_left > 4 || terry_chain_lag(c).is_some();

    const TERRY_CHAIN: [u64; 3] = [0xa18b4d5e5, 0x99c52257e, 0x9055b74c4];
    if kz.shield_hit_at > 0 && since_hit <= 16 && !c.parried && me.grounded && !me.in_hitstun() && o.grounded
        && TERRY_CHAIN.contains(&o.motion) && (o.pos_x - me.pos_x).abs() < 22.0
        && [*FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD_DAMAGE].contains(&me.status)
        && kz.commit.is_none() && !matches!(plan, Plan::Running { .. }) {
        if kz.last_reason != Some("son dtilt / jab bloqué : bouclier tenu pour le coup suivant") {
            kz.last_reason = Some("son dtilt / jab bloqué : bouclier tenu pour le coup suivant");
            crate::log!("[kazuyabot] f{} son dtilt / jab bloqué à {:.0} : bouclier tenu 16 frames (il l'annule en jab / dtilt)", now.frame_count, (o.pos_x - me.pos_x).abs());
        }
        return BotInput { shield: true, ..n() };
    }
    if kz.shield_hit_at > 0 && since_hit <= 20 && me.grounded && !me.in_hitstun() && o.grounded && !his_lag {
        let known = op.pressure.samples >= 4;
        let pp = if known { op.pressure.probabilities() } else { vec![0.4, 0.4, 0.1, 0.1] };
        let dxo = (o.pos_x - me.pos_x).abs();
        let hold = if known && pp[0] >= 0.5 { 12 } else if !known { 8 } else { 0 };

        let in_guard = [*FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_ON].contains(&me.status);
        if since_hit <= hold && dxo < 30.0 && in_guard && kz.commit.is_none() && !matches!(plan, Plan::Running { .. }) {
            let why: &'static str = if known { "bourrin : j'attends son 2e coup" } else { "setplay sans info : bouclier gardé" };
            if kz.last_reason != Some(why) {
                kz.last_reason = Some(why);
                if known { crate::log!("[kazuyabot] f{} il est BOURRIN ({:.0} % il retape après mon bouclier) : je garde le bouclier pour son 2e coup, moins safe", now.frame_count, pp[0] * 100.0); }
                else { crate::log!("[kazuyabot] f{} setplay (il a tapé mon bouclier, pas encore d'info sur lui) : je garde le bouclier : s'il retape je punis, s'il reshield je grab", now.frame_count); }
            }
            *plan = Plan::Idle; kz.commit = None;
            return BotInput { shield: true, ..n() };
        }
        let he_waits = o.in_shield || (!attacking(o.status) && o.speed_x.abs() < 0.3);
        if ((known && pp[1] + pp[3] >= 0.55) || (!known && he_waits)) && dxo < 18.0 && !attacking(o.status) && kz.last_reason != Some("patient : grab") {
            if let Some(i) = try_now(c, kz, plan, &[K::Grab], 10, 2, "il est PATIENT (il reshield après avoir tapé mon bouclier) : grab") {
                kz.last_reason = Some("patient : grab");
                return i;
            }
        }
    }
    if now.frame_count < kz.shield_hold && me.grounded && !me.in_hitstun() && !o.in_hitstun() {
        *plan = Plan::Idle; kz.commit = None; kz.cmd.cancel();
        return BotInput { shield: true, ..n() };
    }

    if kz.on_shield_at > 0 && now.frame_count >= kz.on_shield_at + 1 && now.frame_count <= kz.on_shield_at + 14 && me.grounded && busy(me) == 0
        && !me.in_hitstun() && o.grounded && (o.pos_x - me.pos_x).abs() < 26.0 && !kz.in_bench {
        kz.on_shield_at = 0;
        const OPTS: [&str; 4] = ["après mon coup sur son bouclier : bouclier", "après mon coup sur son bouclier : recul",
                                 "après mon coup sur son bouclier : je retape", "après mon coup sur son bouclier : grab"];
        let mut w = [0.35f32, 0.30, 0.20, 0.15];

        if op.oos.samples >= 3 {
            let q = op.oos.probabilities();
            w[0] += 0.6 * (q[1] + q[2]);
            w[1] += 0.6 * q[0] + 0.3 * (q[3] + q[4]);
            w[3] += 0.8 * q[5];
            w[2] += 0.2 * q[5];
        }
        for (i, nm) in OPTS.iter().enumerate() { if let Some(r) = kz.sits.rate_now(nm) { w[i] *= 0.4 + 1.2 * r; } }
        let h = &kz.after_shield_hist;
        if h.len() >= 2 && h[h.len() - 1] == h[h.len() - 2] { w[h[h.len() - 1] as usize] = 0.0; }
        let tot: f32 = w.iter().sum();
        let mut r = rng.f32() * tot.max(1e-3);
        let mut k = 0usize;
        for (i, x) in w.iter().enumerate() { if r < *x { k = i; break; } r -= x; k = i; }
        kz.after_shield_hist.push(k as u8);
        if kz.after_shield_hist.len() > 6 { kz.after_shield_hist.remove(0); }
        kz.sits.note(OPTS[k]);
        crate::log!("[kazuyabot] f{} {} (rythme varié : derniers {:?})", now.frame_count, OPTS[k], kz.after_shield_hist);
        match k {
            0 => { kz.shield_hold = now.frame_count + 14; return BotInput { shield: true, ..n() }; }
            1 => { return react(c, kz, plan, "après mon coup sur son bouclier : recul", vec![Step::Hold(1, st(-1.0, 0.0)), Step::Hold(10, n())]); }
            3 => { if let Some(i) = try_now(c, kz, plan, &[K::Grab], 10, 2, "après mon coup sur son bouclier : grab") { return i; } }
            _ => { kz.last_engage = 0; }
        }
    }

    if me.grounded && !o.in_hitstun() && !o.frozen && !o.is_held() && (attacking(o.status) || special_live(c) || special_startup(c, kz).is_some()) && busy(me) == 0 && !parry_go {
        if let Some(i) = block_on_reaction(c, kz, plan) { return i; }
    }

    ferps_di_check(c, kz, plan);
    dash_ewgf_verify(c, kz);

    if kz.ferps_land.is_none() && kz.ferps_ff && c.now.me.grounded {
        if let Some(i) = ewgf_landing_buffer(c, kz, plan) { return i; }
    }

    if let Some(i) = jab_reset_followup(c, kz, plan) { return i; }

    if let Some(i) = cdloop::step(c, kz, plan) { return i; }

    if now.frame_count < kz.motion_lock && matches!(plan, Plan::Running { .. }) && !me.in_hitstun() {
        if let Some(i) = phases::run_plan(plan, c.f) { return i; }
    }

    if let Some(i) = recheck(c, kz, plan) { return i; }

    if now.frame_count < kz.settle_until && !me.in_hitstun() && !matches!(plan, Plan::Running { .. }) {
        if let Some(i) = block_on_reaction(c, kz, plan) { kz.settle_until = 0; return i; }
        return n();
    }

    if let Some(w) = kz.ref_watch {
        if now.frame_count + 1 < w.start {

            let alive = kz.projectiles.iter().any(|q| q.id == w.id && q.vx * (me.pos_x - q.x) > 0.0);
            if !alive {
                crate::log!("[kazuyabot] f{} reflect annulé : son projectile a disparu avant le réflecteur", now.frame_count);
                kz.ref_watch = None;
                kz.commit = None;
                kz.watch = None;
                kz.cmd.cancel();
                *plan = Plan::Idle;
                return n();
            }
        }
    }

    if kz.para_watch.map_or(false, |w| !w.planned && w.release.is_none()) && kz.paralysis_elapsed(now.frame_count).is_some() {
        if let Some(i) = para_followup(c, kz, plan) { me_mix.replan_pending = false; return i; }
    }
    let combo_running = matches!(plan, Plan::Running { is_combo: true, .. });

    if !matches!(plan, Plan::Running { .. }) { if let Some(i) = net_low_air(c, kz) { *plan = Plan::Idle; return i; } }

    let shielding = o.in_shield || o.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE;
    let dodging = [*FIGHTER_STATUS_KIND_ESCAPE, *FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B].contains(&o.status);

    let still_moving = (dodging && o.speed_x.abs() > 0.25)
        || (o.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR && o.speed_x.abs() + o.speed_y.abs() > 0.5);
    let hitbox_live = match crate::brain::movedb::lookup(c.opp_moves, o.motion) {

        Some(m) => o.motion_frame + kz.lat_extra() as f32 <= m.last as f32 + 1.0,
        None => !o.grounded && o.lag_left > 0 && (o.pos_x - me.pos_x).abs() < 20.0 && o.pos_y > me.pos_y - 2.0,
    } && now.distance_x() < 25.0;

    let blocked_single = terry_chain_lag(c).is_some() && kz.shield_hit_at > 0 && now.frame_count.saturating_sub(kz.shield_hit_at) <= 26 && !me.in_hitlag;
    let hitbox_live = hitbox_live && !blocked_single;

    let below_offstage = o.pos_y < me.pos_y - 8.0 && c.stage.offstage(o.pos_x, o.pos_y);

    let grab_live = [*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN].contains(&o.status)
        && o.motion_frame <= 14.0 && now.distance_x() < 26.0;

    let ledge_wait = !ledge_react_ok(c);

    let wave_coming = net_wave(c, kz).is_some();
    let engaged = !ledge_wait && !wave_coming && o.lag_left > 1 && !below_offstage && !me.in_hitstun() && !me.at_ledge && !c.stance.opp_invincible && !o.is_lying()
        && !shielding && !(dodging && o.lag_left > 14) && !hitbox_live && !still_moving && !o.invuln && !grab_live

        && tether_grab(c).map_or(true, |g| o.motion_frame + kz.lat_extra() as f32 > g.end + 1.0);

    let getup = [*FIGHTER_STATUS_KIND_CLIFF_CLIMB, *FIGHTER_STATUS_KIND_CLIFF_ESCAPE, *FIGHTER_STATUS_KIND_CLIFF_ATTACK,
                 *FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B,
                 *FIGHTER_STATUS_KIND_DOWN_STAND, *FIGHTER_STATUS_KIND_DOWN_STAND_FB, *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK].contains(&o.status);

    let getup = getup && !ledge_wait;
    if !ledge_wait && o.status == *FIGHTER_STATUS_KIND_CLIFF_ATTACK && now.distance_x() < 32.0 && o.motion_frame < 30.0 && me.grounded && !me.in_hitstun()
        && !combo_running && busy(me) == 0 {
        if kz.last_reason != Some("ledgetrap : son attaque de relevé : bouclier, puis punition") {
            kz.last_reason = Some("ledgetrap : son attaque de relevé : bouclier, puis punition");
            crate::log!("[kazuyabot] f{} ledgetrap : son attaque de relevé : bouclier, puis punition (lui à {:.0})", now.frame_count, now.distance_x());
        }
        kz.commit = None; *plan = Plan::Idle;
        return BotInput { shield: true, ..n() };
    }
    let getup = getup && !(o.status == *FIGHTER_STATUS_KIND_CLIFF_ATTACK && now.distance_x() < 32.0);

    if !combo_running && kz.commit.is_none() && !me.in_hitstun() {
        if let Some(i) = tech_cover(c, kz, plan) { return i; }
    }

    let roll_lag = !o.invuln && o.lag_left > 3 && (o.pos_y - me.pos_y).abs() <= 4.0 && roll_end_x(c, kz).is_some();

    let getup_atk_live = o.status == *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK && o.motion_frame < 26.0 && (o.pos_y - me.pos_y).abs() < 12.0 && now.distance_x() < 32.0;
    if getup && (o.invuln || roll_lag) && !getup_atk_live && !combo_running && kz.commit.is_none() && !me.in_hitstun() && busy(me) == 0 && me.grounded && !me.at_ledge {

        let known = kz.invuln_end.iter().find(|x| x.0 == o.motion).map(|x| x.1);
        let default = invuln_end_default(o.status);
        if let Some(e) = known.or(default) {
            let left = (e - o.motion_frame).max(0.0).ceil() as u32;
            if left <= 24 && o.lag_left > left + 2 {
                let mut os = opp_now(c, kz);

                let mut cross_cap = u32::MAX;
                if let Some(xe) = roll_end_x(c, kz) {
                    let side = if o.pos_x >= me.pos_x { 1.0 } else { -1.0 };
                    let tf = (left + 2).max(busy(me) + 10);
                    let xc = roll_x_at(c, kz, tf as f32).unwrap_or(xe);
                    if (xc - me.pos_x) * side <= 2.0 {
                        if kz.last_reason != Some("roll à travers moi : j'attends qu'il soit passé") {
                            kz.last_reason = Some("roll à travers moi : j'attends qu'il soit passé");
                            crate::log!("[kazuyabot] f{} son roll me traverse (il finit à x{:.0}, au contact il serait à x{:.0}, moi x{:.0}) : je me place et j'attends qu'il soit passé, puis je le punis de face", c.now.frame_count, xe, xc, me.pos_x);
                        }
                        let spot = xe + side * 10.0;
                        let d = spot - me.pos_x;
                        return if d.abs() > 1.5 && c.stage.edge_left + 6.0 < spot && spot < c.stage.edge_right - 6.0 { st(0.5 * d.signum(), 0.0) } else { n() };
                    }
                    if (o.pos_x - me.pos_x) * me.facing < 0.0 { return n(); }
                    if (xe - me.pos_x) * side <= 2.0 {
                        cross_cap = (1..=40u32).find(|d| (roll_x_at(c, kz, *d as f32).unwrap_or(xe) - me.pos_x) * side <= 2.0).map_or(u32::MAX, |d| d.saturating_sub(1));
                    }
                    os.x = xc;
                }

                if !(kz.rage && o.percent >= 70.0) {
                    if let Some(i) = dash_ewgf(c, kz, plan, "punition de son relevé (fin de son intangibilité)", left + 1, Some(os.actionable_in), Some(os.x)) { return i; }
                }
                let mut b = kbot(c, kz);
                b.busy = b.busy.max(left.saturating_sub(6));
                let w = c.world();
                let hist = kz.combo_hist.clone();
                let best = with_know(kz, None, |k| plan::best_from(&b, &os, &w, k, 2, &hist))
                    .filter(|x| x.value > 3.0 && x.hit_frame > left && x.hit_frame + 1 < os.actionable_in);

                let only = [K::Ewgf, K::Wgf];
                let best = if best.as_ref().map_or(false, |x| x.kills) { best } else {
                    with_know(kz, Some(&only[..]), |k| plan::best_root(&b, &os, &w, k, 2, &hist, Some(&only[..])))
                        .filter(|x| x.value > 0.0 && x.hit_frame > left && x.hit_frame + 1 < os.actionable_in).or(best)
                };

                let best = if best.as_ref().map_or(true, |x| x.kills || matches!(x.mv, K::Ewgf | K::Wgf)) { best } else {
                    let cur = best.as_ref().map_or(0.0, |x| reward_of(kz, x.mv, o.percent, x.kills));
                    let mut opts: Vec<(K, f32)> = [K::CrouchJab, K::Dgf, K::DevilFist, K::Utilt1].iter()
                        .map(|m| (*m, reward_of(kz, *m, o.percent, false))).filter(|x| x.1 > cur + 4.0).collect();
                    opts.sort_by(|a, b2| b2.1.total_cmp(&a.1));
                    let mut found = None;
                    for (mv, _) in opts {
                        let one = [mv];
                        if let Some(e) = with_know(kz, Some(&one[..]), |k| plan::best_root(&b, &os, &w, k, 1, &hist, Some(&one[..])))
                            .filter(|x| x.value > 0.0 && x.hit_frame > left && x.hit_frame + 1 < os.actionable_in) { found = Some(e); break; }
                    }
                    found.or(best)
                };
                let best = best.filter(|x| x.kills || !matches!(x.mv, K::Lsk | K::FlashPunch | K::Utilt12 | K::UFtiltFull))

                    .filter(|x| !matches!(x.mv, K::Grab | K::Gates))
                    .filter(|x| x.hit_frame <= cross_cap)
                    .filter(|x| !matches!(x.mv, K::Bair | K::Fair | K::Uair | K::Dair | K::Nair) || x.pred.map_or(true, |pp| !c.stage.offstage(pp[0], pp[1])));
                if let Some(p) = best {
                    let why = format!("punition de son relevé : touche à la fin de son intangibilité ({} f)", left);
                    return launch(c, kz, plan, &p, &why, None);
                }
            }
        }
    }

    let jump_ad = op.landing.samples < 4 || op.landing.probabilities().first().copied().unwrap_or(1.0) >= 0.2;
    if [*FIGHTER_STATUS_KIND_CLIFF_JUMP1, *FIGHTER_STATUS_KIND_CLIFF_JUMP2].contains(&o.status) && !combo_running && kz.commit.is_none()
        && !me.in_hitstun() && me.grounded && busy(me) == 0 && !jump_ad && !ledge_wait {
        if let Some(i) = try_now(c, kz, plan, &[K::Ewgf], 20, 8, "ledgetrap : EWGF sur son saut du rebord") { return i; }
    }

    if kz.combo_hist.last() == Some(&K::Fair) && c.now.frame_count <= kz.last_hit_at + 40 && o.grounded
        && (o.in_hitstun() || o.lag_left > 0) && !me.in_hitstun() && kz.commit.is_none() {
        if let Some(i) = try_now(c, kz, plan, &[K::Grab], 12, 10, "fair qui atterrit > grab") { return i; }
    }

    if engaged && !combo_running && kz.commit.is_none() && !(kz.rage && o.percent >= 70.0) {
        let os0 = opp_now(c, kz);
        if let Some(i) = dash_ewgf(c, kz, plan, "punition", 0, Some(os0.actionable_in), None) { return i; }
    }
    let punish = if engaged && !combo_running {
        let os = opp_now(c, kz);

        let (margin, slow) = if o.lag_sure { (0, 40) } else if terry_chain_lag(c).is_some() { (1, 48) } else { (1, 20) };

        let ok = |b: &KCand| b.hit_frame + margin < os.actionable_in && b.hit_frame <= slow;

        let no_air = |b: &KCand| b.kills || !me.grounded || !matches!(b.mv, K::Uair | K::Fair | K::Dair | K::Bair);
        let best = search_punish_keep(c, kz, &os, 1, None, Some(&|b: &KCand| b.value > 3.0 && ok(b) && no_air(b)))
            .filter(|b| b.kills || !matches!(b.mv, K::Bair | K::Fair | K::Uair | K::Dair | K::Nair) || b.hit_frame <= 16)

            .filter(|b| b.kills || me.grounded || !matches!(b.ap, Ap::DoubleJump | Ap::Djc | Ap::Idj))
            .filter(|b| b.kills || b.mv != K::Bair);
        let best = prefer_ewgf(c, kz, &os, best, &ok);

        if best.is_none() && o.grounded && o.lag_left >= 12 && now.distance_x() < 32.0 && (o.pos_y - me.pos_y).abs() < 20.0 && !me.in_hitstun() {
            static MISS_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let f = now.frame_count;
            let last = MISS_AT.load(std::sync::atomic::Ordering::Relaxed);
            if f > last + 40 || f < last {
                MISS_AT.store(f, std::sync::atomic::Ordering::Relaxed);
                crate::log!("[kazuyabot] f{} PAS DE PUNITION à temps : il est dans son lag ({} f, statut {}, à {:.0}) | moi : {} (occupé {} f{}{}) | libre pour lui dans {} f côté planificateur",
                            f, o.lag_left, cmd::status_name(o.status), now.distance_x(), cmd::status_name(me.status), busy(me),
                            if me.in_shield { ", en bouclier" } else { "" }, if me.grounded { "" } else { ", en l'air" }, os.actionable_in);
            }
        }
        best
    } else { None };

    let threat = if combo_running { None } else { projectile_threat(c, kz) };
    if let (Some(p), Some((_, t))) = (&punish, threat) {
        if p.hit_frame + kz.lat_extra() + 2 < t { return launch(c, kz, plan, p, "punition (avant son projectile)", None); }
    }
    if let Some(th) = threat {
        if let Some(i) = projectile_defense(c, kz, plan, th) { return i; }
    }
    if let Some(p) = &punish {
        if matches!(plan, Plan::Running { .. }) { return launch(c, kz, plan, p, "punition (il est engagé)", None); }
    }

    if kz.commit.is_none() && !combo_running && matches!(plan, Plan::Running { .. }) && kz.ctx != Some(ICtx::Step) && !parry_go {
        if let Some(i) = dodge_grab(c) { *plan = Plan::Idle; return i; }

        if !me.in_shield { if let Some(i) = close_guard(c, kz, plan) { return i; } }
        if let Some(i) = block_on_reaction(c, kz, plan) {

            if kz.commit.is_none() { crate::log!("[kazuyabot] f{} plan en cours COUPÉ par la défense (son statut {}, lui à {:.0})", now.frame_count, cmd::status_name(o.status), now.distance_x()); *plan = Plan::Idle; }
            return i;
        }
    }
    if let Some(i) = phases::run_plan(plan, c.f) { return i; }
    *plan = Plan::Idle;
    kz.commit = None;

    if me.status == *FIGHTER_STATUS_KIND_JUMP_SQUAT { return n(); }

    let paralyzed = kz.paralysis_elapsed(now.frame_count).is_some();
    if ((o.in_hitstun() || o.frozen) && o.in_hitlag) || paralyzed {

        if let Some(i) = para_followup(c, kz, plan) { me_mix.replan_pending = false; return i; }
        if let Some(i) = dash_option_select(c, kz) { return i; }
        return n();
    }

    if let Some(i) = foot_chase(c, kz, plan) { return i; }

    if let Some(i) = ewgf_hd_suicide(c, kz, plan) { return i; }

    if kz.combo_hist.last() == Some(&K::Ewgf) && (o.in_hitstun() || o.frozen) && !o.grounded
        && o.percent + edge_kill_bonus(c) >= 105.0 * c.body.weight / 100.0 - 8.0 {
        if let Some((i, _)) = usmash_chase(c, kz, plan, K::Ewgf, K::Usmash) { return i; }
    }

    if !(o.in_hitstun() || o.frozen) && combo_down(c, kz) {
        if let Some(i) = route_followup(c, kz, plan) { return i; }
    }
    if o.in_hitstun() || o.frozen {

        let os = combo_state(c, kz);
        if kz.combo_hist.last() == Some(&K::CrouchJab) {

            if let Some(i) = ledge_cj_route(c, kz, plan) { return i; }
            if let Some(i) = cjab_loop(c, kz, plan, &os) { return i; }
        }

        let cj_dead = false;

        if kz.combo_hist.last() == Some(&K::Ewgf) && !o.frozen && !o.grounded && o.in_hitstun() && o.percent - 16.0 <= 13.0 && !kz.rage && !kz.bench_route && !ewgf_after_throw(kz) && !cj_dead
            && ewgf_hit_on_ground(kz) {
            if let Some(i) = ewgf_cj(c, kz, plan, &os) { return i; }
        }

        if let Some(i) = route_followup(c, kz, plan) { return i; }
        if let Some(i) = landing_followup(c, kz, plan, None) { return i; }

        let cj_high = kz.cj_high_at != 0 && kz.cj_high_at >= kz.last_hit_at && c.now.frame_count <= kz.cj_high_at + 60;
        let best = search(c, kz, &os, 3).filter(|b| b.value > 0.0).filter(|b| !(cj_high && b.mv == K::CrouchJab));

        let kill_zone = o.percent + edge_kill_bonus(c) >= 105.0 * c.body.weight / 100.0 - 25.0;

        let low_ewgf = kz.combo_hist.last() == Some(&K::Ewgf) && o.percent - 16.0 <= 30.0 && !ewgf_after_throw(kz);

        if best.is_none() && low_ewgf && !cj_high && !o.frozen && kz.opp_ad_escape < 0.5 {
            let only = [K::CrouchJab];
            if let Some(i) = landing_followup(c, kz, plan, Some(&only[..])) { return i; }
            if let Some(i) = chase(c, kz, plan) { return i; }
        }

        if best.is_none() && !kill_zone && kz.combo_hist.last() == Some(&K::Ewgf) && !o.frozen && kz.opp_ad_escape < 0.5 {
            if kz.last_reason != Some("après l'EWGF : nair plutôt que footstool") {
                kz.last_reason = Some("après l'EWGF : nair plutôt que footstool");
                crate::log!("[kazuyabot] f{} après l'EWGF à {:.0} % : rien de true trouvé par la simulation : le nair quand même (vers side B / DGF), pas de footstool", now.frame_count, o.percent);
            }

            if let Some(i) = combo_nair_late(c, kz, plan) { return i; }
        }

        if !o.frozen && best.is_none() && !kill_zone && o.percent >= 85.0 {
            if let Some(i) = footstool(c, kz, plan, false) { return i; }
        }
        if let Some(best) = best {
            let why = format!("combo{}", di_note(c, kz));
            return launch(c, kz, plan, &best, &why, None);
        }

        if kz.combo_hist.last() == Some(&K::Ewgf) && !o.frozen && !o.grounded && o.in_hitstun() && me.grounded && o.percent - 16.0 > 13.0 {

            if let Some(i) = side_b_on_fall(c, kz, plan) { return i; }
            if let Some((i, _)) = usmash_fall(c, kz, plan, WHY_NOTHING) { return i; }
        }
        if let Some(i) = chase(c, kz, plan) { return i; }

        if !me.grounded && c.stage.offstage(me.pos_x, me.pos_y) && !plan.is_offstage_ok() { return recover(c, kz); }
    }
    if let Some(p) = &punish {
        let left = opp_now(c, kz).actionable_in;
        if let Some(i) = dash_ewgf_chase(c, kz, plan, p, left) { return i; }
        return launch(c, kz, plan, p, "punition", None);
    }

    if o.is_shield_broken() && !me.in_hitstun() {
        if o.grounded && [*FIGHTER_STATUS_KIND_FURAFURA, *FIGHTER_STATUS_KIND_FURAFURA_STAND].contains(&o.status) {
            let os = opp_now(c, kz);
            if let Some(best) = search(c, kz, &os, 2).filter(|b| b.value > 0.0) {
                return launch(c, kz, plan, &best, "bouclier cassé", None);
            }
        }

        let target = (o.pos_x - toward(c) * 9.0).clamp(c.stage.edge_left + 8.0, c.stage.edge_right - 8.0);
        if (target - me.pos_x).abs() > 5.0 { return move_to(c, kz, plan, target, "bouclier cassé : je me place"); }
        return n();
    }

    if !parry_go {
        if let Some(i) = dodge_grab(c) { *plan = Plan::Idle; return i; }
        if let Some(i) = block_on_reaction(c, kz, plan) { return i; }

        if let Some(i) = shield_keep(c, kz, plan) { return i; }

        if let Some(i) = close_guard(c, kz, plan) { return i; }
    }

    if [*FIGHTER_STATUS_KIND_THROW, *FIGHTER_STATUS_KIND_CATCH_ATTACK, *FIGHTER_STATUS_KIND_CATCH_PULL, *FIGHTER_STATUS_KIND_CATCH_WAIT].contains(&me.status) && !me.in_hitstun() {
        return n();
    }

    if busy(me) > 0 && !me.in_hitstun() {
        if !parry_go { if let Some(i) = guard_out_of_lag(c, kz) { return i; } }
        return if me.in_shield { BotInput { shield: true, ..n() } } else { n() };
    }

    if c.stance.opp_invincible && !c.stage.offstage(me.pos_x, me.pos_y) {
        if let Some(i) = practice(c, kz, plan) { return i; }
        return respawn_wait(c, kz, plan, rng);
    }

    let f = c.f;
    let o_seen = &f.opponent;

    let getting_up = [*FIGHTER_STATUS_KIND_CLIFF_CLIMB, *FIGHTER_STATUS_KIND_CLIFF_ESCAPE, *FIGHTER_STATUS_KIND_CLIFF_ATTACK,
                      *FIGHTER_STATUS_KIND_CLIFF_JUMP1, *FIGHTER_STATUS_KIND_CLIFF_JUMP2].contains(&o_seen.status);
    let recovering = !o_seen.at_ledge && !o_seen.in_hitstun() && !o_seen.grounded && !getting_up
        && c.stage.offstage(o_seen.pos_x, o_seen.pos_y) && !c.stage.offstage(me.pos_x, me.pos_y) && me.grounded;
    match f.phase() {
        Phase::Ledge => ledge(c, kz, op, me_mix, plan, rng),
        Phase::Disadvantage => disadvantage(c, kz, op, me_mix, plan, rng),
        _ if recovering => edgeguard(c, kz, op, plan, rng),
        Phase::OpponentLedge => ledge_trap(c, kz, op, plan, rng),
        _ => neutral(c, kz, op, plan, rng),
    }
}

fn recheck(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let cm = kz.commit?;
    if !matches!(plan, Plan::Running { .. }) { kz.commit = None; return None; }
    let frame = c.now.frame_count;

    if cm.mv == K::Usmash && kz.combo_hist.last() == Some(&K::Ewgf) { return None; }
    let air_retime = !cm.read && data::get(cm.mv).kind == data::Kind::Air && !c.now.me.grounded && cm.press_at > frame + 1;
    if frame >= cm.inputs_at && !air_retime { return None; }
    let o = &c.now.opponent;
    let mut cancel_why: Option<&'static str> = None;
    if !cm.read {

        let free = !o.in_hitstun() && o.lag_left == 0 && !o.frozen && !o.is_held() && !o.in_hitlag && o.can_act && !combo_down(c, kz)
            && kz.paralysis_elapsed(frame).is_none();
        if free && cm.press_at > frame + 1 { cancel_why = Some("il est sorti du hitstun / de son lag avant le contact"); }
        else if o.in_hitstun() && !o.grounded && !o.in_hitlag && kz.paralysis_elapsed(frame).is_none() && cm.press_at > frame + 2 {

            let os = combo_state(c, kz);
            let mut b = kbot(c, kz);

            if !c.now.me.grounded && !matches!(cm.ap, plan::Ap::DoubleJump | plan::Ap::Djc) { b.has_dj = false; }
            let w = c.world();
            let only = [cm.mv];
            let hist = kz.combo_hist.clone();

            if frame < cm.inputs_at && frame % 4 == 0 {
                if let Some(nb) = with_know(kz, None, |k| plan::best_from(&b, &os, &w, k, 2, &hist)) {

                    let after_ewgf_air = kz.combo_hist.last() == Some(&K::Ewgf) && matches!(nb.mv, K::Bair | K::Fair | K::Uair | K::Dair);

                    if !after_ewgf_air && cm.mv != K::Usmash && kz.combo_retimes == 0 && nb.value > cm.value + 15.0 && (nb.mv != cm.mv || nb.ap != cm.ap) {
                        kz.combo_retimes = 3;
                        crate::log!("[kazuyabot] f{} combo : meilleure suite sur sa vraie trajectoire : {} ({}) au lieu de {}",
                                    frame, data::get(nb.mv).name, nb.ap.name(), data::get(cm.mv).name);
                        return Some(launch(c, kz, plan, &nb, "combo (meilleure suite)", None));
                    }
                }
            }
            let best = with_know(kz, Some(&only[..]), |k| plan::best_from(&b, &os, &w, k, 1, &hist));
            match best {
                Some(nb) if nb.value > 0.0 => {
                    kz.combo_miss = 0;
                    let expected = cm.press_at.saturating_sub(frame) as i64;

                    let (tol, max_retimes) = if air_retime { (1, 3) } else { (2, 2) };

                    let other_way = nb.dir != cm.dir && nb.dir != 0.0;
                    if ((nb.press as i64 - expected).abs() >= tol || other_way) && kz.combo_retimes < max_retimes {
                        if other_way { crate::log!("[kazuyabot] f{} combo : suit sa DI ({} vers {})", frame, data::get(cm.mv).name, if nb.dir > 0.0 { "la droite" } else { "la gauche" }); }
                        kz.combo_retimes += 1;
                        kz.stats.cancelled += 1;
                        crate::log!("[kazuyabot] f{} combo recalé : {} (frame du bouton {} -> {})", frame, data::get(cm.mv).name, expected, nb.press);
                        return Some(launch(c, kz, plan, &nb, "combo recalé", None));
                    }
                }
                _ => {

                    if kz.combo_retimes < 3 {

                        let keep = [cm.mv];
                        let same = with_know(kz, Some(&keep[..]), |k| plan::best_from(&b, &os, &w, k, 2, &hist)).filter(|nb| nb.value > 0.0);
                        if let Some(nb) = same.or_else(|| with_know(kz, None, |k| plan::best_from(&b, &os, &w, k, 2, &hist)).filter(|nb| nb.value > 0.0)) {
                            kz.combo_retimes += 1;
                            kz.combo_miss = 0;
                            crate::log!("[kazuyabot] f{} combo : suit sa DI : {} ({}) au lieu de {} qui ne touche plus",
                                        frame, data::get(nb.mv).name, nb.ap.name(), data::get(cm.mv).name);
                            return Some(launch(c, kz, plan, &nb, "combo (suit sa DI)", None));
                        }
                    }
                    kz.combo_miss += 1;
                    if kz.combo_miss >= 2 { kz.combo_miss = 0; cancel_why = Some("il a dérivé : plus de contact"); }
                }
            }
        }
    } else {

        let remain = (cm.hit_at.saturating_sub(frame + kz.lat_extra() as u64) as u32 + 2).max(cm.stuck.min(6));
        let mut os = opp_now(c, kz);
        os.actionable_in = os.actionable_in.max(remain);
        os.in_move = true;

        if o.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR { os.lands_untechable = true; }
        let b = kbot(c, kz);
        let w = c.world();
        let only = [cm.mv];
        let best = with_know(kz, Some(&only[..]), |k| plan::best(&b, &os, &w, k, 1));
        match best {
            None => cancel_why = Some("il a bougé : plus de contact"),
            Some(nb) if nb.value <= 0.0 => cancel_why = Some("il a bougé : plus de contact"),
            Some(nb) => {
                let expected = cm.press_at.saturating_sub(frame) as i64;
                if (nb.press as i64 - expected).abs() >= 2 {

                    if kz.read_retimes >= 3 && nb.press as i64 > expected { cancel_why = Some("il s'éloigne : recalé 3 fois"); }
                    else {
                        kz.read_retimes += 1;
                        kz.stats.cancelled += 1;
                        crate::log!("[kazuyabot] f{} plan recalé : {} (frame du bouton {} -> {})", frame, data::get(cm.mv).name, expected, nb.press);
                        return Some(launch(c, kz, plan, &nb, "recalé", Some(nb.hit_frame + 2)));
                    }
                }
            }
        }
    }
    if let Some(why) = cancel_why {
        kz.stats.cancelled += 1;
        if cm.read { kz.read_cooldown = frame + 8; }
        crate::log!("[kazuyabot] f{} plan annulé : {} -> {}", frame, data::get(cm.mv).name, why);
        kz.commit = None;
        kz.watch = None;
        kz.cmd.cancel();
        *plan = Plan::Idle;

        let o = &c.now.opponent;
        if o.in_hitstun() || o.frozen {
            if let Some(pw) = kz.para_watch.as_mut() { pw.planned = false; }
            crate::log!("[kazuyabot] f{} il est encore en hitstun : nouvelle suite cherchée tout de suite (pas d'attente)", frame);
            return None;
        }
        return Some(n());
    }
    None
}

const CJ_DMG: f32 = 6.0;

pub fn demo_forced_followup(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, prev: K, next: K, since: u64) -> Option<(BotInput, bool)> {

    let after_nair = false;
    if !(matches!(prev, K::Dgf | K::DevilFist | K::DBtilt | K::DFtilt1) || after_nair) || kz.last_hit_at == 0 { return None; }

    if kz.last_hit_mv != Some(prev) || kz.last_hit_at < since { return None; }

    {
        let (me, o) = (&c.now.me, &c.now.opponent);
        if c.stage.offstage(o.pos_x, o.pos_y) || o.pos_y < me.pos_y - 8.0 || c.stage.offstage(me.pos_x + (o.pos_x - me.pos_x) * 0.5, me.pos_y) { return None; }
    }

    if kz.watch.is_some() { return None; }
    let (pn, nn) = (data::get(prev).name, data::get(next).name);
    let mut gaps: Vec<u32> = kz.combo_demos.iter().flat_map(|d| (1..d.moves.len()).filter(|&j| d.moves[j - 1].0 == pn && d.moves[j].0 == nn).map(|j| d.moves[j].1).collect::<Vec<_>>()).collect();
    if gaps.is_empty() { return None; }
    gaps.sort();
    let g = gaps[gaps.len() / 2] as u64;
    let frame = c.now.frame_count;

    if frame > kz.last_hit_at + g + 20 { return None; }
    let me = &c.now.me;
    if !me.grounded || me.in_hitstun() { return Some((n(), false)); }
    let b = kbot(c, kz);
    let ctx = b.ctx.unwrap_or(ICtx::Stand);
    let m = data::get(next);
    let lead = lead_of(kz, next, ctx) as u64;

    let (me, o) = (&c.now.me, &c.now.opponent);

    if net_rules(kz) && matches!(next, K::DBtilt | K::DFtilt1) && !o.grounded && (o.pos_y - me.pos_y) > 10.0 {
        crate::log!("[kazuyabot] f{} MACRO du confirm : {} annulé, il est en l'air ({:+.0} au-dessus) : la suite se choisit", frame, data::get(next).name, o.pos_y - me.pos_y);
        kz.macro_next = None;
        return None;
    }
    if next == K::Ewgf && ((o.pos_y - me.pos_y) > 30.0 || (o.pos_x - me.pos_x).abs() > 25.0) {
        crate::log!("[kazuyabot] f{} MACRO du confirm : EWGF annulé, il est hors de portée ({:+.0}, {:+.0}) : la suite se choisit", frame, o.pos_x - me.pos_x, o.pos_y - me.pos_y);
        kz.macro_next = None;
        return None;
    }
    let target_press = (kz.last_hit_at + g).saturating_sub(m.startup.saturating_sub(1) as u64 + 2);

    let lx = kz.lat_extra() as u64;
    if lx > 0 && prev == K::DFtilt1 && next == K::Ewgf && tsunami_a_too_early(me, lead, lx) { return Some((n(), false)); }
    if frame + lead + lx < target_press { return Some((n(), false)); }

    let dir = toward(c);

    let cand = KCand { ap: Ap::Wait, dir, mv: next, facing: dir, wait: 0, press: lead as u32, hit_frame: lead as u32 + m.startup.saturating_sub(1),
                       value: 1.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
    let why = format!("ta suite (démos) : {} {} frames après {} (bufferisé)", nn, g, pn);
    let i = launch(c, kz, plan, &cand, &why, None);

    kz.macro_next = confirm_next(kz, next).or(if next == K::DFtilt1 && !tsunami_ewgf_no(kz) { Some(K::Ewgf) } else { None })
        .filter(|nx| *nx != next).map(|nx| (next, nx, frame));
    Some((i, true))
}

fn tsunami_a_too_early(me: &FighterSnapshot, lead: u64, lx: u64) -> bool {
    if crate::brain::kz::current_move(me) != Some(K::DFtilt1) { return false; }
    let to_free = (data::get(K::DFtilt1).faf as f32 - me.motion_frame).ceil().max(0.0) as u64;
    lead + lx + 1 < to_free
}

fn demo_gap(kz: &KzBrain, prev: K, next: K) -> Option<u64> {
    let (pn, nn) = (data::get(prev).name, data::get(next).name);
    let mut gaps: Vec<u32> = kz.combo_demos.iter().flat_map(|d| (1..d.moves.len()).filter(|&j| d.moves[j - 1].0 == pn && d.moves[j].0 == nn).map(|j| d.moves[j].1).collect::<Vec<_>>()).collect();
    if gaps.is_empty() { return None; }
    gaps.sort();
    Some(gaps[gaps.len() / 2] as u64)
}

pub const SATURE_REACH: f32 = 27.0;

pub const LOOP_PLENTY_ROOM: f32 = 60.0;

pub const DGF_FSMASH_EDGE: f32 = 22.0;

pub const WGS_TRAVEL: f32 = 16.4;

pub const WGS_EDGE_MAX: f32 = 14.0;

pub fn confirm_step(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {

    let frame = c.now.frame_count;

    if kz.slip.is_some() {
        if let Some(i) = wind_god_step(c, kz, plan) { return Some(i); }
    }
    if let Some(prev) = kz.last_hit_mv {
        if matches!(prev, K::DBtilt | K::Dgf | K::DevilFist) && frame <= kz.last_hit_at + 2 && kz.macro_pending.is_none() && kz.slip.is_none()
            && kz.macro_next.map_or(true, |(p, _, at)| p != prev || at > kz.last_hit_at) {

            let o = &c.now.opponent;
            let near_edge = (o.pos_x - c.stage.edge_left).min(c.stage.edge_right - o.pos_x) < 35.0;

            let me_at_edge = (c.now.me.pos_x - c.stage.edge_left).min(c.stage.edge_right - c.now.me.pos_x) < 12.0;

            let push = (o.pos_x - c.now.me.pos_x).signum();
            let to_edge_ahead = if push > 0.0 { c.stage.edge_right - o.pos_x } else { o.pos_x - c.stage.edge_left };
            let falls_off = to_edge_ahead < DGF_FSMASH_EDGE && o.percent >= 30.0 && o.grounded
                && crate::brain::kz::chars::of(&kz.opp_name).map_or(true, |r| r.dgf_fsmash != crate::brain::kz::chars::Tri::N);
            let nx0 = if prev == K::Dgf && (falls_off || (60.0..=90.0).contains(&o.percent) && near_edge || ((50.0..=120.0).contains(&o.percent) && me_at_edge)) { Some(K::Fsmash) } else { confirm_next(kz, prev) };
            if prev == K::Dgf && falls_off { crate::log!("[kazuyabot] f{} DGF près du bord (lui à {:.0} du bord, {:.0} %) : fsmash direct, pas de sature (il tomberait au rebord)", frame, to_edge_ahead, o.percent); }
            if let Some(nx) = nx0 {
                kz.macro_next = Some((prev, nx, kz.last_hit_at));
                crate::log!("[kazuyabot] f{} MACRO du confirm armée sur le {} qui touche : {} ensuite", frame, data::get(prev).name, data::get(nx).name);
            }
        }
    }
    if let Some(i) = macro_step(c, kz, plan) { return Some(i); }
    confirm_pending_step(c, kz, plan)
}

pub fn confirm_pending_step(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    if let Some((cand, until)) = kz.macro_pending {
        let me = &c.now.me;
        if c.now.frame_count > until || me.in_hitstun() || crate::brain::kz::current_move(me) == Some(cand.mv) {

            if cand.mv == K::DFtilt1 && crate::brain::kz::current_move(me) == Some(K::DFtilt1) { *plan = Plan::Idle; }
            kz.macro_pending = None;
        }
        else if cand.mv == K::DFtilt1 && crate::brain::kz::current_move(me) == Some(K::DBtilt) {

            let frame = c.now.frame_count;

            if online(kz) {
                let arrive = kz.latency() as u64 + 2;
                let left = busy_kz(c, kz) as u64;
                let fresh = kz.tsu_sent == 0 || kz.tsu_sent + 60 < frame;
                let retry = !fresh && frame >= kz.tsu_sent + arrive + 7;
                if (fresh && left <= arrive + 5) || retry {
                    crate::log!("[kazuyabot] f{} MACRO (en ligne) : tsunami : un seul appui, lu dans {} f, le sature finit dans {} f{}", frame, arrive, left, if retry { " (rien n'est sorti : nouvel appui)" } else { "" });
                    kz.tsu_sent = frame;
                    kz.watch = None;
                    let mut cd = cand;
                    cd.dir = toward(c); cd.facing = cd.dir;
                    return Some(launch(c, kz, plan, &cd, "MACRO : tsunami (fin du sature)", None));
                }
                return Some(phases::run_plan(plan, c.f).unwrap_or_default());
            }
            let period = 3;
            if frame % period == 0 {
                if kz.last_reason != Some("tsunami spam") { crate::log!("[kazuyabot] f{} MACRO : tsunami réappuyé toutes les 3 frames pendant la fin du sature", frame); kz.last_reason = Some("tsunami spam"); }
                kz.watch = None;
                let mut cd = cand;
                cd.dir = toward(c); cd.facing = cd.dir;
                return Some(launch(c, kz, plan, &cd, "MACRO : tsunami (fin du sature)", None));
            }
            return Some(phases::run_plan(plan, c.f).unwrap_or_default());
        }
        else {
            if let Some(i) = phases::run_plan(plan, c.f) { return Some(i); }
            if busy(me) <= 1 { kz.watch = None; return Some(launch(c, kz, plan, &cand, "MACRO du confirm : coup réappuyé (pas encore sorti)", None)); }
            return Some(n());
        }
    }
    None
}

pub fn macro_step(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (prev, next, at) = kz.macro_next?;
    let frame = c.now.frame_count;
    let (me, o) = (&c.now.me, &c.now.opponent);

    if kz.last_hit_mv != Some(prev) || kz.last_hit_at < at {
        if frame > at + 60 { kz.macro_next = None; }
        return None;
    }

    if me.in_hitstun() || (c.stage.offstage(o.pos_x, o.pos_y) && next != K::Usmash) { kz.macro_next = None; return None; }

    if next == K::Usmash {
        if frame > kz.last_hit_at + 100 { kz.macro_next = None; return None; }

        if o.percent + edge_kill_bonus(c) < 80.0 {
            kz.macro_next = None;
            crate::log!("[kazuyabot] f{} MACRO du confirm : EWGF à {:.0} % : pas d'up smash (trop bas : le combo continue au nair)", frame, o.percent);
            return None;
        }

        if c.now.opponent.percent < 100.0 && ewgf_to_plat(c, kz) && ferps_demo_plan(c, kz.last_hit_at, toward(c)).is_some() {
            kz.macro_next = None;
            crate::log!("[kazuyabot] f{} MACRO du confirm : l'EWGF l'envoie vers une plateforme : Ferps au lieu de l'up smash", frame);
            return None;
        }
        if kz.watch.map_or(false, |w| w.mv == K::Ewgf) { kz.watch = None; }
        return match usmash_chase(c, kz, plan, K::Ewgf, K::Usmash) {
            Some((i, launched)) => { if launched { kz.macro_next = None; crate::log!("[kazuyabot] f{} MACRO du confirm : up smash sur sa chute", frame); } Some(i) }
            None => None,
        };
    }

    if kz.slip.map_or(false, |(at, _, _)| at < kz.last_hit_at.saturating_sub(4)) { kz.slip = None; }
    if prev == K::DBtilt && next == K::DFtilt1 && kz.slip.is_none() && me.grounded && me.pos_y > 8.0 {
        let w = c.world();
        let fwd = if (o.pos_x - me.pos_x).abs() > 1.0 { (o.pos_x - me.pos_x).signum() } else { me.facing.signum() };
        if let Some(&(_, x0, x1)) = w.plats[..w.n_plats.min(4)].iter().find(|p| (me.pos_y - p.0).abs() < 3.0 && me.pos_x >= p.1 - 2.0 && me.pos_x <= p.2 + 2.0) {

            let pass_x = me.pos_x + fwd * WGS_TRAVEL;
            let over_plat = pass_x >= x0 + 1.0 && pass_x <= x1 - 1.0;
            let over_stage = pass_x > c.stage.edge_left + 8.0 && pass_x < c.stage.edge_right - 8.0;
            let d = (o.pos_x - me.pos_x).abs();

            let pre = o.percent - data::get(K::DBtilt).hit_g.damage * crate::brain::physics::ONE_V_ONE_DAMAGE;
            let same_plat = o.grounded && (o.pos_y - me.pos_y).abs() < 3.0;

            let lab_wgs = kz.lab_plat_spot.is_some();

            let o_edge = if fwd > 0.0 { x1 - o.pos_x } else { o.pos_x - x0 };
            let falls = (-2.0..=WGS_EDGE_MAX).contains(&o_edge);

            let pct_ok = lab_wgs || ((28.0..=67.0).contains(&pre) && kz.wgs_ok_at(pre) && o.percent + edge_kill_bonus(c) < 80.0);
            let ok_wgs = over_plat && over_stage && same_plat && falls && (6.0..=22.0).contains(&d) && pct_ok;
            if !ok_wgs && kz.last_reason != Some("wgs refusé") {
                kz.last_reason = Some("wgs refusé");
                crate::log!("[kazuyabot] f{} Wind God Step PAS lancé : traversée au-dessus de la plateforme {} | de la scène {} | lui sur la même plateforme {} | distance {:.0} (6 à 22) | son % avant le sature {:.0} (28 à 67) | lui à {:.0} du bord de la plateforme ({:.0} au plus : il doit en tomber) | % validé au labo {} ({})",
                            frame, over_plat, over_stage, same_plat, d, pre, o_edge, WGS_EDGE_MAX, kz.wgs_ok_at(pre), kz.wgs_table());
            }

            if !ok_wgs && lab_wgs { kz.macro_next = None; kz.macro_pending = None; return None; }
            if ok_wgs {
                crate::log!("[kazuyabot] f{} WIND GOD STEP (ta démo) : sature sur la plateforme, lui à {:.0} : dash 3 f, crouch dash, accroupi, traversée de la plateforme, nair 5 f après, fastfall", frame, d);
                kz.slip = Some((frame, fwd, 2));
                kz.macro_next = None;
                kz.macro_pending = None;
                kz.sits.note("wind god step (traversée de la plateforme)");

                let wait = busy_kz(c, kz).saturating_sub(1);
                let a = BotInput { attack: true, ..n() };
                let mut st_v = Vec::new();
                if wait > 0 { st_v.push(Step::Hold(wait, n())); }
                st_v.extend([

                    Step::Hold(6, st(1.0, 0.0)),
                    Step::Hold(1, st(0.0, -1.0)),
                    Step::Hold(2, st(1.0, -1.0)),
                    Step::Hold(3, n()),
                    Step::Hold(1, st(0.0, -0.34)),
                    Step::Hold(1, st(-0.39, -0.91)),
                    Step::Hold(4, st(-0.25, -1.0)),
                    Step::Hold(1, st(0.08, -0.43)),
                    Step::Hold(2, n()),
                    Step::Hold(4, a),
                    Step::Hold(14, st(-0.14, -1.0)),
                ]);
                *plan = Plan::seq(st_v, fwd, true).allow_offstage();
                return phases::run_plan(plan, c.f);
            }
        }
    }

    if prev == K::Dgf && next == K::Fsmash {
        if frame > kz.last_hit_at + 100 { kz.macro_next = None; return None; }
        if !me.grounded || busy(me) > 2 { return Some(n()); }
        let m = data::get(K::Fsmash);
        let lead = lead_of(kz, K::Fsmash, ICtx::Stand) as u64;
        let dir = toward(c);
        let cand = KCand { ap: Ap::Wait, dir, mv: K::Fsmash, facing: dir, wait: 0, press: lead as u32, hit_frame: lead as u32 + m.startup.saturating_sub(1),
                           value: 1.0, kills: false, ctx: ICtx::Stand, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
        kz.watch = None;
        let i = launch(c, kz, plan, &cand, "MACRO : DGF au rebord > fsmash à la 1re frame libre", None);
        kz.macro_pending = Some((cand, frame + 12));
        kz.macro_next = None;
        return Some(i);
    }
    let buffer_now = prev == K::DBtilt && next == K::DFtilt1;
    let g = if buffer_now { 0 } else { match demo_gap(kz, prev, next) { Some(g) => g, None => { kz.macro_next = None; return None } } };
    if frame > kz.last_hit_at + g + if buffer_now { 40 } else { 20 } { kz.macro_next = None; return None; }
    if !me.grounded { return Some(n()); }

    let sature_after_fist = next == K::DBtilt && matches!(prev, K::Dgf | K::DevilFist);

    if net_rules(kz) && sature_after_fist && !o.grounded && frame >= kz.last_hit_at + 8 {
        kz.macro_next = None;
        crate::log!("[kazuyabot] f{} MACRO du confirm : le {} l'a touché en l'air (pas d'écroulement) : pas de sature, la suite normale décide", frame, data::get(prev).name);
        return None;
    }
    let m = data::get(next);
    let b = kbot(c, kz);
    let ctx = b.ctx.unwrap_or(ICtx::Stand);
    let lead = lead_of(kz, next, ctx) as u64;
    let mut target_press = (kz.last_hit_at + g).saturating_sub(m.startup.saturating_sub(1) as u64 + 2);

    let lx = kz.lat_extra() as u64;

    if prev == K::DFtilt1 && next == K::Ewgf {

        if lx > 0 { if tsunami_a_too_early(me, lead, lx) { return Some(n()); } }
        else {
            let left = busy_kz(c, kz) as u64;
            if left > lead || crate::brain::kz::current_move(me) == Some(K::DFtilt1) && left > lead.saturating_sub(1) { return Some(n()); }
        }
    }
    if !buffer_now && frame + lead + lx < target_press { return Some(n()); }
    if sature_after_fist {
        use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
        static STEP_FROM: AtomicU64 = AtomicU64::new(0);
        static FAR_AT: AtomicU64 = AtomicU64::new(0);
        let dir = toward(c);
        let d = (o.pos_x - me.pos_x).abs();

        let behind = if dir > 0.0 { me.pos_x - c.stage.edge_left } else { c.stage.edge_right - me.pos_x };
        if behind < 2.5 && me.pos_y < 3.0 {
            if busy(me) > 0 { return Some(n()); }
            let s0 = STEP_FROM.load(Relaxed);
            let start = if s0 == 0 || frame > s0 + 40 || frame < s0 {
                STEP_FROM.store(frame, Relaxed);
                crate::log!("[kazuyabot] f{} MACRO du confirm : dos au vide ({:.1} du bord) : 6 frames de marche vers lui avant le sature (sinon le pas en arrière le fait tomber)", frame, behind);
                frame
            } else { s0 };
            if frame < start + 6 { return Some(st(dir * 0.5, 0.0)); }
        }

        if net_rules(kz) && d > SATURE_REACH {
            if busy(me) > 0 { return Some(n()); }
            let os = opp_now(c, kz);
            let ok = |x: &KCand| x.hit_frame + 1 < os.actionable_in && x.value > 0.0 && x.mv != K::DBtilt;
            let ewgf_only = [K::Ewgf, K::Wgf];
            let best = search_punish_keep(c, kz, &os, 1, Some(&ewgf_only[..]), Some(&ok))
                .or_else(|| search_punish_keep(c, kz, &os, 1, None, Some(&|x: &KCand| ok(x) && !matches!(x.mv, K::Grab | K::Usmash | K::Dsmash | K::Fsmash | K::DashAttack) || ok(x) && x.kills)));
            kz.macro_next = None;
            if FAR_AT.swap(frame, Relaxed) + 30 < frame {
                crate::log!("[kazuyabot] f{} MACRO du confirm : trop loin pour le sature ({:.0}, il touche jusqu'à {:.0}) : {} (son écroulement finit dans {} f)",
                            frame, d, SATURE_REACH, best.as_ref().map_or("rien n'arrive à temps".to_string(), |x| data::get(x.mv).name.to_string()), os.actionable_in);
            }
            return best.map(|x| launch(c, kz, plan, &x, "MACRO du confirm : trop loin pour le sature, le coup qui arrive à temps", None));
        }
    }

    let dir = toward(c);
    let cand = KCand { ap: Ap::Wait, dir, mv: next, facing: dir, wait: 0, press: lead as u32, hit_frame: lead as u32 + m.startup.saturating_sub(1),
                       value: 1.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
    let why = format!("MACRO du confirm : {} {} frames après {} (ton délai)", m.name, g, data::get(prev).name);
    kz.watch = None;
    let i = launch(c, kz, plan, &cand, &why, None);

    kz.macro_pending = Some((cand, frame + if buffer_now { 45 } else { 20 }));
    if buffer_now { crate::log!("[kazuyabot] f{} MACRO du confirm : sature touché -> tsunami bufferisé tout de suite", frame); }
    kz.macro_next = confirm_next(kz, next).or(if next == K::DFtilt1 && !tsunami_ewgf_no(kz) { Some(K::Ewgf) } else if next == K::Ewgf { Some(K::Usmash) } else { None })
        .filter(|nx| *nx != next).map(|nx| (next, nx, frame));
    Some(i)
}

pub fn hd_reach(t: usize) -> f32 { 12.0 + 0.8 * (t as f32 - 21.0).max(0.0) }
pub fn ewgf_hd_suicide(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    if c.stance.stock_lead < 1 || kz.in_bench || crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed) { return None; }
    if kz.combo_hist.last() != Some(&K::Ewgf) || !me.grounded || me.in_hitstun() || busy(me) > 0 || kz.commit.is_some() { return None; }
    if o.grounded || o.frozen || !o.in_hitstun() { return None; }

    let d_o = (o.pos_x - c.stage.edge_left).min(c.stage.edge_right - o.pos_x);
    let d_me = (me.pos_x - c.stage.edge_left).min(c.stage.edge_right - me.pos_x);
    let near_edge = (d_o < 14.0 || c.stage.offstage(o.pos_x, o.pos_y)) && d_me < 30.0;
    if !near_edge { return None; }

    if kz.di_seen == 0 { return if c.now.frame_count <= kz.last_hit_at + 45 { Some(n()) } else { None }; }
    let os = combo_state(c, kz);
    let (path, _) = crate::brain::planner::opp_path(&os, &c.world());
    const HD_START: usize = 14;

    let over_void = |x: f32| x < c.stage.edge_left + 4.0 || x > c.stage.edge_right - 4.0;

    let t = (20..path.len().min(60)).find(|&t| { let dy = path[t].1 - me.pos_y; (8.0..=24.0).contains(&dy) && (path[t].0 - me.pos_x).abs() < hd_reach(t) && over_void(path[t].0) })?;
    let tx = path[t].0;
    let dir = if tx >= me.pos_x { 1.0 } else { -1.0 };
    let drift = (t.saturating_sub(HD_START + 4)) as u32;
    crate::log!("[kazuyabot] f{} STOCK D'AVANCE ({}) : EWGF > saut > HEAVEN'S DOOR au rebord à {:.0} % (sa trajectoire suivie, DI {}) : les deux au fond, je gagne",
                c.now.frame_count, c.stance.stock_lead, o.percent, crate::brain::kz::di_name(kz.di_seen));
    kz.commit = None;
    *plan = Plan::seq(vec![Step::Hold(1, BotInput { jump: true, ..n() }), Step::Hold(3, BotInput { jump: true, ..st(1.0, 0.0) }),
                           Step::Hold(drift.max(1), st(1.0, 0.0)), Step::Hold(3, BotInput { special: true, ..st(0.0, -1.0) }),
                           Step::Hold(60, st(1.0, -1.0))], dir, true).allow_offstage();
    Some(phases::run_plan(plan, c.f).unwrap_or_default())
}

pub fn usmash_chase(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, prev: K, next: K) -> Option<(BotInput, bool)> {

    if kz.watch.map_or(false, |w| w.mv == K::Usmash && w.press_at > c.now.frame_count) && kz.commit.is_none() && !matches!(plan, Plan::Running { .. }) { kz.watch = None; }
    if next != K::Usmash || prev != K::Ewgf || kz.watch.is_some() { return None; }
    let (me, o) = (&c.now.me, &c.now.opponent);

    let para = kz.para_watch.map_or(false, |w| w.release.is_none() && c.now.frame_count <= w.hit + 45);
    if !me.grounded || me.in_hitstun() || (o.grounded && !o.frozen && !para) || !(o.in_hitstun() || o.frozen || para) { return None; }

    if o.percent < 100.0 && (o.frozen || para || kz.di_seen == 0) && ewgf_to_plat(c, kz) && ferps_demo_plan(c, kz.last_hit_at, toward(c)).is_some() { return None; }
    if o.frozen || para || kz.di_seen == 0 { return Some((n(), false)); }
    let b = kbot(c, kz);
    let os = combo_state(c, kz);
    let w = c.world();
    let (path, _) = crate::brain::planner::opp_path(&os, &w);

    {
        let f_w = kz.links.factor(&kz.opp_name, K::Ewgf, K::WingsAir);
        let f_u = kz.links.factor(&kz.opp_name, K::Ewgf, K::Usmash);
        if kz.wings_ok && (o.percent >= 120.0 || f_w >= f_u + 0.25) {
            let only = [K::WingsAir];

            let near_x = |x: &KCand| x.pred.map_or(x.gap, |p| (p[2] - p[0]).abs()) <= 9.0;
            let cand = with_know(kz, Some(&only[..]), |k| plan::best_where(&b, &os, &w, k, &[], Some(&only[..]),
                                        &|x: &KCand| x.kills && !matches!(x.ap, Ap::ShortHop | Ap::DashJump(_)) && near_x(x)));

            let cand = cand.filter(|x| with_know(kz, Some(&only[..]), |k| plan::wings_late_kills(&b, &os, &w, k, x)));
            if let Some(best) = cand.filter(|x| x.mv == K::WingsAir) {
                let why = format!("après l'EWGF à {:.0} % : saut > up B qui tue (labo : up B {:.0} %, up smash {:.0} %), pas l'up smash", o.percent, f_w * 100.0, f_u * 100.0);
                return Some((launch(c, kz, plan, &best, &why, None), true));
            }
        }
    }
    let m = data::get(K::Usmash);
    let lead = lead_of(kz, K::Usmash, ICtx::Stand);
    let first = (b.busy + lead + m.startup.saturating_sub(1)) as usize;
    let mut hit_t: Option<usize> = None;

    let on_plat = me.pos_y > 8.0;
    for t in first.max(1)..path.len() {
        if on_plat { break; }
        let dy = path[t].1 - me.pos_y;

        let rising_ok = path[t].1 >= path[t - 1].1 && dy >= m.reach.y0 && dy <= m.reach.y1 - 6.0;

        let x = path[t].0;
        if x < c.stage.edge_left + 4.0 || x > c.stage.edge_right - 4.0 { continue; }

        let _ = rising_ok;

        if path[t].1 < path[t - 1].1 && dy >= m.reach.y0 && dy <= m.reach.y1 - 1.0 { hit_t = Some(t); break; }
    }
    let Some(t) = hit_t else {

        let only = [K::WingsAir];

        if let Some(best) = with_know(kz, Some(&only[..]), |k| plan::best(&b, &os, &w, k, 1)).filter(|x| x.mv == K::WingsAir && x.value > 0.0 && !matches!(x.ap, Ap::ShortHop | Ap::DashJump(_))) {

            let why = format!("usmash hors de portée après l'EWGF : saut > up B (Devil Wings) sur sa chute (DI {})", crate::brain::kz::di_name(kz.di_seen));
            return Some((launch(c, kz, plan, &best, &why, None), true));
        }

        if o.percent >= 80.0 {
            let only = [K::Bair];
            if let Some(best) = with_know(kz, Some(&only[..]), |k| plan::best(&b, &os, &w, k, 1)).filter(|x| x.mv == K::Bair && x.kills && x.value > 0.0) {
                let why = format!("ni up smash ni up B après l'EWGF : RAR BAIR qui tue (lui {:.0} %, DI {})", o.percent, crate::brain::kz::di_name(kz.di_seen));
                return Some((launch(c, kz, plan, &best, &why, None), true));
            }
        }

        if let Some(i) = ewgf_hd_suicide(c, kz, plan) { return Some((i, true)); }
        let near_edge = (o.pos_x - c.stage.edge_left).min(c.stage.edge_right - o.pos_x) < 30.0 || c.stage.offstage(o.pos_x, o.pos_y);

        if false && near_edge && me.grounded {
            let only = [K::Fair];
            if let Some(best) = with_know(kz, Some(&only[..]), |k| plan::best(&b, &os, &w, k, 1)).filter(|x| x.mv == K::Fair && x.value > 0.0) {
                let why = format!("rien de mieux après l'EWGF au rebord : fair pour le mettre dehors (edgeguard ensuite) | lui {:.0} %", o.percent);
                return Some((launch(c, kz, plan, &best, &why, None), true));
            }
        }

        if kz.nothing_at != kz.last_hit_at {
            kz.nothing_at = kz.last_hit_at;
            crate::log!("[kazuyabot] f{} après l'EWGF : RIEN ne passe (up smash : il retombe hors de la scène ou hors de portée ; up B / RAR bair : aucun contact trouvé) | lui {:.0} % x{:.0} y{:.0} vitesse ({:+.1},{:+.1}) | moi x{:.0}",
                        c.now.frame_count, o.percent, o.pos_x, o.pos_y, o.speed_x, o.speed_y, me.pos_x);
        }
        return None;
    };
    let t = t as u32;

    let not_true = if kz.lat_extra() > 0 { os.actionable_in > 0 && t + 2 > os.actionable_in }
                   else { o.hitstun_left > 0.0 && t as f32 > o.hitstun_left + 1.0 + kz.lat_extra() as f32 };
    if !o.frozen && not_true {
        let only = [K::WingsAir];

        if let Some(best) = with_know(kz, Some(&only[..]), |k| plan::best(&b, &os, &w, k, 1)).filter(|x| x.mv == K::WingsAir && (x.kills || (o.percent >= 90.0 && x.value > 0.0)) && !matches!(x.ap, Ap::ShortHop | Ap::DashJump(_))) {
            let why = format!("l'up smash ne serait pas true (contact dans {} f, son hitstun finit dans {:.0} f) : saut > up B{}", t, if online(kz) { os.actionable_in as f32 } else { o.hitstun_left }, if best.kills { " qui tue" } else { " (haut %, rien d'autre de true)" });
            return Some((launch(c, kz, plan, &best, &why, None), true));
        }
    }
    let wait = t.saturating_sub(m.startup.saturating_sub(1) + lead);
    let dir = toward(c);
    let cand = KCand { ap: Ap::Wait, dir, mv: K::Usmash, facing: dir, wait, press: wait + lead, hit_frame: t,
                       value: 1.0, kills: false, ctx: ICtx::Stand, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0,
                       pred: Some([path[t as usize].0, me.pos_y, path[t as usize].0, path[t as usize].1]) };
    let why = format!("usmash après l'EWGF : sa chute suivie (DI {}), contact dans {} f", crate::brain::kz::di_name(kz.di_seen), t);
    Some((launch(c, kz, plan, &cand, &why, None), true))
}

fn demo_nair_ewgf_gap(kz: &KzBrain) -> Option<u32> {
    let mut v: Vec<u32> = kz.combo_demos.iter().flat_map(|d| (1..d.moves.len()).filter(|&j| d.moves[j - 1].0 == "nair" && d.moves[j].0 == "EWGF" && d.moves[j].3).map(|j| d.moves[j].1).collect::<Vec<_>>()).collect();
    if v.len() < 2 { return None; }
    v.sort();
    Some(v[v.len() / 2])
}

pub const EWGF_AFTER_NAIR_REACH: f32 = 23.0;
pub fn ewgf_landing_buffer(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if kz.combo_hist.last() != Some(&K::Nair) || kz.nair_hit_at == 0 || frame > kz.nair_hit_at + 45 || kz.watch.is_some() { return None; }

    if kz.ewgf_buf_nair == kz.nair_hit_at { return None; }
    if me.in_hitstun() || !(o.in_hitstun() || o.frozen || stuck_down(o)) { return None; }

    match kz.last_spike.filter(|(f, _)| *f >= kz.nair_hit_at).map(|(_, s)| s) {
        Some(false) => {
            crate::log!("[kazuyabot] f{} EWGF après le nair : PAS lancé, le nair n'a pas spiké (il part en l'air)", frame);
            kz.ewgf_buf_nair = kz.nair_hit_at;
            return None;
        }
        None => { if frame <= kz.nair_hit_at + 14 { return Some(n()); } }
        Some(true) => {}
    }

    if !me.grounded {
        let early = kz.lat_extra() as i32 - kz.ewgf_d.min(3);
        if early <= 0 || me.speed_y >= -0.3 { return Some(n()); }
        let w = c.world();
        let (mut fy, mut k) = (me.pos_y, 0);
        while k < 160 && !w.on_floor(me.pos_x, fy) { fy -= 0.5; k += 1; }
        if k >= 160 { return Some(n()); }
        let t = ((me.pos_y - fy) / -me.speed_y).ceil() as i32;
        if t > early { return Some(n()); }
        kz.ewgf_land_at = frame + t.max(0) as u64;
    }

    if kz.ewgf_land_at <= kz.nair_hit_at { kz.ewgf_land_at = frame; }
    let b = kbot(c, kz);
    let lat = kz.latency();
    let startup = data::get(K::Ewgf).startup;
    let v = kz.cmd.variant(Cmd::Ewgf, ICtx::Stand);
    let (_, press) = cmd::steps_for(K::Ewgf, v, ICtx::Stand, 0, 4);

    let d_eff = kz.ewgf_d.min(3) as i64 - (lat as i64 - 1);
    if (frame as i64) < kz.ewgf_land_at as i64 + d_eff { return Some(n()); }
    let dir = toward(c);
    let cand = KCand { ap: Ap::Wait, dir, mv: K::Ewgf, facing: dir, wait: 0, press, hit_frame: press + lat + startup.saturating_sub(1),
                       value: 1.0, kills: false, ctx: ICtx::Stand, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };

    if o.pos_y - me.pos_y > 26.0 && o.speed_y > 0.5 {
        crate::log!("[kazuyabot] f{} EWGF après le nair : PAS lancé, il est à y{:+.0} et monte encore : le nair ne l'a pas spiké", frame, o.pos_y - me.pos_y);
        kz.ewgf_buf_nair = kz.nair_hit_at;
        return None;
    }

    let away = (o.pos_x - me.pos_x).signum();
    let pred = (o.pos_x - me.pos_x).abs() + 3.6 * o.speed_x * away;
    if pred > EWGF_AFTER_NAIR_REACH {
        crate::log!("[kazuyabot] f{} EWGF après le nair : PAS lancé, hors de portée (il sera à {:.1} au départ, l'EWGF touche jusqu'à {:.0}) : side B s'il est true", frame, pred, EWGF_AFTER_NAIR_REACH);
        kz.ewgf_buf_nair = kz.nair_hit_at;
        let fins = nair_finishers(c, kz);
        return finisher_try_with(c, kz, plan, &fins).map(|(i, _)| i);
    }
    let (tc, tf, _) = true_check(c, K::Ewgf, kz.ewgf_land_at + data::get(K::Nair).landing_lag as u64);

    let spiked = kz.last_spike.map_or(false, |(f, sp)| f >= kz.nair_hit_at && sp);
    let tok = tc + 1 <= tf || (spiked && tc <= tf + 2);
    crate::log!("[kazuyabot] f{} EWGF après le nair : contact f{}, son hitstun finit f{} -> {}", frame, tc, tf, if tok { "TRUE d'après son hitstun" } else { "PAS true : pas lancé" });
    if !tok {
        kz.ewgf_buf_nair = kz.nair_hit_at;

        if spiked && tc <= tf + 6 && o.percent < 80.0 && !c.stage.offstage(o.pos_x, o.pos_y) {
            if let Some(i) = try_now(c, kz, plan, &[K::Grab], 14, 10, "EWGF après le nair pas true : grab à la première frame libre (il ne peut que se protéger)") { return Some(i); }
        }
        return None;
    }
    let why = format!("EWGF après le nair, BUFFERISÉ : input {} f après l'atterrissage ({}), posé nair + {} f, contact prévu nair + {} f, toi : {}",
                      kz.ewgf_d, if kz.ewgf_d_ok { "timing gardé" } else { "recherche" }, kz.ewgf_land_at.saturating_sub(kz.nair_hit_at),
                      (frame + cand.hit_frame as u64).saturating_sub(kz.nair_hit_at), demo_nair_ewgf_gap(kz).map_or("?".into(), |g| format!("+{} f", g)));
    let _ = b;
    let i = launch(c, kz, plan, &cand, &why, None);
    kz.ewgf_buf_pending = true;
    kz.ewgf_buf_nair = kz.nair_hit_at;
    Some(i)
}

fn ewgf_too_early(c: &Ctx, kz: &KzBrain) -> bool {
    if kz.combo_hist.last() != Some(&K::Nair) || kz.nair_hit_at == 0 { return false; }
    let Some(gap) = demo_nair_ewgf_gap(kz) else { return false };
    let lead = data::get(K::Ewgf).lead + data::get(K::Ewgf).startup + kz.lat_extra() + 1;
    c.now.frame_count + lead as u64 + 1 < kz.nair_hit_at + gap as u64
}

fn finisher_window(kz: &KzBrain) -> Option<(f32, f32)> {
    let mut v: Vec<f32> = Vec::new();
    for d in kz.combo_demos.iter() {
        let n = d.moves.len();
        let kill = d.moves.last().map_or(false, |m| ["usmash", "devil wings", "devil wings (air)", "fsmash"].contains(&m.0.as_str()));
        for i in 0..n.saturating_sub(2) {
            if d.moves[i].0 == "EWGF" && d.moves[i + 1].0 == "nair" && ["demon god fist", "devil fist"].contains(&d.moves[i + 2].0.as_str())
                && (kill || n >= i + 6) { v.push(d.moves[i].4); }
        }
    }
    if v.is_empty() { return None; }
    Some((v.iter().cloned().fold(f32::MAX, f32::min), v.iter().cloned().fold(f32::MIN, f32::max)))
}

fn cjab_loop(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, os: &OppState) -> Option<BotInput> {

    let o = &c.now.opponent;

    if !kz.cdc.works_at(o.percent - CJ_DMG) { return None; }
    if o.is_tumbling() { return None; }
    let w = c.world();
    let floor = w.floor_at(o.pos_x, o.pos_y + 1.0).unwrap_or(o.pos_y);
    if o.pos_y - floor > 10.0 { return None; }

    if let Some(k) = search(c, kz, os, 2) {
        if k.kills || k.value >= 500.0 {
            let why = format!("infini crouch jab -> kill après {} coups ({:.0} %)", kz.loop_hits, o.percent);
            return Some(launch(c, kz, plan, &k, &why, None));
        }
    }
    let b = kbot(c, kz);

    let room0 = plan::room_behind(&b, os, &w);
    let to_110 = plan::loop_end_pct(o.percent, room0) >= plan::LOOP_KILL_PCT;

    let plenty = room0 >= LOOP_PLENTY_ROOM;

    let me0 = &c.now.me;
    let under_plat = kz.ferps_ok_now() && room0 >= plan::LOOP_EXIT_ROOM && w.plats[..w.n_plats.min(4)].iter().any(|&(py, x0, x1)|
        py > 3.0 && py - me0.pos_y >= 8.0 && py - me0.pos_y <= 45.0 && o.pos_x >= x0 - 10.0 && o.pos_x <= x1 + 10.0);
    if under_plat && kz.loop_hits >= 1 && kz.last_reason != Some("infini gardé sous la plateforme") {
        kz.last_reason = Some("infini gardé sous la plateforme");
        crate::log!("[kazuyabot] f{} infini crouch jab : sous une plateforme, il reste {:.0} de place : je CONTINUE l'infini (pas de sortie en EWGF vers la Ferps)", c.now.frame_count, room0);
    }
    if to_110 && o.percent >= plan::LOOP_KILL_PCT {
        let ctx = b.ctx.unwrap_or(ICtx::Crouch);
        let lead = lead_of(kz, K::Ewgf, ctx);
        let m = data::get(K::Ewgf);
        let dir = toward(c);
        let e = KCand { ap: Ap::Wait, dir, mv: K::Ewgf, facing: dir, wait: b.busy, press: b.busy + lead, hit_frame: b.busy + lead + m.startup.saturating_sub(1),
                        value: 1.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
        let why = format!("infini crouch jab : {:.0} % atteint (110 visé, place {:.0}) : sortie EWGF > up smash après {} coups", o.percent, room0, kz.loop_hits);
        let i = launch(c, kz, plan, &e, &why, None);
        kz.macro_next = Some((K::Ewgf, K::Usmash, c.now.frame_count));
        return Some(i);
    }

    if let Some((r, _, pc, true)) = combo_graph(kz, K::CrouchJab, o.percent + edge_kill_bonus(c), c.body.weight) {
        if pc >= if to_110 || under_plat || plenty { 0.9 } else { 0.4 } {
            let w2 = c.world();
            let hist = kz.combo_hist.clone();
            let only = [r[0]];
            if let Some(e) = with_know(kz, Some(&only[..]), |k| plan::best_from(&b, os, &w2, k, 1, &hist)).filter(|e| e.value > 0.0) {
                let names: Vec<&str> = r.iter().map(|k| data::get(*k).name).collect();
                let why = format!("infini crouch jab : {:.0} %, route qui tue prévue ({:.0} % de chances) : {} (après {} coups)", o.percent, pc * 100.0, names.join(" > "), kz.loop_hits);
                return Some(launch(c, kz, plan, &e, &why, None));
            }
        }
    }

    let (lo, hi) = finisher_window(kz).unwrap_or((50.0, 80.0));
    let lo = lo.min(50.0);

    let room_now = plan::room_behind(&b, os, &w);

    let to_kill = plan::loop_reaches_kill(o.percent, room_now) || to_110;
    if to_kill && kz.loop_hits >= 1 && kz.last_reason != Some("infini jusqu'au kill") {
        kz.last_reason = Some("infini jusqu'au kill");
        crate::log!("[kazuyabot] f{} infini crouch jab : il atteint le % de kill avant le rebord ({:.0} % au bord) : je continue jusqu'au kill",
                    c.now.frame_count, plan::loop_end_pct(o.percent, room_now));
    }
    if !to_kill && !under_plat && !plenty && o.percent >= lo - 4.0 && o.percent <= hi + 10.0 {
        let w2 = c.world();
        let hist = kz.combo_hist.clone();
        let only = [K::Ewgf];
        let e = with_know(kz, Some(&only[..]), |k| plan::best_from(&b, os, &w2, k, 1, &hist)).filter(|e| e.value > 0.0).unwrap_or_else(|| {
            let ctx = b.ctx.unwrap_or(ICtx::Crouch);
            let lead = lead_of(kz, K::Ewgf, ctx);
            let m = data::get(K::Ewgf);
            let dir = toward(c);
            KCand { ap: Ap::Wait, dir, mv: K::Ewgf, facing: dir, wait: b.busy, press: b.busy + lead, hit_frame: b.busy + lead + m.startup.saturating_sub(1),
                    value: 1.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None }
        });

        if crate::brain::kz::chars::cjab_via_tsunami(&kz.opp_name) && kz.loop_hits >= 1 {
            let ctx = b.ctx.unwrap_or(ICtx::Crouch);
            let lead = lead_of(kz, K::DFtilt1, ctx);
            let m = data::get(K::DFtilt1);
            let dir = toward(c);
            let t = KCand { ap: Ap::Wait, dir, mv: K::DFtilt1, facing: dir, wait: b.busy, press: b.busy + lead, hit_frame: b.busy + lead + m.startup.saturating_sub(1),
                            value: 1.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
            let why = format!("infini crouch jab : {:.0} %, sortie en TSUNAMI > EWGF après {} coups (sur {} le crouch jab > EWGF n'est pas sûr)", o.percent, kz.loop_hits, kz.opp_name);
            let i = launch(c, kz, plan, &t, &why, None);
            kz.macro_next = Some((K::DFtilt1, K::Ewgf, c.now.frame_count));
            return Some(i);
        }
        let why = format!("infini crouch jab : {:.0} %, sortie en EWGF > nair > confirm après {} coups (dès {:.0} %)", o.percent, kz.loop_hits, lo);
        return Some(launch(c, kz, plan, &e, &why, None));
    }

    let room = plan::room_behind(&b, os, &w);

    if !plan::loop_reaches_kill(o.percent, room) && room < 70.0 && room >= plan::LOOP_EXIT_ROOM {
        let w2 = c.world();
        let hist = kz.combo_hist.clone();

        const EXIT: [K; 9] = [K::Ewgf, K::Nair, K::Wgf, K::Utilt1, K::DFtilt1, K::Fair, K::Uair, K::Bair, K::Dgf];
        let pick = with_know(kz, Some(&EXIT[..]), |k| plan::best_from(&b, os, &w2, k, 3, &hist));
        if let Some(e) = pick.filter(|e| e.mv != K::CrouchJab && e.value > 0.0 && (e.kills || (room < 50.0 && !under_plat))) {
            let why = format!("infini crouch jab : le rebord arrive avant le kill ({:.0} % au bord, {:.0} unités) : sortie en {} après {} coups",
                              plan::loop_end_pct(o.percent, room), room, data::get(e.mv).name, kz.loop_hits);
            return Some(launch(c, kz, plan, &e, &why, None));
        }
    }

    if plan::room_behind(&b, os, &w) < plan::LOOP_EXIT_ROOM {
        if kz.loop_hits >= 2 && kz.last_reason != Some("infini : rebord atteint") {
            kz.last_reason = Some("infini : rebord atteint");
            crate::log!("[kazuyabot] f{} infini crouch jab : rebord atteint après {} coups ({:.0} %) : sortie", c.now.frame_count, kz.loop_hits, o.percent);
        }
        return None;
    }

    let (_, _, _, pat) = kz.cdc_use();
    if c.now.me.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2 && !(pat == 1 && b.cj_reps < 2) {
        let cand = proven_cdc(c, kz, toward(c));
        let why = format!("infini crouch jab : CDC prouvé au banc, coup {} ({:.0} %)", kz.loop_hits + 1, o.percent);
        let i = launch(c, kz, plan, &cand, &why, None);
        kz.loop_watch = true;
        return Some(i);
    }
    let only = [K::CrouchJab];
    let hist = kz.combo_hist.clone();
    let cj = with_know(kz, Some(&only[..]), |k| plan::best_from(&b, os, &w, k, 1, &hist))?;
    if cj.value <= 0.0 { return None; }
    let why = format!("infini crouch jab : coup {} ({}, {:.0} %)", kz.loop_hits + 1, cj.ap.name(), o.percent);
    let i = launch(c, kz, plan, &cj, &why, None);
    kz.loop_watch = true;
    Some(i)
}

pub fn proven_cdc(c: &Ctx, kz: &KzBrain, fwd: f32) -> KCand {
    let b = kbot(c, kz);
    let lead = lead_of(kz, K::CrouchJab, ICtx::Crouch);
    with_know(kz, None, |k| {
        let s0 = plan::cdc_start(&b, k).saturating_sub(2);
        let w = s0 + k.halt.cdc_pre() + k.cdc_wait;
        KCand { ap: Ap::Cdc, dir: fwd, mv: K::CrouchJab, facing: fwd, wait: w, press: w + lead, hit_frame: w + lead + data::get(K::CrouchJab).startup - 1,
                value: 1.0, kills: false, ctx: ICtx::Crouch, aux: s0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None }
    })
}

fn demo_after(kz: &KzBrain) -> String {
    let h = &kz.combo_hist;
    if h.len() >= 2 && h[h.len() - 1] == K::Ewgf { data::get(h[h.len() - 2]).name.to_string() } else { String::new() }
}

fn para_followup(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {

    {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let near_edge = (o.pos_x - c.stage.edge_left).min(c.stage.edge_right - o.pos_x) < 14.0
            && (me.pos_x - c.stage.edge_left).min(c.stage.edge_right - me.pos_x) < 30.0;
        if c.stance.stock_lead >= 1 && near_edge && me.grounded && kz.combo_hist.last() == Some(&K::Ewgf) && !kz.in_bench
            && !crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed) { return Some(n()); }
    }

    {
        let o = &c.now.opponent;
        if kz.combo_hist.last() == Some(&K::Ewgf) && o.percent + edge_kill_bonus(c) >= 105.0 * c.body.weight / 100.0 - 8.0 {

            if kz.watch.map_or(false, |w| w.mv == K::Ewgf) { kz.watch = None; }
            if let Some((i, _)) = usmash_chase(c, kz, plan, K::Ewgf, K::Usmash) { return Some(i); }
        }
    }

    if ewgf_to_plat(c, kz) && ferps_demo_plan(c, kz.last_hit_at, toward(c)).is_some() {
        if let Some(i) = para_followup_only(c, kz, plan, None) {
            if kz.last_reason != Some("ferps avant les routes") {
                kz.last_reason = Some("ferps avant les routes");
                crate::log!("[kazuyabot] f{} sa trajectoire le pose sur la plateforme : la Ferps passe avant l'infini et les routes du labo", c.now.frame_count);
            }
            return Some(i);
        }
        if kz.para_watch.map_or(true, |w| w.planned) { return None; }
    }

    if !kz.bench_route && kz.combo_hist.len() == 1 && kz.combo_hist[0] == K::Ewgf {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let lo = finisher_window(kz).map_or(45.0, |w| w.0);
        let room = if o.pos_x >= me.pos_x { c.stage.edge_right - o.pos_x } else { o.pos_x - c.stage.edge_left };

        let low = o.percent - 16.0 <= 13.0 && kz.my_pct() < 70.0 && ewgf_hit_on_ground(kz);
        if (low && room > 20.0) || (ewgf_hit_on_ground(kz) && o.percent + 6.0 < lo && room > 45.0 && kz.cdc.works_at(o.percent)) {
            let only = [K::CrouchJab];
            if let Some(i) = para_followup_only(c, kz, plan, Some(&only[..])) {
                if kz.last_reason != Some("EWGF > infini") {
                    crate::log!("[kazuyabot] f{} EWGF d'ouverture à {:.0} % : crouch jab > INFINI (jusqu'au % du finisher, {:.0} %)", c.now.frame_count, o.percent, lo);
                    kz.last_reason = Some("EWGF > infini");
                }
                return Some(i);
            }
        }
    }

    let was_planned = kz.para_watch.map_or(true, |w| w.planned);
    let nair_fallback = |c: &Ctx, kz: &mut KzBrain, plan: &mut Plan| -> Option<BotInput> {
        let o = &c.now.opponent;
        let pre = o.percent - 16.0;
        let cj_true = pre <= 13.0 && kz.my_pct() < 70.0;

        let cj_true = cj_true && !ewgf_after_throw(kz);
        if cj_true || pre > 80.0 || kz.combo_hist.last() != Some(&K::Ewgf) || was_planned { return None; }
        let marked = kz.para_watch.map_or(false, |w| w.planned);
        if let Some(pw) = kz.para_watch.as_mut() { pw.planned = false; }
        let nair = [K::Nair];
        let r = para_followup_only(c, kz, plan, Some(&nair[..]));

        if r.is_none() && marked && kz.para_dash.is_none() { if let Some(pw) = kz.para_watch.as_mut() { pw.planned = true; } }
        let i = r?;
        if kz.last_reason != Some("EWGF > nair (repli)") {
            kz.last_reason = Some("EWGF > nair (repli)");
            crate::log!("[kazuyabot] f{} après l'EWGF à {:.0} % : la suite prévue ne passe pas : ton geste nair (toujours true à ce %)", c.now.frame_count, o.percent);
        }
        Some(i)
    };
    if let Some((nx, af)) = route_next(c, kz) {
        let only: Vec<K> = match af { Some(a) if a != nx => vec![nx, a], _ => vec![nx] };
        let r = para_followup_only(c, kz, plan, Some(&only[..]));
        if r.is_some() || nx == K::Nair { return r; }
        return nair_fallback(c, kz, plan);
    }
    let r = para_followup_only(c, kz, plan, None);
    if r.is_some() { return r; }
    if let Some(i) = nair_fallback(c, kz, plan) { return Some(i); }

    let o = &c.now.opponent;
    let near_edge = (o.pos_x - c.stage.edge_left).min(c.stage.edge_right - o.pos_x) < 30.0;
    if near_edge && kz.para_watch.map_or(false, |w| w.planned) && kz.combo_hist.last() == Some(&K::Ewgf) {
        if let Some((i, true)) = usmash_chase(c, kz, plan, K::Ewgf, K::Usmash) { return Some(i); }
    }
    None
}

pub const NB: usize = 36;
pub fn b5(pct: f32) -> usize { ((pct.max(0.0) / 5.0) as usize).min(NB - 1) }

pub struct PhysLinks { pub key: (String, i32, bool), pub t: Vec<(K, K, [f32; NB])>, pub next: usize, pub done: bool }
pub static PHYS: std::sync::Mutex<Option<PhysLinks>> = std::sync::Mutex::new(None);
const PHYS_A: [K; 6] = [K::CrouchJab, K::DFtilt1, K::Utilt1, K::Ftilt, K::Dtilt, K::Ewgf];
const PHYS_B: [K; 11] = [K::Ewgf, K::CrouchJab, K::DFtilt1, K::DBtilt, K::Utilt1, K::Dgf, K::DevilFist, K::Du, K::Usmash, K::Nair, K::Ftilt];
fn phys_link_one(c: &Ctx, kz: &KzBrain, body: crate::brain::physics::Body, a: K, b: K, pct: f32) -> bool {
    let m = data::get(a);
    if m.crumple || m.kind != data::Kind::Ground { return false; }
    let mut hit = m.hit_g;
    hit.hs_mul = kz.calib.factor(a, true);
    let stale = kz.stale.factor(a);
    let l = plan::launch(&hit, pct, &body, 1.0, true, 0.0, stale, kz.rage);
    let dmg = hit.damage * crate::brain::physics::ONE_V_ONE_DAMAGE * stale;
    let (rate, rate_t) = crate::brain::physics::speed_up(l.hitstun);

    let (frozen, kz_busy) = if a == K::Ewgf {
        let (rel, act) = kz.para_learned_at(pct + dmg).unwrap_or(((l.kb * 0.22 + 1.0).min(90.0) as u32, m.faf - m.startup));
        (rel, act)
    } else { (0, m.faf.saturating_sub(m.startup)) };
    let ox = (m.reach.x0 + m.reach.x1) * 0.5;
    let os = OppState { x: ox, y: 0.0, vx: l.vx, vy: l.vy, grounded: l.vy < 1.0, percent: pct + dmg,
                        actionable_in: frozen + plan::actionable_after(&l), body, lands_untechable: false, in_move: false, lying: false,
                        rate, rate_t, frozen, no_para: if a == K::Ewgf { crate::brain::planner::NO_PARA_FRAMES } else { 0 }, grav: 0.0, cap: 0.0 };
    let mut kb = kbot(c, kz);
    let crouch = matches!(m.how, data::How::Crouch(..));
    kb.x = 0.0; kb.y = 0.0; kb.vx = 0.0; kb.vy = 0.0; kb.facing = 1.0; kb.grounded = true; kb.has_dj = true;
    kb.busy = kz_busy; kb.in_shield = false; kb.crouch_frames = if crouch { 8 } else { 0 };
    kb.ctx = Some(if crouch { ICtx::Crouch } else { ICtx::Stand }); kb.step_frame = 0; kb.dashing = false;
    kb.cj_reps = if a == K::CrouchJab { 1 } else { 0 }; kb.repeat_in = 0; kb.smash_ok = true; kb.buffer_ok = true; kb.early_ok = a != K::CrouchJab;
    kb.jump_k = 0; kb.air_k = 0; kb.jump_held = false; kb.lsk_risk = false;
    let w = c.world();
    let only = [b];
    with_know(kz, Some(&only[..]), |k| plan::best(&kb, &os, &w, k, 1)).map_or(false, |x| x.mv == b && x.value > 0.0)
}

pub fn phys_blocks(a: K, b: K, pct: f32, opp: &str, my_pct: f32) -> bool {
    if a != K::Ewgf || !matches!(b, K::CrouchJab | K::DFtilt1 | K::Utilt1 | K::Ftilt | K::DBtilt) { return false; }
    if b == K::CrouchJab && pct - 16.0 <= 13.0 && my_pct < 70.0 { return false; }
    let Ok(g) = PHYS.try_lock() else { return false };
    let Some(p) = g.as_ref() else { return false };
    if !p.done || p.key.0 != opp { return false; }
    !p.t.iter().any(|(x, y, arr)| *x == a && *y == b && arr[b5(pct)] > 0.0)
}

pub fn phys_links_step(c: &Ctx, kz: &KzBrain) {
    if kz.opp_name.is_empty() { return; }
    let key = (kz.opp_name.clone(), (c.body.weight * 10.0) as i32, kz.rage);
    let Ok(mut g) = PHYS.lock() else { return };
    if g.as_ref().map_or(true, |p| p.key != key) { *g = Some(PhysLinks { key, t: Vec::new(), next: 0, done: false }); }
    let Some(p) = g.as_mut() else { return };
    if p.done { drop(g); all_links_step(c, kz); return; }
    let total = PHYS_A.len() * PHYS_B.len() * NB;
    let mut n = 0;
    while p.next < total && n < 2 && !plan::over_budget() {
        let i = p.next;
        let (a, b, bk) = (PHYS_A[i / (PHYS_B.len() * NB)], PHYS_B[(i / NB) % PHYS_B.len()], i % NB);
        p.next += 1; n += 1;
        if a == b && a != K::CrouchJab { continue; }
        let pct = bk as f32 * 5.0 + 2.5;
        if phys_link_one(c, kz, c.body, a, b, pct) {
            match p.t.iter_mut().find(|e| e.0 == a && e.1 == b) { Some(e) => e.2[bk] = 0.6, None => { let mut arr = [0.0; NB]; arr[bk] = 0.6; p.t.push((a, b, arr)); } }
        }
    }
    if p.next >= total && !p.done {
        p.done = true;
        let v: Vec<String> = p.t.iter().map(|(a, b, arr)| {
            let r: Vec<String> = (0..NB).filter(|i| arr[*i] > 0.0).map(|i| format!("{}", i * 5)).collect();
            format!("{} > {} ({} %)", data::get(*a).name, data::get(*b).name, r.join("/"))
        }).collect();
        crate::log!("[kazuyabot] liens TRUE calculés sur {} (poids {:.0}{}) : {} liens : {}", p.key.0, c.body.weight, if kz.rage { ", Rage" } else { "" }, p.t.len(), v.join(" ; "));
    }
}

const ALL_PATH: &str = "sd:/ultimate/kazuyabot/learned/liens_true.txt";
const ALL_VER: &str = "liens2";
pub struct AllLinks { pub loaded: bool, pub chars: Vec<(String, Vec<(K, K, [f32; NB])>)>, pub ci: usize, pub next: usize, pub cur: Vec<(K, K, [f32; NB])>, pub logged: bool }
pub static ALL: std::sync::Mutex<AllLinks> = std::sync::Mutex::new(AllLinks { loaded: false, chars: Vec::new(), ci: 0, next: 0, cur: Vec::new(), logged: false });
fn all_load(a: &mut AllLinks) {
    a.loaded = true;
    let Ok(txt) = std::fs::read_to_string(ALL_PATH) else { return };
    let mut lines = txt.lines();
    if lines.next() != Some(ALL_VER) { return; }
    let id = |n: &str| data::MOVES.iter().find(|m| m.name == n).map(|m| m.id);
    for l in lines {
        let f: Vec<&str> = l.split(';').collect();
        if f.len() < 2 { continue; }
        let name = f[0].to_string();
        let mut t: Vec<(K, K, [f32; NB])> = Vec::new();
        for e in f[1..].iter() {
            let g: Vec<&str> = e.split('>').collect();
            if g.len() != 3 { continue; }
            let (Some(x), Some(y), Ok(mask)) = (id(g[0]), id(g[1]), g[2].parse::<u64>()) else { continue };
            let mut arr = [0.0; NB];
            for i in 0..NB { if mask & (1u64 << i) != 0 { arr[i] = 0.6; } }
            t.push((x, y, arr));
        }
        if !a.chars.iter().any(|c| c.0 == name) { a.chars.push((name, t)); }
    }
}
fn all_save(a: &AllLinks) {
    let mut s = String::from(ALL_VER);
    for (name, t) in a.chars.iter() {
        s.push('\n'); s.push_str(name);
        for (x, y, arr) in t.iter() {
            let mask: u64 = (0..NB).filter(|i| arr[*i] > 0.0).map(|i| 1u64 << i).sum();
            s.push_str(&format!(";{}>{}>{}", data::get(*x).name, data::get(*y).name, mask));
        }
    }
    crate::log::write_async(ALL_PATH.to_string(), s);
}
fn all_links_step(c: &Ctx, kz: &KzBrain) {
    use crate::brain::kz::bodies::BODIES;
    let Ok(mut a) = ALL.lock() else { return };
    if !a.loaded { all_load(&mut a); }

    while a.ci < BODIES.len() && a.chars.iter().any(|ch| ch.0 == BODIES[a.ci].0) { a.ci += 1; a.next = 0; a.cur.clear(); }
    if a.ci >= BODIES.len() {
        if !a.logged { a.logged = true; crate::log!("[kazuyabot] liens TRUE calculés pour les {} persos du jeu (sauvegardés : {})", a.chars.len(), ALL_PATH); }
        return;
    }
    let (name, w, g, fs, esc, armor, tech) = BODIES[a.ci];
    let body = crate::brain::physics::Body { weight: w, gravity: g, fall_speed: fs, rage: 1.0, can_tech_footstool: tech, weak_hit_armor: armor, escape: esc };
    let total = PHYS_A.len() * PHYS_B.len() * NB;
    let mut n = 0;
    while a.next < total && n < 6 && !plan::over_budget() {
        let i = a.next;
        let (x, y, bk) = (PHYS_A[i / (PHYS_B.len() * NB)], PHYS_B[(i / NB) % PHYS_B.len()], i % NB);
        a.next += 1; n += 1;
        if x == y && x != K::CrouchJab { continue; }
        if phys_link_one(c, kz, body, x, y, bk as f32 * 5.0 + 2.5) {
            match a.cur.iter_mut().find(|e| e.0 == x && e.1 == y) { Some(e) => e.2[bk] = 0.6, None => { let mut arr = [0.0; NB]; arr[bk] = 0.6; a.cur.push((x, y, arr)); } }
        }
    }
    if a.next >= total {
        let t = std::mem::take(&mut a.cur);
        crate::log!("[kazuyabot] liens TRUE calculés pour {} (poids {:.0}, gravité {:.3}, chute {:.2}, fuite frame {}) : {} liens ({}/{} persos)",
                    name, w, g, fs, esc, t.len(), a.chars.len() + 1, BODIES.len());
        a.chars.push((name.to_string(), t));
        a.ci += 1; a.next = 0;
        all_save(&a);
    }
}
fn phys_table() -> (usize, Vec<(K, K, [f32; NB])>) {

    let live = PHYS.lock().ok().and_then(|g| g.as_ref().map(|p| (p.done, p.key.0.clone(), p.t.len() * 1000 + p.next, p.t.clone())));
    if let Some((true, _, v, t)) = live.clone() { return (v, t); }
    let name = live.as_ref().map(|l| l.1.clone()).unwrap_or_default();
    if let Ok(a) = ALL.lock() {
        if let Some(ch) = a.chars.iter().find(|ch| ch.0 == name) { return (500_000 + ch.1.len(), ch.1.clone()); }
    }
    live.map(|l| (l.2, l.3)).unwrap_or((0, Vec::new()))
}

pub fn combo_graph(kz: &KzBrain, start: K, pct: f32, weight: f32) -> Option<(Vec<K>, f32, f32, bool)> {

    type Table = Vec<(K, K, [f32; NB])>;
    static CACHE: std::sync::Mutex<Option<((String, usize, usize, usize), Table)>> = std::sync::Mutex::new(None);
    let (pv, phys) = phys_table();
    let key = (kz.opp_name.clone(), kz.book.rows.len(), kz.combo_demos.len(), pv);
    let table: Table = {
        let Ok(mut cache) = CACHE.lock() else { return None };
        if cache.as_ref().map_or(true, |c| c.0 != key) {
            let opp = kz.opp_name.as_str();
            let id_of = |n: &str| data::MOVES.iter().find(|m| m.name == n).map(|m| m.id);
            let mut t: Table = Vec::new();
            let mut add = |a: K, b2: K, bucket: usize, p: f32, t: &mut Table| {
                match t.iter_mut().find(|e| e.0 == a && e.1 == b2) { Some(e) => e.2[bucket] = e.2[bucket].max(p), None => { let mut arr = [0.0; NB]; arr[bucket] = p; t.push((a, b2, arr)); } }
            };
            for r in kz.book.rows.iter().filter(|r| r.0 == opp && r.4 >= 2 && r.5 > 0) {
                if let (Some(a), Some(b2)) = (id_of(&r.1), id_of(&r.2)) {
                    if a == K::Nair && crate::brain::kz::bench::is_jab(b2) { continue; }
                    for sb in 0..4 { add(a, b2, ((r.3 as usize) * 4 + sb).min(NB - 1), (r.5 as f32 + 0.5) / (r.4 as f32 + 1.0), &mut t); }
                }
            }
            for d in kz.combo_demos.iter() {
                for j in 1..d.moves.len() {
                    let crumple = d.moves[..j].iter().any(|m| m.0 == "demon god fist" || m.0 == "devil fist") && d.moves[j].1 <= 75;
                    if !(d.moves[j].3 || crumple) { continue; }
                    if let (Some(a), Some(b2)) = (id_of(&d.moves[j - 1].0), id_of(&d.moves[j].0)) {
                        if crate::brain::kz::bench::is_jab(b2) { continue; }
                        if a == K::Nair && b2 == K::Du { continue; }

                        let bk = b5(d.moves[j].4);
                        for bb in bk.saturating_sub(2)..=(bk + 2).min(NB - 1) { add(a, b2, bb, 0.85, &mut t); }
                    }
                }
            }

            for (a, b2, arr) in phys.iter() {
                if *a == K::Nair && crate::brain::kz::bench::is_jab(*b2) { continue; }
                for bk in 0..NB { if arr[bk] > 0.0 { add(*a, *b2, bk, arr[bk], &mut t); } }
            }
            *cache = Some((key, t));
        }
        cache.as_ref().map(|c| c.1.clone()).unwrap_or_default()
    };
    let kill_pct = |k: K| -> Option<f32> {

        let base = match k { K::Usmash => 105.0, K::Fsmash => 95.0, K::Dsmash => 110.0, K::Wings | K::WingsAir => 115.0,
                             K::Du => 120.0, K::RageDrive => 100.0, K::Bair => 130.0, K::Fair => 140.0, K::Ewgf => 150.0, _ => return None };
        Some(base * weight / 100.0)
    };
    fn dfs(from: K, pct: f32, p: f32, depth: usize, route: &mut Vec<K>, best: &mut Option<(Vec<K>, f32, f32, bool)>, acc: f32,
           table: &[(K, K, [f32; NB])], kill_pct: &dyn Fn(K) -> Option<f32>) {
        let bucket = b5(pct);
        let mut cands: Vec<(K, f32)> = table.iter().filter(|e| e.0 == from && !(e.0 == K::CrouchJab && e.1 == K::CrouchJab))
            .map(|e| (e.1, e.2[bucket])).filter(|x| x.1 > 0.0).collect();
        cands.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap_or(std::cmp::Ordering::Equal));
        for (b2, pl) in cands.into_iter().take(5) {
            let pc = p * pl;
            if pc < 0.2 { continue; }
            let dmg = data::get(b2).hit_g.damage.max(data::get(b2).hit_a.damage) * crate::brain::physics::ONE_V_ONE_DAMAGE;
            route.push(b2);
            let kills = kill_pct(b2).map_or(false, |kp| pct >= kp);

            let v = acc + pc * dmg + if kills { 150.0 * pc } else { 0.0 };
            if best.as_ref().map_or(true, |bb| v > bb.1) { *best = Some((route.clone(), v, pc, kills)); }
            if !kills && depth > 1 { dfs(b2, pct + dmg, pc, depth - 1, route, best, acc + pc * dmg, table, kill_pct); }
            route.pop();
        }
    }
    let mut best = None;
    let mut route = Vec::new();
    dfs(start, pct, 1.0, 6, &mut route, &mut best, 0.0, &table, &kill_pct);
    best
}

pub fn crack_shoot_prep(c: &Ctx) -> bool {
    let o = &c.now.opponent;
    c.mu.name.to_lowercase().contains("terry") && o.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S && !o.in_hitstun() && !o.can_act
}

fn crack_shoot_ewgf(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    if !crack_shoot_prep(c) { return None; }
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    let d = c.now.distance_x();
    if !me.grounded || me.in_hitstun() || d > 58.0 || (o.pos_y - me.pos_y) > 12.0 || frame < kz.ewgf_block_until { return None; }
    if me.status == *FIGHTER_STATUS_KIND_DASH {
        let r = dash_ewgf(c, kz, plan, "son Crack Shoot : EWGF depuis le dash", 0, None, None);
        if r.is_some() { kz.cs_ewgf_at = frame; }
        return r;
    }
    if busy(me) > 0 || kz.cd_run.is_some() { return None; }
    let b = kbot(c, kz);
    let ctx = b.ctx.unwrap_or(ICtx::Stand);
    let lead = lead_of(kz, K::Ewgf, ctx);
    let need = lead + data::get(K::Ewgf).startup;
    let t_hit = o.lag_left as f32 + ((d - 12.0).max(0.0) / 3.8) + 2.0;
    if t_hit - 2.0 > need as f32 + 1.0 {
        if kz.last_reason != Some("son Crack Shoot : j'attends pour l'EWGF") {
            kz.last_reason = Some("son Crack Shoot : j'attends pour l'EWGF");
            crate::log!("[kazuyabot] f{} son CRACK SHOOT (préparation, lui à {:.0}) : il arrive dans ~{:.0} f, l'EWGF en prend {} : j'attends sur place", frame, d, t_hit, need);
        }
        *plan = Plan::Idle; kz.commit = None; kz.cmd.cancel();
        return Some(n());
    }
    crate::log!("[kazuyabot] f{} son CRACK SHOOT (préparation, lui à {:.0}, il arrive dans ~{:.0} f) : EWGF tout de suite", frame, d, t_hit);
    kz.cs_ewgf_at = frame;
    kz.sits.note("EWGF dans son Crack Shoot");
    if let Some(i) = try_now(c, kz, plan, &[K::Ewgf], 14, 1, "son Crack Shoot : EWGF dedans") { return Some(i); }

    let dir = toward(c);
    let cand = KCand { ap: Ap::Wait, dir, mv: K::Ewgf, facing: dir, wait: 0, press: lead, hit_frame: lead + data::get(K::Ewgf).startup.saturating_sub(1),
                       value: 1.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
    kz.watch = None;
    Some(launch(c, kz, plan, &cand, "son Crack Shoot : EWGF dedans (sur place)", None))
}

pub fn lag_overcount(o: &FighterSnapshot) -> u32 {
    if o.motion == 0xa18b4d5e5 && o.lag_left > 3 { 3 } else { 0 }
}
fn ewgf_usmash_time(c: &Ctx) -> bool {
    let o = &c.now.opponent;
    o.percent + edge_kill_bonus(c) >= 100.0
}

pub fn ewgf_after_throw(kz: &KzBrain) -> bool {
    let h = &kz.combo_hist;
    h.len() >= 2 && h[h.len() - 1] == K::Ewgf && h[h.len() - 2] == K::Grab
}

fn usmash_fall(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, why: &'static str) -> Option<(BotInput, bool)> {
    if kz.in_usmash_chase { return None; }
    if kz.watch.map_or(false, |w| w.mv == K::Ewgf) { kz.watch = None; }
    kz.in_usmash_chase = true;
    let r = usmash_chase(c, kz, plan, K::Ewgf, K::Usmash);
    kz.in_usmash_chase = false;
    if let Some((_, true)) = r {
        crate::log!("[kazuyabot] f{} après l'EWGF à {:.0} % : {}", c.now.frame_count, c.now.opponent.percent, why);
    }
    r
}

fn side_b_on_fall(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if !(50.0..=95.0).contains(&o.percent) || kz.commit.is_some() || busy_kz(c, kz) > 0 { return None; }
    if kz.wgs_nair_at != 0 && frame <= kz.wgs_nair_at + 300 { return None; }
    if !nair_finishers(c, kz).contains(&K::DevilFist) { return None; }
    let m = data::get(K::DevilFist);
    let lat = kz.latency();
    let lead = lead_of(kz, K::DevilFist, ICtx::Stand);
    let first = lead + lat + m.startup.saturating_sub(1);
    let hs = o.hitstun_left.max(0.0) as u32;

    let t_hit = (first..=hs.min(60)).find(|&t| {
        let (px, py, _) = opp_pred(c, t);
        py - me.pos_y <= m.reach.y1 - 1.0 && (px - me.pos_x).abs() <= SIDE_B_TRAVEL
    })?;
    if t_hit + 1 > hs { return None; }

    if t_hit > first + 1 { return Some(n()); }
    let dir = toward(c);
    let cand = KCand { ap: Ap::Wait, dir, mv: K::DevilFist, facing: dir, wait: 0, press: lead, hit_frame: first,
                       value: 1.0, kills: false, ctx: ICtx::Stand, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
    let why = format!("side B sur sa chute après l'EWGF à {:.0} % (contact dans {} f, son hitstun {} f) > confirm", o.percent, t_hit, hs);
    Some(launch(c, kz, plan, &cand, &why, None))
}

pub const SIDE_B_TRAVEL: f32 = 24.0;
const WHY_NOTHING: &str = "aucune autre suite ne passe : up smash sur sa chute plutôt que rien";

fn edge_kill_bonus(c: &Ctx) -> f32 {
    let o = &c.now.opponent;
    let to_edge = (o.pos_x - c.stage.edge_left).min(c.stage.edge_right - o.pos_x).max(0.0);
    let side = if to_edge < 60.0 { (60.0 - to_edge) / 60.0 * 20.0 } else { 0.0 };
    let high = (o.pos_y / 60.0).clamp(0.0, 1.0) * 5.0;
    side + high
}

fn combo_down(c: &Ctx, kz: &KzBrain) -> bool {
    let o = &c.now.opponent;
    stuck_down(o) || (!o.can_act && !o.in_shield && !o.is_held() && !o.on_rebirth() && o.status != *FIGHTER_STATUS_KIND_DEAD
        && kz.combo_hist.last().map_or(false, |k| matches!(k, K::Dgf | K::DevilFist | K::DBtilt))
        && c.now.frame_count <= kz.last_hit_at + 120)
}
fn stuck_down(o: &crate::game_state::FighterSnapshot) -> bool {
    !o.can_act && !o.in_shield && !o.is_held() && !o.on_rebirth() && o.status != *FIGHTER_STATUS_KIND_DEAD && o.lag_left == 0
}

static ROUTE_LOGGED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn route_next(c: &Ctx, kz: &KzBrain) -> Option<(K, Option<K>)> {

    if let Some(&last) = kz.combo_hist.last() {
        if last != K::CrouchJab {
            if let Some((r, v, pc, kills)) = combo_graph(kz, last, c.now.opponent.percent + edge_kill_bonus(c), c.body.weight) {

                if (kills && pc >= 0.35) || (r.len() >= 2 && v >= 20.0) {
                    let key = kz.last_hit_at;
                    if ROUTE_LOGGED.swap(key, std::sync::atomic::Ordering::Relaxed) != key {
                        let names: Vec<&str> = std::iter::once(last).chain(r.iter().copied()).map(|k| data::get(k).name).collect();
                        crate::log!("[kazuyabot] f{} combo le plus rentable prévu : {} ({}{:.0} % de chances, valeur {:.0})", c.now.frame_count,
                                    names.join(" > "), if kills { "KILL, " } else { "" }, pc * 100.0, v);
                    }
                    return Some((r[0], r.get(1).copied()));
                }
            }
        }
    }
    route_next_known(c, kz)
}

fn route_next_known(c: &Ctx, kz: &KzBrain) -> Option<(K, Option<K>)> {
    use crate::brain::kz::bench;
    if kz.opp_name.is_empty() || kz.combo_hist.is_empty() { return None; }
    let (me, o) = (&c.now.me, &c.now.opponent);
    let hist = &kz.combo_hist;
    let room = if o.pos_x >= me.pos_x { c.stage.edge_right - o.pos_x } else { o.pos_x - c.stage.edge_left };
    let mut best: Option<((bool, usize), K, Option<K>)> = None;
    for (seq, pcts) in bench::NAIR_ROUTES.iter().chain(bench::ROUTES.iter()) {
        for i in 1..seq.len() {
            if hist.len() < i || hist[hist.len() - i..] != seq[..i] { continue; }
            let dmg: f32 = seq[..i].iter().map(|k| { let m = data::get(*k); m.hit_g.damage.max(m.hit_a.damage) }).sum::<f32>() * crate::brain::physics::ONE_V_ONE_DAMAGE;
            let start = o.percent - dmg;
            let kills = matches!(seq.last(), Some(K::Usmash | K::Fsmash | K::WingsAir));
            if seq[0] == K::CrouchJab && plan::loop_reaches_kill(o.percent, room) && !kills { continue; }
            let ok = pcts.iter().any(|p| (start - *p as f32).abs() <= 6.0 && kz.book.is_mastered(&kz.opp_name, &format!("{} à {} %", bench::route_name(seq), p)));
            if !ok { continue; }
            let key = (kills, seq.len());
            if best.map_or(true, |(bk, _, _)| key > bk) { best = Some((key, seq[i], seq.get(i + 1).copied())); }
        }
    }

    for d in kz.combo_demos.iter() {
        let seq: Vec<K> = d.moves.iter().filter_map(|m| data::MOVES.iter().find(|x| x.name == m.0).map(|x| x.id)).collect();
        if seq.len() != d.moves.len() || seq.len() < 3 { continue; }

        let jab_at = seq.iter().position(|k| crate::brain::kz::bench::is_jab(*k)).unwrap_or(seq.len());
        let seq: Vec<K> = seq[..jab_at].to_vec();
        if seq.len() < 3 { continue; }
        let mut ok_len = 1;
        for j in 1..seq.len() {
            let crumple = seq[..j].iter().any(|k| matches!(k, K::Dgf | K::DevilFist)) && d.moves[j].1 <= 75;
            if d.moves[j].3 || crumple { ok_len = j + 1; } else { break; }
        }
        if ok_len < 3 { continue; }
        let seq = &seq[..ok_len];
        let kills = matches!(seq.last(), Some(K::Usmash | K::Fsmash | K::WingsAir | K::Wings));

        for st in 0..seq.len() {

            for i in (if seq[st] == K::Ewgf { 1 } else { 2 })..seq.len() - st {
                if hist.len() < i || hist[hist.len() - i..] != seq[st..st + i] { continue; }

                if (o.percent - d.moves[st + i].4).abs() > 15.0 { continue; }
                if seq[st + i] == K::Du && seq[st + i - 1] == K::Nair { continue; }
                if seq[st] == K::CrouchJab && plan::loop_reaches_kill(o.percent, room) && !kills { continue; }
                let key = (kills, i + 1 + (seq.len() - st - i) / 2);
                if best.map_or(true, |(bk, _, _)| key > bk) { best = Some((key, seq[st + i], seq.get(st + i + 1).copied())); }
            }
        }
    }
    best.map(|(_, nx, af)| (nx, af))
}

pub fn confirm_macro_on(kz: &KzBrain) -> bool {
    kz.book.mastered.iter().any(|m| m.1.contains("demon god fist > dbtilt > dftilt") || m.1.contains("devil fist > dbtilt > dftilt"))
}

pub fn tsunami_ewgf_no(kz: &KzBrain) -> bool {
    crate::brain::kz::chars::of(&kz.opp_name).map_or(false, |r| r.tsunami_ewgf == crate::brain::kz::chars::Tri::N)
}
pub fn confirm_next(kz: &KzBrain, prev: K) -> Option<K> {

    use crate::brain::kz::chars::{self, Tri};
    let r = chars::of(&kz.opp_name).filter(|r| r.tsunami_ewgf == Tri::N);
    return match prev {
        K::Dgf | K::DevilFist => Some(K::DBtilt),
        K::DBtilt => Some(match r { Some(r) if r.trip_ewgf == Tri::Y => K::Ewgf, Some(r) if r.trip_utilt == Tri::Y => K::Utilt1, _ => K::DFtilt1 }),
        K::DFtilt1 => if r.is_some() { None } else { Some(K::Ewgf) },
        _ => None,
    };
    #[allow(unreachable_code)]
    if !matches!(prev, K::Dgf | K::DevilFist | K::DBtilt | K::DFtilt1) { return None; }
    let pn = data::get(prev).name;
    let mut counts: Vec<(&str, u32)> = Vec::new();
    for d in kz.combo_demos.iter() {
        for j in 1..d.moves.len() {
            if d.moves[j - 1].0 != pn { continue; }
            let nn = d.moves[j].0.as_str();
            let Some(k) = data::MOVES.iter().find(|x| x.name == nn).map(|x| x.id) else { continue };
            if crate::brain::kz::bench::is_jab(k) { continue; }
            match counts.iter_mut().find(|c| c.0 == nn) { Some(c) => c.1 += 1, None => counts.push((nn, 1)) }
        }
    }
    let best = counts.iter().max_by_key(|c| c.1)?.0;
    data::MOVES.iter().find(|x| x.name == best).map(|x| x.id)
}

pub fn finisher_after_nair(c: &Ctx, kz: &KzBrain) -> Option<K> {
    if kz.combo_hist.last() != Some(&K::Nair) { return None; }
    let nairs = kz.combo_hist.iter().filter(|k| **k == K::Nair).count();
    let pct = c.now.opponent.percent;

    let thr: f32 = if kz.rage { 52.0 } else { 60.0 };

    let thr = crate::brain::kz::chars::of(&kz.opp_name).map_or(thr, |r| thr.min(r.end_low + 26.0 + if kz.rage { -8.0 } else { 8.0 }));
    if nairs >= 2 || pct >= thr { Some(K::DevilFist) } else { None }
}

pub fn true_check(c: &Ctx, mv: K, free_at: u64) -> (u64, u64, bool) {
    let o = &c.now.opponent;
    let m = data::get(mv);

    let lead = if matches!(m.how, data::How::Uncrouch) { m.lead } else { 0 };
    let contact = free_at + lead as u64 + m.startup.saturating_sub(1) as u64;
    let opp_free = c.now.frame_count + o.hitstun_left.max(0.0).ceil() as u64;
    (contact, opp_free, contact <= opp_free)
}
pub fn finisher_try(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, since: u64) -> Option<(BotInput, bool)> {
    let _ = since;
    if finisher_after_nair(c, kz).is_none() { return None; }

    let fins = nair_finishers(c, kz);
    if fins[0] != K::DevilFist && kz.fin_nair != kz.nair_hit_at {
        let (f, b) = finisher_plats(c);
        crate::log!("[kazuyabot] f{} finisher après le nair : {} (plateforme devant {} / derrière {}{})", c.now.frame_count, data::get(fins[0]).name, f, b,
                    if kz.wgs_nair_at != 0 && c.now.frame_count <= kz.wgs_nair_at + 300 { " ; suite d'un Wind God Step" } else { "" });
    }
    finisher_try_with(c, kz, plan, &fins)
}

pub fn nair_finishers(c: &Ctx, kz: &KzBrain) -> Vec<K> {
    if kz.wgs_nair_at != 0 && c.now.frame_count <= kz.wgs_nair_at + 300 { return vec![K::Dgf]; }
    let (fwd_plat, back_plat) = finisher_plats(c);
    match (fwd_plat, back_plat) {
        (true, false) => vec![K::DevilFist],
        (false, true) => vec![K::Dgf],

        _ => {
            let o = &c.now.opponent;
            let near_edge = (o.pos_x - c.stage.edge_left).min(c.stage.edge_right - o.pos_x) < 35.0;
            if near_edge && (55.0..=125.0).contains(&o.percent) { vec![K::Dgf, K::DevilFist] } else { vec![K::DevilFist, K::Dgf] }
        }
    }
}

pub fn finisher_plats(c: &Ctx) -> (bool, bool) {
    let o = &c.now.opponent;
    let fwd = toward(c);
    let w = c.world();
    let over = |x: f32| w.plats[..w.n_plats.min(4)].iter().any(|&(py, x0, x1)| py - o.pos_y >= 8.0 && py - o.pos_y <= 50.0 && x >= x0 - 6.0 && x <= x1 + 6.0);
    (over(o.pos_x + fwd * FIN_FWD_ZONE), over(o.pos_x - fwd * FIN_BACK_ZONE))
}

pub const FIN_FWD_ZONE: f32 = 18.0;
pub const FIN_BACK_ZONE: f32 = 14.0;

pub const DGF_FROM_LANDING: u32 = 3;

pub fn finisher_try_with(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, moves: &[K]) -> Option<(BotInput, bool)> {
    if kz.combo_hist.last() != Some(&K::Nair) { return None; }
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if kz.watch.is_some() || kz.fin_nair == kz.nair_hit_at || frame > kz.nair_hit_at + 50 || me.in_hitstun() { return None; }
    if !(o.in_hitstun() || o.frozen || stuck_down(o)) { return None; }
    if !me.grounded { return Some((n(), false)); }
    if kz.fin_land_at <= kz.nair_hit_at { kz.fin_land_at = frame; }

    let spiked = kz.last_spike.map_or(false, |(f, s)| s && f >= kz.nair_hit_at);

    let below = o.pos_y < me.pos_y - 10.0 || c.stage.offstage(o.pos_x, o.pos_y);
    if !spiked || o.pos_y - me.pos_y > data::get(K::DevilFist).reach.y1 || below {
        if kz.fin_nair != kz.nair_hit_at {
            crate::log!("[kazuyabot] f{} finisher après le nair : pas de Devil Fist ({})", frame, if !spiked { "le nair n'a pas spiké" } else if below { "il est plus bas / hors de la scène" } else { "il est trop haut" });
            kz.fin_nair = kz.nair_hit_at;
        }
        return None;
    }

    let free_at = kz.fin_land_at + data::get(K::Nair).landing_lag as u64;

    let mut pick: Option<K> = None;
    let mut notes: Vec<String> = Vec::new();
    for &mv in moves {

        let (ct, of, ok0) = if mv == K::Dgf {
            let ct = free_at + DGF_FROM_LANDING as u64 + data::get(K::Dgf).startup.saturating_sub(1) as u64;
            let of = frame + o.hitstun_left.max(0.0).ceil() as u64;
            (ct, of, ct <= of)
        } else { true_check(c, mv, free_at) };

        let strict = ok0 && ct + 1 <= of;
        let lab_now = crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed);

        let class = if strict { 0 } else if ct <= of + 3 { (ct + 1 - of) as usize } else { 9 };

        let nairs = kz.combo_hist.iter().filter(|k| **k == K::Nair).count();

        let _ = (nairs, lab_now);
        let ok = strict;
        notes.push(format!("{} contact f{} / son hitstun finit f{} : {}", data::get(mv).name, ct, of,
                           if strict { "TRUE".to_string() } else { format!("pas true ({} f trop tard)", ct + 1 - of.min(ct + 1)) }));
        if ok && pick.is_none() { pick = Some(mv); kz.fin_class = class.min(4); }
    }
    let Some(nx) = pick else {
        if kz.fin_nair != kz.nair_hit_at {
            crate::log!("[kazuyabot] f{} finisher après le nair à {:.0} % : rien de true ({}) -> l'EWGF s'il est true", frame, o.percent, notes.join(" ; "));
            kz.fin_nair = kz.nair_hit_at;
        }
        return None;
    };
    let m = data::get(nx);
    if nx == K::Dgf {

        if frame + kz.lat_extra() as u64 <= free_at { return Some((st(0.0, -1.0), false)); }
        let a = BotInput { attack: true, ..n() };
        *plan = Plan::absolute(vec![Step::Hold(1, n()), Step::Hold(2, a), Step::Hold(1, n())], true);
        kz.commit = None; kz.watch = None; kz.cmd.cancel();
        kz.fin_pending = true;
        kz.fin_nair = kz.nair_hit_at;
        crate::log!("[kazuyabot] f{} finisher après le nair à {:.0} % : demon god fist depuis l'accroupi du lag d'atterrissage ({}) > confirm", frame, o.percent, notes.join(" ; "));
        return Some((phases::run_plan(plan, c.f).unwrap_or_default(), true));
    }
    let lead = lead_of(kz, nx, ICtx::Stand);
    let lat = kz.latency();

    if frame + (lead + lat) as u64 + 1 < free_at { return Some((n(), false)); }
    let dir = toward(c);
    let cand = KCand { ap: Ap::Wait, dir, mv: nx, facing: dir, wait: 0, press: lead, hit_frame: lead + lat + m.startup.saturating_sub(1),
                       value: 1.0, kills: false, ctx: ICtx::Stand, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
    let why = format!("{} après le nair : TRUE d'après son hitstun ({})", m.name, notes.join(" ; "));
    let i = launch(c, kz, plan, &cand, &why, None);
    kz.fin_pending = true;
    kz.fin_nair = kz.nair_hit_at;
    let nairs = kz.combo_hist.iter().filter(|k| **k == K::Nair).count();
    crate::log!("[kazuyabot] f{} finisher après le {}e nair à {:.0} %{} : {} > confirm", frame, nairs, o.percent, if kz.rage { " (Rage)" } else { "" }, m.name);
    Some((i, true))
}

fn route_followup(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {

    if let Some((i, _)) = finisher_try(c, kz, plan, kz.last_hit_at.saturating_sub(200)) { return Some(i); }

    if confirm_macro_on(kz) {
        if let Some(prev) = kz.combo_hist.last().copied() {
            if let Some(nx) = confirm_next(kz, prev) {
                if let Some((i, _)) = demo_forced_followup(c, kz, plan, prev, nx, kz.last_hit_at.saturating_sub(200)) { return Some(i); }
            }
        }
    }
    let (nx, af) = route_next(c, kz)?;

    let (nx, af) = if nx == K::DevilFist && kz.combo_hist.last() == Some(&K::Nair) && c.now.opponent.percent < 70.0 { (K::Ewgf, None) } else { (nx, af) };
    if nx == K::Ewgf { if let Some(i) = ewgf_landing_buffer(c, kz, plan) { return Some(i); } }

    if nx == K::Ewgf && kz.combo_hist.last() == Some(&K::Nair) && kz.last_spike.map_or(true, |(f, sp)| f < kz.nair_hit_at || !sp) { return None; }
    if nx == K::Ewgf && ewgf_too_early(c, kz) { return Some(n()); }
    let o = &c.now.opponent;
    if !(o.in_hitstun() || o.frozen || stuck_down(o)) || o.in_hitlag || c.now.me.in_hitstun() { return None; }
    let only: Vec<K> = match af { Some(a) if a != nx => vec![nx, a], _ => vec![nx] };
    if data::get(nx).kind != data::Kind::Air {
        if let Some(i) = landing_followup(c, kz, plan, Some(&only[..])) { return Some(i); }
    }
    let os = combo_state(c, kz);
    let b = kbot(c, kz);
    let w = c.world();
    let hist = kz.combo_hist.clone();
    let depth = if af.is_some() { 2 } else { 1 };
    let root = [nx];
    let best = with_know(kz, Some(&only[..]), |k| plan::best_root(&b, &os, &w, k, depth, &hist, Some(&root[..]))).filter(|x| x.value > 0.0);
    let Some(best) = best else {
        let prev = *kz.combo_hist.last()?;
        if let Some((i, _)) = usmash_chase(c, kz, plan, prev, nx) { return Some(i); }
        return demo_forced_followup(c, kz, plan, prev, nx, kz.last_hit_at.saturating_sub(200)).map(|(i, _)| i);
    };
    let why = format!("route maîtrisée au labo : {}{}", data::get(nx).name, di_note(c, kz));
    Some(launch(c, kz, plan, &best, &why, None))
}

pub(crate) fn nair_resync(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) {
    let Some((hit, exp, jump_idx, n_steps)) = kz.nair_sync else { return };
    let frame = c.now.frame_count;
    if kz.last_hit_at != hit || frame > hit + 70 { kz.nair_sync = None; return; }
    let Some(r) = kz.last_release.filter(|r| *r > hit) else { return };
    kz.nair_sync = None;
    let delta = (r as i64 - exp as i64).clamp(-12, 12);
    let Plan::Running { steps, index, left, .. } = plan else { return };
    if steps.len() != n_steps || jump_idx >= steps.len() { return; }

    let adv = {
        let o = &c.now.opponent;
        let nair_idx = (*index..steps.len()).find(|&k| matches!(&steps[k], Step::Hold(_, b) if b.attack) || matches!(&steps[k], Step::NairWhen(..)));
        match nair_idx.filter(|&k| k > *index && *index < jump_idx && o.hitstun_left > 0.0) {
            Some(k) => {
                let to_press: i64 = *left as i64 + steps[*index + 1..k].iter().map(|s| phases::step_len(s) as i64).sum::<i64>() + delta;
                let contact = to_press + kz.lat_extra() as i64 + 7;

                let hit_end = if kz.lat_extra() > 0 { opp_now(c, kz).actionable_in as i64 + kz.lat_extra() as i64 - 3 } else { (o.hitstun_left * 0.77) as i64 - 1 };
                let over = (contact - hit_end).clamp(0, 5);
                if over > 0 { crate::log!("[kazuyabot] f{} EWGF > nair : le nair toucherait dans {} f, son hitstun finit dans {} f : saut avancé de {} f", frame, contact, hit_end + 1, over); }
                over
            }
            None => 0,
        }
    };
    let delta = delta - adv;
    if delta == 0 { return; }
    if *index >= jump_idx {
        crate::log!("[kazuyabot] f{} EWGF > nair : sa sortie de paralysie {} f {} que prévu, mais le saut est déjà parti", frame, delta.abs(), if delta < 0 { "plus tôt" } else { "plus tard" });
        return;
    }
    let before: i64 = *left as i64 + steps[*index + 1..jump_idx].iter().map(|s| phases::step_len(s) as i64).sum::<i64>();
    if delta > 0 { *left += delta as u32; }
    else {
        let mut cut = (-delta).min(before);
        let c0 = cut.min(*left as i64);
        *left -= c0 as u32;
        cut -= c0;
        for k in *index + 1..jump_idx {
            if cut == 0 { break; }
            let n0 = phases::step_len(&steps[k]) as i64;
            let ck = cut.min(n0);
            phases::set_step_len(&mut steps[k], (n0 - ck) as u32);
            cut -= ck;
        }
    }
    crate::log!("[kazuyabot] f{} EWGF > nair : sa sortie de paralysie {} f {} que prévu : saut recalé (il restait {} f avant le saut)", frame, delta.abs(),
                if delta < 0 { "plus tôt" } else { "plus tard" }, before);
}

pub fn para_followup_only(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, only: Option<&[K]>) -> Option<BotInput> {
    kz.para_dash = None;
    let w = kz.para_watch?;
    if w.planned || w.release.is_some() { return None; }
    let (me, o) = (&c.now.me, &c.now.opponent);

    let arm = kz.arm_override.or_else(|| kz.nair_arms.best_robust(&kz.opp_name, o.percent)).or_else(|| kz.nair_arms.best(&kz.opp_name, o.percent)).unwrap_or(2);
    let (arm_g, arm_shift) = crate::brain::kz::NairArms::parts(arm);
    let arm_dash = true;

    let demo_dash = crate::brain::kz::demo_template(&kz.demos).map_or(false, |d| d.2 >= 5);
    if !kz.arm_lock { kz.dash_nair = arm_dash || demo_dash; }
    if me.in_hitstun() { return None; }
    let frame = c.now.frame_count;
    let elapsed = frame.saturating_sub(w.hit) as u32;
    let m = data::get(K::Ewgf);
    let mut hit = if w.grounded { m.hit_g } else { m.hit_a };
    hit.hs_mul = kz.calib.factor(K::Ewgf, w.grounded);
    let stale = kz.stale.factor(K::Ewgf);
    let rage = kz.rage;
    let dmg = hit.damage * crate::brain::physics::ONE_V_ONE_DAMAGE * stale * if rage { ks::RAGE_DAMAGE } else { 1.0 };
    let pre = (o.percent - dmg).max(0.0);
    let facing = w.facing.signum();
    let l0 = plan::launch(&hit, pre, &c.body, facing, w.grounded, 0.0, stale, rage);
    let own = ((dmg * 0.65 + 6.0) * 0.3) as u32;

    let (rel, act) = kz.para_learned_at(kz.opp_pct_eff).unwrap_or(((l0.kb * 0.22 + 1.0).min(90.0) as u32, m.faf - m.startup + own));
    let lat = kz.lat_extra();

    let busy_true = act.saturating_sub(elapsed + 1);

    if busy_true > lat + 2 { return None; }

    let rem = (rel.saturating_sub(elapsed + 1) as i32 + arm_shift).max(0) as u32;
    let wd = c.world();
    let mut b = kbot(c, kz);
    b.busy = busy_true.saturating_sub(lat);
    b.smash_ok = true;
    b.buffer_ok = true;
    let state = |di: f32| {
        let l = plan::launch(&hit, pre, &c.body, facing, w.grounded, di, stale, rage);
        let (rate, rate_t) = crate::brain::physics::speed_up(l.hitstun);
        let os = OppState { x: o.pos_x, y: o.pos_y, vx: l.vx, vy: l.vy, grounded: false, percent: o.percent,
                            actionable_in: rem + plan::actionable_after(&l), body: c.body, lands_untechable: false, in_move: false, lying: false, rate, rate_t, frozen: rem,

                            no_para: if o.invalid_para > 0 { o.invalid_para as u32 } else { crate::brain::planner::NO_PARA_FRAMES.saturating_sub(elapsed + 1) }, grav: 0.0, cap: 0.0 };
        advance_opp(os, &wd, lat)
    };

    let a = hit.angle.to_radians();
    let (ldx, ldy) = (a.cos() * facing, a.sin());
    let di = (facing * (ldx * o.stick_y - ldy * o.stick_x)).clamp(-1.0, 1.0);

    let held = (o.stick_x * o.stick_x + o.stick_y * o.stick_y).sqrt() > 0.3;
    let spread = if held || only.is_some() { 0.15 } else { 0.6 };
    let mut states = [state(di), state((di - spread).max(-1.0)), state((di + spread).min(1.0))];

    let rise = if o.frozen || kz.paralysis_elapsed(frame).is_some() { 38.0 } else { 0.0 };
    let over_plat = ewgf_to_plat(c, kz);
    if kz.last_hit_mv == Some(K::Ewgf) && kz.ferps_dec_at != kz.last_hit_at {
        if let Some((_, why)) = ewgf_ferps_decision(c, kz) {
            kz.ferps_dec_at = kz.last_hit_at;
            crate::log!("[kazuyabot] f{} Ferps ? sa trajectoire après l'EWGF : {}", frame, why);
        }
    }
    let ferps_first = only.is_none() && me.grounded && kz.ferps_ok_now() && kz.last_hit_mv == Some(K::Ewgf)
        && over_plat
        && ferps_demo_plan(c, kz.last_hit_at, toward(c)).is_some();

    let ad_out = !kz.in_bench && !crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed) && kz.opp_ad_escape >= 0.5;
    if ad_out && kz.last_hit_mv == Some(K::Ewgf) && kz.ferps_why_at != kz.last_hit_at + 1 {
        kz.ferps_why_at = kz.last_hit_at + 1;
        crate::log!("[kazuyabot] f{} après l'EWGF : il sort en airdodge {:.0} % du temps : le nair seulement s'il touche avant la fin de son hitstun", frame, kz.opp_ad_escape * 100.0);
    }

    let wants_nair = only.map_or(true, |x| x.first() == Some(&K::Nair)) && !ferps_first;

    if over_plat && kz.last_hit_mv == Some(K::Ewgf) { kz.ferps_skip_at = kz.last_hit_at; }
    if over_plat && !ferps_first && kz.last_hit_mv == Some(K::Ewgf) && kz.ferps_why_at != kz.last_hit_at {
        kz.ferps_why_at = kz.last_hit_at;
        let pl: Vec<String> = wd.plats[..wd.n_plats.min(4)].iter().map(|p| format!("y{:.0} x{:.0}..{:.0}", p.0, p.1, p.2)).collect();

        let plan_ok = ferps_demo_plan(c, kz.last_hit_at, toward(c)).is_some();
        crate::log!("[kazuyabot] f{} Ferps PAS lancée alors qu'il va au-dessus d'une plateforme : au sol {} | permise {} | route imposée (labo) {} | Kazuya assez près de la plateforme pour y monter {} | Kazuya x{:.0} y{:.0} | lui x{:.0} y{:.0} | plateformes {} -> le combo normal (nair) à la place",
                    frame, me.grounded, kz.ferps_ok_now(), only.is_some(), plan_ok, me.pos_x, me.pos_y, o.pos_x, o.pos_y, pl.join(", "));
    }

    let room_ok = (me.pos_x - c.stage.edge_left).min(c.stage.edge_right - me.pos_x) > 8.0
        && (o.pos_x - c.stage.edge_left).min(c.stage.edge_right - o.pos_x) > 0.0;
    if let (true, true, Some((dt, pa, dash, ff))) = (wants_nair, room_ok && me.grounded, crate::brain::kz::demo_template_at(&kz.demos, Some(&demo_after(kz)), kz.opp_pct_eff)) {
        let lo = kz.demos.iter().map(|d| d.pct).fold(f32::MAX, f32::min) - 10.0;
        let hi = kz.demos.iter().map(|d| d.pct).fold(f32::MIN, f32::max) + 10.0;
        let pre_pct = o.percent - dmg;

        let graph_nair = pre_pct <= 80.0 && route_next(c, kz).map_or(false, |(nx, _)| nx == K::Nair);
        let sane = pa <= 30 && (pre_pct <= 20.0 || graph_nair);
        if !sane && only.is_none() {
            crate::log!("[kazuyabot] f{} EWGF > nair : ton geste PAS rejoué (nair {} f après le décollage, lui {:.0} % avant l'EWGF) : suite normale", frame, pa, pre_pct);
        }
        if pa <= 30 && (only.is_some() || (pre_pct >= lo && pre_pct <= hi && sane)) {
            let dir = { let dx = o.pos_x - me.pos_x; if dx.abs() < 2.0 { me.facing.signum() } else { dx.signum() } };

            let after_s = demo_after(kz);
            let arm_off = [8.0f32, 6.0, 10.0][arm_g.min(2)];

            let opp_n = kz.opp_name.clone();
            let lab0 = crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed);
            let off_of = |di: u8| crate::brain::kz::demo_dx_press_only(&kz.demos, &after_s, di)
                .or_else(|| if kz.arm_override.is_some() { None } else { kz.nair_arms.best_dist_di(&opp_n, o.percent, di).map(|g| [8.0f32, 6.0, 10.0][g]) })
                .or_else(|| crate::brain::kz::demo_dx_press(&kz.demos, &after_s))
                .map(|d| d.clamp(3.0, 16.0)).unwrap_or(arm_off);

            let cat = crate::brain::kz::nair_cat(&after_s);
            let lab = crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed);
            let mut picks = [0u8; 4];
            let mut air_offs = [0.0f32; 4];
            for k in 0..4usize {
                let base = off_of((k as u8 + 1).min(3));
                let start = crate::brain::kz::AIM_OFFS.iter().enumerate().min_by(|a, b| (a.1 - base).abs().partial_cmp(&(b.1 - base).abs()).unwrap()).map(|(i, _)| i as u8).unwrap_or(1);
                let p = kz.aim_pick(cat, k as u8 + 1, start, lab, frame / 7 + k as u64).unwrap_or(start);
                picks[k] = p;

                air_offs[k] = if kz.aim_pick(cat, k as u8 + 1, start, false, 0).is_some() || lab { crate::brain::kz::AIM_OFFS[p as usize] } else { base };
            }
            kz.aim_pending = Some((frame, cat, picks));

            if !lab || crate::input::LAB_MODE.load(std::sync::atomic::Ordering::Relaxed) == 4 { air_offs = [11.5; 4]; kz.aim_pending = None; }
            let ground_offs = air_offs.map(|x| x + 3.0);
            let takeoff = rem as i32 + dt;
            let j = (takeoff - 8 - lat as i32).max(busy_true as i32) as u32;
            let _ = dash;
            let tc = ((takeoff + pa as i32 + 7 - lat as i32).max(0) as usize).min(crate::brain::planner::HORIZON - 1);
            let ox_tc = crate::brain::planner::opp_path(&states[0], &wd).0[tc].0;
            let press_in = (takeoff + pa as i32 - 2 - lat as i32).max(j as i32 + 9) as u32;
            let contact = frame + press_in as u64 + data::get(K::Nair).startup as u64;

            if ad_out && press_in.saturating_sub(5) + data::get(K::Nair).startup > states[0].actionable_in + 1 {
                if kz.last_reason != Some("nair pas true contre son airdodge") {
                    kz.last_reason = Some("nair pas true contre son airdodge");
                    crate::log!("[kazuyabot] f{} EWGF > nair : il sort en airdodge {:.0} % du temps et le nair toucherait dans {} f pour {} f de hitstun : pas true, pas de nair",
                                frame, kz.opp_ad_escape * 100.0, press_in.saturating_sub(5) + data::get(K::Nair).startup, states[0].actionable_in);
                }
                return None;
            }
            let mut steps = Vec::new();
            if busy_true > 0 { steps.push(Step::Hold(busy_true, n())); }

            if j > busy_true { steps.push(Step::Chase(j - busy_true, n(), ground_offs, contact)); }
            steps.push(Step::Chase(plan::FULL_HOLD, BotInput { jump: true, ..n() }, ground_offs, contact));
            let air = press_in.saturating_sub(j + plan::FULL_HOLD);

            let dy_t = crate::brain::kz::demo_dy_press(&kz.demos, &after_s).unwrap_or(if cat == 2 { -1.0 } else { 2.5 }).clamp(-3.0, 5.0);

            let _ = dy_t;

            let ab = if air > 5 { 1u8 } else { 0u8 };
            kz.nair_ab_pending = Some((frame, ab));
            if ab == 1 {
                steps.push(Step::Chase(air - 5, n(), air_offs, contact));
                steps.push(Step::NairWhen(15, air_offs, contact, 3.0));
            } else {
                if air > 0 { steps.push(Step::Chase(air, n(), air_offs, contact)); }
                steps.push(Step::Hold(1, BotInput { attack: true, ..n() }));

                let ff = if ff >= 0 { (ff - kz.ff_adv).max(3) } else { ff };
                if ff > 1 { steps.push(Step::Hold(ff as u32 - 1, n())); }
                if ff >= 0 { steps.push(Step::Hold(3, BotInput::stick(0.0, -1.0))); }
            }

            steps.push(Step::Hold(2, n()));
            if let Some(pw) = kz.para_watch.as_mut() { pw.planned = true; }
            kz.commit = None;
            kz.cmd.cancel();
            crate::log!("[kazuyabot] f{} EWGF > nair : TON geste (démos{}) : suit SA DI (distance au nair : aucune {:.0}, in {:.0}, out {:.0}), sans DI il sera à {:+.0} au contact, saut au bouton {} (décollage {:+} f après sa sortie), nair {} f après, fastfall {} | lui {:.0} %",
                        frame, { let a = demo_after(kz); if a.is_empty() { String::new() } else { format!(" après {}", a) } },
                        air_offs[0], air_offs[1], air_offs[2], (ox_tc - me.pos_x) * dir, j, dt, press_in.saturating_sub(j), if ff >= 0 { format!("{} f après", ff) } else { "non".into() }, o.percent);

            let jump_idx = steps.iter().position(|s| matches!(s, Step::Chase(_, i, _, _) if i.jump)).unwrap_or(usize::MAX);
            kz.nair_sync = if jump_idx < steps.len() { Some((w.hit, w.hit + rel as u64, jump_idx, steps.len())) } else { None };
            *plan = Plan::seq(steps, dir, false).replan_on_hit();
            return phases::run_plan(plan, c.f);
        }
    }

    let plat_of = |s: &OppState| -> Option<(f32, f32)> { lands_on_plat(c, s, &wd) };
    let to_plat = only.is_none() && over_plat;
    if to_plat && spread < 0.6 { states = [state(di), state((di - 0.6).max(-1.0)), state((di + 0.6).min(1.0))]; }
    let hist = kz.combo_hist.clone();

    if to_plat && me.grounded && b.has_dj && kz.ferps_ok_now() && kz.last_hit_mv == Some(K::Ewgf)
        && o.percent + edge_kill_bonus(c) < 105.0 * c.body.weight / 100.0 - 8.0 {
        let target = plat_of(&states[0]).or_else(|| states.iter().find_map(|s| plat_of(s)))
            .or_else(|| wd.plats[..wd.n_plats.min(4)].iter().find(|&&(py, x0, x1)| py > 3.0 && o.pos_y + rise > py + 5.0 && o.pos_x >= x0 - 10.0 && o.pos_x <= x1 + 10.0)
                .map(|&(py, x0, x1)| (o.pos_x.clamp(x0, x1), py)));
        if let Some((lx, _)) = target {
            let side = (lx - me.pos_x).signum();
            let fwd = if side != 0.0 { side } else { me.facing };
            let early = ewgf_ferps_decision(c, kz).map_or(false, |d| d.0);
            if let Some((p, j)) = ferps_demo_plan_at(c, kz.last_hit_at, fwd, early) {
                kz.ferps_early = early;
                if let Some(pw) = kz.para_watch.as_mut() { pw.planned = true; }
                crate::log!("[kazuyabot] f{} Ferps tech (TA démo : RAR, double saut {} f après le décollage, nair) : l'EWGF l'envoie sur la plateforme", frame, j);
                kz.last_reason = Some("ferps tech");
                kz.ferps_run = Some((kz.last_hit_at, j)); kz.ferps_hold = 0;
                kz.ferps_land = Some(kz.last_hit_at);
                kz.ferps_try = Some((frame, if kz.di_seen == 3 && kz.di_strong { 4 } else { kz.di_seen.clamp(1, 3) }));
                *plan = p;
                return Some(phases::run_plan(plan, c.f).unwrap_or_default());
            }
        }
    }

    let mut pick: Option<(KCand, f32)> = None;
    let mut predicted: Option<KCand> = None;
    for (i, s0) in states.iter().enumerate() {

        let route = only.filter(|o| o.len() >= 2);
        let depth = if only.is_none() || route.is_some() { 2 } else { 1 };
        let Some(c0) = with_know(kz, only, |k| plan::best_root(&b, s0, &wd, k, depth, &hist, route.map(|o| &o[..1]))) else { continue };

        if c0.value <= 0.0 { continue; }
        if i == 0 && c0.value > 0.0 { predicted = Some(c0); }
        let vs: Vec<Option<f32>> = states.iter().map(|s| with_know(kz, only, |k| plan::verify_h(&b, s, &wd, k, &c0, &hist)).map(|x| x.value)).collect();

        if vs.iter().any(|v| v.is_none()) || vs[0].map_or(true, |v| v <= 0.0) { continue; }
        let worst = vs.iter().map(|v| v.unwrap_or(f32::MIN)).fold(f32::MAX, f32::min);
        let v = vs[0].unwrap_or(0.0) * 0.6 + worst * 0.4;
        if pick.as_ref().map_or(true, |(_, pv)| v > *pv) { pick = Some((c0, v)); }
    }

    if pick.is_none() && kz.dash_nair && kz.arm_override.is_none() && !kz.arm_lock {
        kz.dash_nair = false;
        kz.arm_lock = true;
        let r = para_followup_only(c, kz, plan, only);
        kz.arm_lock = false;
        return r;
    }

    let pick_kills = pick.as_ref().map_or(false, |(cd, _)| cd.kills);

    if kz.last_hit_mv == Some(K::Ewgf) && kz.ferps_why_at != kz.last_hit_at {
        let plan_ok = ferps_demo_plan(c, kz.last_hit_at, toward(c)).is_some();
        if !(to_plat && me.grounded && b.has_dj && kz.ferps_ok_now() && plan_ok && !pick_kills) {
            kz.ferps_why_at = kz.last_hit_at;
            crate::log!("[kazuyabot] f{} Ferps pas tentée : vers plateforme {} | au sol {} | double saut {} | permise (labo) {} | plateforme à portée {} | la suite tue {}",
                        frame, to_plat, me.grounded, b.has_dj, kz.ferps_ok_now(), plan_ok, pick_kills);
        }
    }
    if (pick.is_none() || !pick_kills) && to_plat && me.grounded && b.has_dj && kz.ferps_ok_now() {

        let target = plat_of(&states[0]).or_else(|| states.iter().find_map(|s| plat_of(s)))
            .or_else(|| wd.plats[..wd.n_plats.min(4)].iter().find(|&&(py, x0, x1)| py > 3.0 && o.pos_y + rise > py + 5.0 && o.pos_x >= x0 - 10.0 && o.pos_x <= x1 + 10.0)
                .map(|&(py, x0, x1)| (o.pos_x.clamp(x0, x1), py)));
        let coin = (frame.wrapping_mul(2654435761) >> 9) & 1 == 0;
        let follow_ok = predicted.is_some() && held;

        let _ = coin;
        if let Some((lx, py)) = target {
            let side = (lx - me.pos_x).signum();
            let best = [side, 0.0].into_iter()
                .filter_map(|dir| with_know(kz, None, |k| plan::ferps_landing(&b, dir, &wd, k, py)).map(|(land, ff, x, late)| (dir, land, ff, (x - lx).abs(), late)))
                .min_by(|a, b2| a.3.partial_cmp(&b2.3).unwrap_or(std::cmp::Ordering::Equal));

            let fwd = if side != 0.0 { side } else { me.facing };
            if kz.last_hit_mv == Some(K::Ewgf) {
                let early = ewgf_ferps_decision(c, kz).map_or(false, |d| d.0);
                if let Some((p, j)) = ferps_demo_plan_at(c, kz.last_hit_at, fwd, early) {
                    kz.ferps_early = early;
                    if let Some(pw) = kz.para_watch.as_mut() { pw.planned = true; }
                    crate::log!("[kazuyabot] f{} Ferps tech (TA démo : RAR, double saut {} f après le décollage, nair) : l'EWGF l'envoie sur la plateforme", frame, j);
                    kz.last_reason = Some("ferps tech");
                    kz.ferps_run = Some((kz.last_hit_at, j)); kz.ferps_hold = 0;
                    kz.ferps_land = Some(kz.last_hit_at);
                    kz.ferps_try = Some((frame, if kz.di_seen == 3 && kz.di_strong { 4 } else { kz.di_seen.clamp(1, 3) }));
                    *plan = p;
                    return Some(phases::run_plan(plan, c.f).unwrap_or_default());
                }
            }
            if let Some((dir, land, ff, _, late)) = best.filter(|_| pick.is_none()) {
                if let Some(pw) = kz.para_watch.as_mut() { pw.planned = true; }
                let why = if follow_ok { "l'EWGF l'envoie sur la plateforme, 50/50 : je monte au lieu de suivre sa DI" } else { "l'EWGF l'envoie sur la plateforme : je monte pour le tech chase" };
                return Some(ferps_move(c, kz, plan, dir, b.busy, land, ff, late, Some(why)));
            }
        }
    }

    if pick.is_none() && (held || only.is_some()) { pick = predicted.map(|c| (c, c.value)); }
    if let Some(pw) = kz.para_watch.as_mut() { pw.planned = true; }
    if pick.is_none() && predicted.is_some() {
        crate::log!("[kazuyabot] f{} paralysie de l'EWGF : sa DI n'est pas connue (stick au neutre), aucune suite ne passe contre toutes : choisie à sa libération, sur sa vraie trajectoire", frame);
    }
    let (cand, _) = pick?;

    if matches!(cand.mv, K::Usmash | K::Fsmash | K::Dsmash) {
        crate::log!("[kazuyabot] f{} paralysie de l'EWGF : {} prévu : décidé après sa sortie, sur sa vraie DI", frame, data::get(cand.mv).name);
        return None;
    }

    if kz.dash_nair && cand.mv == K::Nair && me.grounded && !b.dashing && !matches!(cand.ap, plan::Ap::DashFull(_) | plan::Ap::FullFF(_)) {
        let dx = o.pos_x - me.pos_x;
        let dir = if dx.abs() < 2.0 { me.facing.signum() } else { dx.signum() };
        let room = if dir > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
        if room >= 30.0 && dx.abs() >= 4.0 {
            if let Some(pw) = kz.para_watch.as_mut() { pw.planned = false; }
            if kz.last_reason != Some("paralysie de l'EWGF : dash vers lui avant le nair") {
                crate::log!("[kazuyabot] f{} paralysie de l'EWGF : nair prévu ({}) : dash vers lui d'abord (il est à {:+.0}), le saut se choisit depuis le dash", frame, cand.ap.name(), dx);
                kz.last_reason = Some("paralysie de l'EWGF : dash vers lui avant le nair");
            }
            *plan = Plan::Idle;
            kz.commit = None;

            kz.para_dash = Some(dir);
            return None;
        }
    }
    let why = format!("combo (paralysie de l'EWGF : suite bufferisée, {} f avant sa libération, DI prévue {:+.1} ; coup d'avant noté : {} ; réglage {})", rem, di,
                      kz.combo_hist.last().map_or("aucun", |k| data::get(*k).name), crate::brain::kz::NairArms::name(arm));
    Some(launch(c, kz, plan, &cand, &why, None))
}

pub fn landing_followup(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, only: Option<&[K]>) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    if me.grounded || me.in_hitstun() || !(o.in_hitstun() || o.frozen || stuck_down(o)) || o.in_hitlag { return None; }
    let last = *kz.combo_hist.last()?;
    if data::get(last).kind != data::Kind::Air { return None; }

    let ewgf_late = ewgf_too_early(c, kz) && only.map_or(true, |o| o.contains(&K::Ewgf));
    let w = c.world();
    let floor = w.floor_at(me.pos_x, me.pos_y)?;
    let fall = if me.speed_y < -0.3 { -me.speed_y } else { return None };
    let n = ((me.pos_y - floor).max(0.0) / fall).ceil() as u32;
    if n > 5 { return None; }
    let mut b = kbot(c, kz);
    b.grounded = true;
    b.y = floor;
    b.x = me.pos_x + me.speed_x * n as f32;
    b.vx = 0.0;
    b.vy = 0.0;
    b.busy = n + data::get(last).landing_lag.max(ks::LANDING_LAG);
    b.ctx = Some(ICtx::Stand);
    b.has_dj = true;

    b.buffer_ok = true;
    b.smash_ok = true;
    b.buffer_ok = true;
    b.dashing = false;
    b.jump_k = 0;
    b.air_k = 0;
    b.crouch_frames = 0;
    let os = combo_state(c, kz);
    let hist = kz.combo_hist.clone();
    let best = with_know(kz, only, |k| plan::best_from(&b, &os, &w, k, 2, &hist))?;
    if best.value <= 0.0 || best.ap != Ap::Wait || data::get(best.mv).kind == data::Kind::Air { return None; }
    if ewgf_late && best.mv == K::Ewgf { return None; }
    let why = format!("suite au sol préparée avant l'atterrissage ({} f de chute + landing lag){}", n, di_note(c, kz));
    Some(launch(c, kz, plan, &best, &why, None))
}

pub fn flight_prior(mv: K) -> (f32, f32) {

    let _ = mv;
    (1.0, 1.0)
}

pub fn learn_flight(c: &Ctx, kz: &mut KzBrain) {
    let o = &c.now.opponent;
    let frame = c.now.frame_count;

    let cur = kz.combo_hist.last().copied();
    let (sx, sy) = cur.map_or((1.0, 1.0), |m| kz.flight_by.iter().find(|r| r.0 == m).map_or(flight_prior(m), |r| (r.1, r.2)));
    kz.flight_sx = sx;
    kz.flight_sy = sy;
    if !cfg!(test) { crate::brain::planner::set_flight_fix(sx, sy); }
    if let Some((at, x0, y0, px, py)) = kz.flight_watch {
        if frame >= at {
            kz.flight_watch = None;
            let mv = kz.flight_mv.take();
            if let (Some(mv), true) = (mv, o.in_hitstun() && !o.grounded && !o.in_hitlag) {
                let (pdx, pdy) = (px - x0, py - y0);
                let (rdx, rdy) = (o.pos_x - x0, o.pos_y - y0);
                let i = match kz.flight_by.iter().position(|r| r.0 == mv) { Some(i) => i, None => { let (px0, py0) = flight_prior(mv); kz.flight_by.push((mv, px0, py0, 0)); kz.flight_by.len() - 1 } };
                let mut changed = false;

                if pdx.abs() > 4.0 && rdx * pdx > 0.0 {
                    let r = (rdx / pdx).clamp(0.6, 1.6);
                    kz.flight_by[i].1 = (kz.flight_by[i].1 * (1.0 + 0.15 * (r - 1.0))).clamp(0.75, 1.35);
                    changed = true;
                }
                if pdy > 4.0 && rdy > 0.0 {
                    let r = (rdy / pdy).clamp(0.6, 1.6);
                    kz.flight_by[i].2 = (kz.flight_by[i].2 * (1.0 + 0.15 * (r - 1.0))).clamp(0.75, 1.5);
                    changed = true;
                }
                if changed {
                    kz.flight_by[i].3 += 1;
                    kz.flight_n += 1;
                    if kz.flight_n <= 5 || kz.flight_n % 25 == 0 {
                        crate::log!("[kazuyabot] f{} vol de l'adversaire après {} : prévu {:+.1} / {:+.1}, réel {:+.1} / {:+.1} en 8 f -> correction x{:.2} / montée x{:.2} ({} mesures)",
                                    frame, data::get(mv).name, pdx, pdy, rdx, rdy, kz.flight_by[i].1, kz.flight_by[i].2, kz.flight_by[i].3);
                    }
                }
            }
        }
    }
    if kz.flight_watch.is_none() && cur.is_some() && o.in_hitstun() && !o.grounded && !o.in_hitlag && !o.frozen && kz.paralysis_elapsed(frame).is_none() {
        let os = combo_state(c, kz);
        let (path, land) = crate::brain::planner::opp_path(&os, &c.world());
        const K8: usize = 8;
        if land.map_or(true, |l| l as usize > K8) {
            let p = path[K8 - 1];
            kz.flight_watch = Some((frame + K8 as u64, o.pos_x, o.pos_y, p.0, p.1));
            kz.flight_mv = cur;
        }
    }
}

pub fn dash_option_select(c: &Ctx, kz: &KzBrain) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    if kz.paralysis_elapsed(c.now.frame_count).is_none() || !me.grounded || busy(me) > 0 || me.in_hitstun() { return None; }

    if let Some(dir) = kz.para_dash { return Some(BotInput::stick(dir, 0.0)); }
    let dx = o.pos_x - me.pos_x;
    let dir = dx.signum();

    if dx.abs() < 6.0 || o.stick_x * dir < 0.5 { return None; }
    let room = if dir > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
    if room < 30.0 { return None; }
    Some(BotInput::stick(dir, 0.0))
}

pub fn lab_continue(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    if me.in_hitstun() { return None; }
    let frame = c.now.frame_count;

    if kz.para_watch.map_or(false, |w| !w.planned && w.release.is_none()) && kz.paralysis_elapsed(frame).is_some() {
        return para_followup(c, kz, plan);
    }
    if !(o.in_hitstun() || o.frozen || combo_down(c, kz)) || o.in_hitlag { return None; }

    if kz.combo_hist.last() == Some(&K::CrouchJab) {
        let os = combo_state(c, kz);
        if let Some(i) = cjab_loop(c, kz, plan, &os) { return Some(i); }
    }
    if let Some(i) = route_followup(c, kz, plan) { return Some(i); }
    if let Some(i) = landing_followup(c, kz, plan, None) { return Some(i); }
    let os = combo_state(c, kz);
    let best = search(c, kz, &os, 3).filter(|b| b.value > 0.0);

    if !o.frozen && best.is_none() {
        if let Some(i) = footstool(c, kz, plan, false) { return Some(i); }
    }
    let best = best?;
    let why = format!("banc : suite du combo{}{}", if best.kills { " (KILL)" } else { "" }, di_note(c, kz));
    Some(launch(c, kz, plan, &best, &why, None))
}

pub fn lab_start(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, mv: K) -> Option<BotInput> {
    try_now(c, kz, plan, &[mv], 40, 40, "banc : départ du combo")
}

pub fn lab_followup(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, next: K, after: Option<K>) -> Option<BotInput> {
    let o = &c.now.opponent;
    if next == K::Ewgf && ewgf_too_early(c, kz) { return None; }
    if !(o.in_hitstun() || o.frozen || stuck_down(o)) || o.in_hitlag || c.now.me.in_hitstun() { return None; }
    let os = combo_state(c, kz);
    let b = kbot(c, kz);
    let w = c.world();
    let hist = kz.combo_hist.clone();
    let only: Vec<K> = match after { Some(a) if a != next => vec![next, a], _ => vec![next] };
    let depth = if after.is_some() { 2 } else { 1 };
    let root = [next];
    let best = with_know(kz, Some(&only[..]), |k| plan::best_root(&b, &os, &w, k, depth, &hist, Some(&root[..])))?;
    if best.value <= 0.0 { return None; }
    let why = format!("banc : suite {}{}", data::get(next).name, di_note(c, kz));
    Some(launch(c, kz, plan, &best, &why, None))
}

pub fn footstool_value(c: &Ctx) -> f32 {
    let o = &c.now.opponent;
    let mut v = 10.0;
    if o.percent >= 90.0 { v += 10.0; }
    if !c.body.can_tech_footstool { v += 15.0; }
    v
}

pub fn footstool(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, force: bool) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    if o.grounded || o.in_hitlag || !(o.in_hitstun() || force) || me.in_hitstun() || kz.foot_watch.is_some() { return None; }

    if c.now.frame_count < kz.no_foot_until { return None; }

    if !force && c.now.frame_count % 3 != 0 { return None; }
    let b = kbot(c, kz);
    if b.busy > 2 && b.grounded { return None; }
    let os = combo_state(c, kz);
    let w = c.world();
    let dy = kz.foot.dy();
    let fp = with_know(kz, None, |k| plan::footstool_search(&b, &os, &w, k, dy))?;
    let (ap, dir, t) = (fp.ap, fp.dir, fp.t);
    let steps = plan::footstool_steps(&fp, &b);
    let frame = c.now.frame_count;
    let lat = kz.lat_extra() as u64;
    kz.foot_watch = Some(crate::brain::kz::FootWatch { at: frame + t as u64 + lat, gap: None, seen: false });
    kz.commit = None;
    crate::log!("[kazuyabot] f{} footstool : {} vers {}{}, saut sur sa tête dans {} f (lui {:.0} %, hauteur visée {:+.1}){}", frame, ap.name(),
                if dir > 0.0 { "la droite" } else if dir < 0.0 { "la gauche" } else { "nulle part" }, fp.dj_at.map_or(String::new(), |j| format!(", double saut à {} f", j)),
                t, o.percent, dy, if force { " [banc]" } else { "" });
    *plan = Plan::absolute(steps, true);
    phases::run_plan(plan, c.f)
}

fn foot_chase(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let falling = [*FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR, *FIGHTER_STATUS_KIND_TREAD_FALL].contains(&o.status);

    if falling && !o.grounded && !me.grounded && busy(me) == 0 {
        if let Some(i) = try_now(c, kz, plan, &[K::Nair], 20, 8, "footstool > nair (fastfall) sur sa chute") { return Some(i); }
        return None;
    }
    if !falling || o.grounded || !me.grounded || busy(me) > 0 { return None; }
    let os = opp_now(c, kz);
    let (path, land) = crate::brain::planner::opp_path(&os, &c.world());
    let k = land.unwrap_or(20).clamp(1, (crate::brain::planner::HORIZON - 1) as u32);
    let (fx, _) = path[(k - 1) as usize];
    let side = if me.pos_x >= fx { 1.0 } else { -1.0 };
    let target = (fx + side * 9.0).clamp(c.stage.edge_left + 8.0, c.stage.edge_right - 8.0);
    if (target - me.pos_x).abs() > 4.0 { return Some(move_to(c, kz, plan, target, "footstool : je l'attends à l'atterrissage (tech chase)")); }
    Some(n())
}

fn di_note(c: &Ctx, kz: &KzBrain) -> String {
    let o = &c.now.opponent;
    let Some(last) = kz.combo_hist.last() else { return String::new() };
    let m = data::get(*last);
    let hit = if o.grounded { m.hit_g } else { m.hit_a };
    let base = hit.angle.rem_euclid(360.0);
    if base > 360.0 - 1.0 || (base - 361.0).abs() < 0.5 || o.speed_x.abs() + o.speed_y.abs() < 0.3 { return String::new(); }
    let side = if o.pos_x >= c.now.me.pos_x { 1.0 } else { -1.0 };
    let actual = (o.speed_y).atan2(o.speed_x * side).to_degrees().rem_euclid(360.0);
    let mut d = actual - base;
    if d > 180.0 { d -= 360.0; }
    if d < -180.0 { d += 360.0; }
    if d.abs() < 3.0 { " (DI : aucune)".to_string() } else { format!(" (DI lue : {:+.0}°)", d) }
}

fn combo_state(c: &Ctx, kz: &KzBrain) -> OppState {
    let o = &c.now.opponent;
    let mut os = opp_now(c, kz);

    if kz.combo_hist.last() == Some(&K::Nair) {
        let proven = kz.combo_demos.iter().any(|d| (1..d.moves.len()).any(|j| d.moves[j - 1].0 == "nair" && d.moves[j].3 && (d.moves[j].4 - o.percent).abs() <= 10.0));
        if proven { os.actionable_in += 8; }
    }

    if !o.grounded && o.in_hitstun() && !o.is_tumbling() && kz.landing_keeps() { os.lands_untechable = true; }
    if !o.grounded && o.in_hitstun() {
        let elapsed = c.now.frame_count.saturating_sub(kz.hs_start) as u32;
        let speed = (o.speed_x * o.speed_x + o.speed_y * o.speed_y).sqrt();
        if o.is_tumbling() && speed < 2.5 {
            let cancel = crate::brain::physics::HITSTUN_CANCEL_AIRDODGE.saturating_sub(elapsed).max(1);
            os.actionable_in = os.actionable_in.min(cancel);
        }
    }
    os
}

const TETHER_KINDS: [i32; 11] = [0x55, 0x56, 0x2D, 0x36, 0x96, 0x9C, 0x1A9, 0xC4, 0x165, 0x166, 0x1AA];

#[derive(Clone, Copy)]
struct TetherGrab { start: f32, end: f32, reach: f32 }
fn tether_grab(c: &Ctx) -> Option<TetherGrab> {
    let o = &c.now.opponent;
    let k = [*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN].iter().position(|s| *s == o.status)?;
    let (w, reach): ([(f32, f32); 3], f32) = match c.mu.name.as_str() {
        "Luigi" => ([(14.0, 21.0), (16.0, 23.0), (17.0, 24.0)], 36.0),
        "Samus" | "Dark Samus" => ([(15.0, 23.0), (17.0, 25.0), (18.0, 26.0)], 42.0),
        "Zero Suit Samus" => ([(15.0, 26.0), (17.0, 27.0), (18.0, 27.0)], 42.0),
        "Young Link" | "Toon Link" => ([(12.0, 19.0), (14.0, 21.0), (15.0, 22.0)], 36.0),
        "Lucas" => ([(12.0, 18.0), (14.0, 20.0), (15.0, 21.0)], 36.0),
        _ => return None,
    };
    Some(TetherGrab { start: w[k].0, end: w[k].1, reach })
}

fn tether_defense(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let g = tether_grab(c)?;
    let frame = c.now.frame_count;

    if frame < kz.tether_dodge_at + 5 && matches!(plan, Plan::Running { .. }) {
        if let Some(i) = phases::run_plan(plan, c.f) { return Some(i); }
    }
    if !me.grounded || me.in_hitstun() || me.is_held() || busy(me) > 0 || me.at_ledge { return None; }
    let mf = o.motion_frame;
    if mf > g.end || (o.pos_y - me.pos_y).abs() > 20.0 { return None; }

    let front = o.facing * (me.pos_x - o.pos_x) > 0.0;
    if o.status != *FIGHTER_STATUS_KIND_CATCH_TURN && !front { return None; }
    let d = c.now.distance_x();
    if d > g.reach + 20.0 { return None; }
    let lat = kz.latency() as f32;

    let frac = ((d - 9.0) / (g.reach - 9.0)).clamp(0.0, 1.0);
    let arrive = g.start + (g.end - g.start) * frac - mf;
    let end = g.end - mf;

    let lat = lat + 1.0;
    if d <= g.reach + 2.0 && (arrive <= lat + 9.0 || end <= lat + 15.0) {
        kz.cmd.cancel();
        kz.cd_watch = None;
        kz.motion_lock = 0;
        kz.tether_dodge_at = frame;
        crate::log!("[kazuyabot] f{} grab à grappin (frame {:.0} de sa prise {:.0}-{:.0}, distance {:.0}) : esquive sur place, le grappin arrive dans {:.0} f",
                    frame, mf, g.start, g.end, d, arrive.max(0.0));
        return Some(react(c, kz, plan, "esquive sur place : son grab à grappin",
                          vec![Step::Hold(1, BotInput { shield: true, ..n() }), Step::Hold(3, BotInput { shield: true, stick_y: -127, ..n() })]));
    }

    if kz.last_reason != Some("grab à grappin : on reste hors de portée") {
        crate::log!("[kazuyabot] f{} grab à grappin (frame {:.0} de sa prise {:.0}-{:.0}, distance {:.0}) : j'attends (esquive dans {:.0} f si besoin)",
                    frame, mf, g.start, g.end, d, (arrive - lat - 9.0).min(end - lat - 15.0).max(0.0));
        kz.last_reason = Some("grab à grappin : on reste hors de portée");
    }
    kz.cmd.cancel();
    kz.cd_watch = None;
    kz.motion_lock = 0;
    kz.commit = None;
    *plan = Plan::Idle;
    Some(n())
}

fn hold_gain(kz: &KzBrain) -> f32 {
    kz.sits.gain_now("à sa portée : je tiens ma place").map_or(0.0, |(g, n)| { let n = n.min(12) as f32; g.max(0.0) * n / (n + 4.0) })
}

fn his_zone(c: &Ctx, kz: &KzBrain) -> Option<f32> {
    let (p, o) = (&c.now.me, &c.now.opponent);

    if o.in_hitstun() || o.frozen || o.is_held() || o.is_lying() || o.at_ledge || o.lag_left > 24 { return None; }
    if (o.pos_y - p.pos_y).abs() > 32.0 || c.stage.offstage(o.pos_x, o.pos_y) { return None; }
    let his = kz.opp_reach.max(c.mu.threat_range).clamp(14.0, 24.0);
    let closing = (-o.speed_x * toward(c)).max(0.0) * 8.0;

    Some(his + closing.min(16.0))
}

pub(crate) fn online(kz: &KzBrain) -> bool { kz.lat.measured() && kz.lat_extra() >= 2 }

pub(crate) const NET_RULES: bool = false;
pub(crate) fn net_rules(kz: &KzBrain) -> bool { NET_RULES && online(kz) }

fn in_his_zone(c: &Ctx, kz: &KzBrain, step: f32) -> bool { his_zone(c, kz).map_or(false, |z| c.now.distance_x() - step < z) }

fn in_his_dash_zone(c: &Ctx, kz: &KzBrain) -> bool {
    if his_zone(c, kz).is_none() { return false; }
    let o = &c.now.opponent;
    let wide = kz.opp_reach.max(c.mu.threat_range).clamp(14.0, 40.0);
    let closing = (-o.speed_x * toward(c)).max(0.0) * 8.0;
    c.now.distance_x() - 16.0 < wide + closing.min(16.0) + kz.lat_extra().saturating_sub(1) as f32 * 2.0
}

pub(crate) fn terry_ready_close(c: &Ctx, kz: &KzBrain, in_frames: u32) -> bool {
    if !c.mu.name.to_lowercase().contains("terry") || kz.in_bench || c.stance.opp_invincible { return false; }
    let (me, o) = (&c.now.me, &c.now.opponent);
    if o.in_hitstun() || o.frozen || o.is_held() || o.is_lying() || o.at_ledge || o.in_shield || !o.grounded { return false; }
    if [*FIGHTER_STATUS_KIND_JUMP_SQUAT, *FIGHTER_STATUS_KIND_GUARD_DAMAGE, *FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD,
        *FIGHTER_STATUS_KIND_GUARD_OFF].contains(&o.status) { return false; }
    if o.lag_left > in_frames || (o.pos_y - me.pos_y).abs() > 8.0 || c.stage.offstage(o.pos_x, o.pos_y) { return false; }

    if attacking(o.status) || special_live(c) || special_startup(c, kz).is_some() || power_dunk(c).is_some() { return false; }
    let closing = -o.speed_x * toward(c);
    if closing < -0.5 { return false; }

    let ahead = in_frames as f32 + kz.lat_extra() as f32 * if in_frames == 0 { 0.6 } else { 1.0 };
    c.now.distance_x() - closing.max(0.0) * ahead < 17.0 + kz.lat_extra() as f32 * 0.5
}

fn close_guard(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let me = &c.now.me;
    let frame = c.now.frame_count;
    if !me.grounded || me.in_hitstun() || me.at_ledge || busy(me) > 0 || me.in_shield || c.stance.low_shield || me.shield_hp < 25.0 { return None; }
    if frame < kz.close_guard_off || kz.ctx == Some(ICtx::Step) || c.parried { return None; }
    if kz.commit.is_some() || matches!(plan, Plan::Running { is_combo: true, .. }) { return None; }
    if !terry_ready_close(c, kz, 0) { return None; }
    if kz.last_reason != Some("collé à lui, il est libre : bouclier d'avance") {
        kz.last_reason = Some("collé à lui, il est libre : bouclier d'avance");
        if frame >= kz.close_guard_log + 60 || frame < kz.close_guard_log {
            kz.close_guard_log = frame;
            crate::log!("[kazuyabot] f{} collé à lui ({:.0}), il est libre : bouclier d'avance (son jab sort en 3 frames : aucun coup ne passe avant), puis parry / esquive / grab selon ce qu'il fait",
                        frame, c.now.distance_x());
        }
        kz.sits.note("collé à lui, il est libre : bouclier d'avance");
    }

    if let Some(i) = net_contact(c, kz, plan) { return Some(i); }
    *plan = Plan::Idle; kz.cmd.cancel();
    Some(BotInput { shield: true, ..n() })
}

fn guard_out_of_lag(c: &Ctx, kz: &mut KzBrain) -> Option<BotInput> {
    let me = &c.now.me;
    let frame = c.now.frame_count;
    if !me.grounded || me.in_hitstun() || me.is_held() || c.stance.low_shield || me.shield_hp < 25.0 || frame < kz.close_guard_off || c.parried { return None; }
    if [*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN, *FIGHTER_STATUS_KIND_CATCH_PULL,
        *FIGHTER_STATUS_KIND_CATCH_WAIT, *FIGHTER_STATUS_KIND_CATCH_ATTACK, *FIGHTER_STATUS_KIND_THROW, *FIGHTER_STATUS_KIND_JUMP_SQUAT].contains(&me.status) { return None; }
    let b = busy_kz(c, kz);
    if b == 0 || b > kz.lat_extra() + 3 || !terry_ready_close(c, kz, b) { return None; }
    if kz.last_reason != Some("fin de lag à côté de lui : bouclier préparé") {
        kz.last_reason = Some("fin de lag à côté de lui : bouclier préparé");
        if frame >= kz.close_guard_log + 60 || frame < kz.close_guard_log {
            kz.close_guard_log = frame;
            crate::log!("[kazuyabot] f{} fin de lag dans {} f à côté de lui ({:.0}), il sera libre avant moi : bouclier préparé (il sort à ma première frame libre)", frame, b, c.now.distance_x());
        }
    }
    Some(BotInput { shield: true, ..n() })
}

fn shield_keep(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    let guarding = me.in_shield && me.grounded && !me.shield_stun && !me.in_hitstun();
    if !guarding || c.parried || c.stance.low_shield || kz.in_bench { kz.keep_since = 0; kz.keep_wait = 0; return None; }
    let d = c.now.distance_x();

    let closing = (-o.speed_x * toward(c)).max(0.0) * 8.0;

    let on = net_rules(kz);

    let lxf = kz.lat_extra() as f32;

    if on { if let Some(i) = net_contact(c, kz, plan) { return Some(i); } }

    let lands_first = !o.grounded && opp_land_in(c).map_or(false, |t| t < o.lag_left);
    let ending = o.lag_left > 8 && !lands_first && crate::brain::movedb::lookup(c.opp_moves, o.motion).map_or(false, |m| o.motion_frame > m.last as f32 + 1.0);

    let _ = ending;
    let lag_ok = o.lag_left <= 17 + kz.lat_extra() || lands_first;

    let keep_reach = (c.mu.threat_range + 3.0).clamp(17.0, 26.0);
    let can_hit = !o.in_hitstun() && !o.frozen && !o.is_lying() && !o.is_held() && !o.at_ledge && lag_ok
        && d - closing.min(16.0) < keep_reach && (o.pos_y - me.pos_y).abs() < 22.0 && !c.stage.offstage(o.pos_x, o.pos_y);
    if !can_hit { kz.keep_since = 0; kz.keep_wait = 0; return None; }
    if kz.keep_since == 0 { kz.keep_since = frame; kz.keep_wait = 0; }
    let held = frame.saturating_sub(kz.keep_since);
    if let Some(i) = dodge_grab(c) {
        crate::log!("[kazuyabot] f{} bouclier gardé : il grab : esquive sur place à la réaction", frame);
        kz.keep_since = 0;
        return Some(i);
    }
    let waits = o.grounded && (o.in_shield || (!attacking(o.status) && o.speed_x.abs() < 0.3 && o.lag_left == 0));
    kz.keep_wait = if waits { kz.keep_wait + 1 } else { 0 };
    if kz.keep_wait >= 8 && d < 14.0 {

        if let Some(i) = try_now(c, kz, plan, &[K::Grab], 12, 2 + kz.lat_extra().min(4), "bouclier gardé : il attend devant moi : grab hors bouclier") { kz.keep_since = 0; return Some(i); }
    }

    let _ = lxf;
    if kz.keep_wait >= 12 && d >= 14.0 { kz.keep_since = 0; kz.keep_wait = 0; kz.close_guard_off = frame + 45; return None; }
    if held > 45 || me.shield_hp < 22.0 {
        kz.keep_since = 0;
        kz.close_guard_off = frame + 60;
        let back = -toward(c);
        let room = if back > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
        if room > 30.0 {
            crate::log!("[kazuyabot] f{} bouclier gardé {} frames sans qu'il agisse : sortie par un roll arrière (pas de bouclier lâché devant lui)", frame, held);
            kz.sits.note("bouclier gardé > roll arrière");
            return Some(BotInput { shield: true, stick_x: (127.0 * back) as i8, ..n() });
        }
        return None;
    }
    if kz.last_reason != Some("bouclier gardé (il est libre à portée)") {
        kz.last_reason = Some("bouclier gardé (il est libre à portée)");
        crate::log!("[kazuyabot] f{} bouclier gardé : il est libre à {:.0} (le lâcher = 11 frames à découvert) : son coup -> parry, son grab -> esquive", frame, d);
        kz.sits.note("bouclier gardé devant lui");
    }
    *plan = Plan::Idle; kz.commit = None; kz.cmd.cancel();
    Some(BotInput { shield: true, ..n() })
}

fn net_lands_swinging(kz: &KzBrain) -> bool { kz.opp_land_aerial < 0.0 || kz.opp_land_aerial >= 0.35 }

fn net_p_grab(kz: &KzBrain) -> f32 { (kz.net_g + 0.8) / (kz.net_g + kz.net_h + 2.0) }

fn net_roll(frame: u64, salt: u64) -> f32 { (((frame.wrapping_mul(2654435761) ^ salt.wrapping_mul(40503)) >> 5) % 10000) as f32 / 10000.0 }

fn net_evidence(c: &Ctx, kz: &mut KzBrain) {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    let grabbing = [*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN].contains(&o.status);

    let caught = [*FIGHTER_STATUS_KIND_CAPTURE_PULLED, *FIGHTER_STATUS_KIND_CAPTURE_WAIT, *FIGHTER_STATUS_KIND_CAPTURE_DAMAGE].contains(&me.status);
    let (held, stun, hit) = (caught, me.shield_stun, me.in_hitstun() && !me.is_held());
    let (ph, ps, pt, pg) = kz.net_prev;
    kz.net_prev = (held, stun, hit, grabbing);
    if !online(kz) || kz.in_bench { return; }
    let near = c.now.distance_x() < 24.0 && (o.pos_y - me.pos_y).abs() < 12.0;
    let after_grab = kz.net_grab_at != 0 && frame <= kz.net_grab_at + 120;
    let ev: Option<(bool, &str)> =
        if held && !ph { Some((true, "il m'attrape")) }
        else if grabbing && !pg && near && !held && kz.net_dodge_at != 0 && frame <= kz.net_dodge_at + 30 { Some((true, "son grab part pendant mon esquive")) }
        else if stun && !ps && near && o.grounded && !after_grab { Some((false, "son coup tombe sur mon bouclier")) }
        else if hit && !pt && near && o.grounded && !after_grab { Some((false, "son coup me touche de près")) }
        else { None };
    let Some((grab, what)) = ev else { return };
    kz.net_g *= 0.85; kz.net_h *= 0.85;
    if grab { kz.net_g += 1.0; kz.net_grab_at = frame; } else { kz.net_h += 1.0; }
    crate::log!("[kazuyabot] f{} en ligne, au contact : {} | compte (avec oubli) : grabs {:.1}, coups {:.1} -> part de ses grabs {:.0} %", frame, what, kz.net_g, kz.net_h, net_p_grab(kz) * 100.0);
}

fn net_contact(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    let lat = kz.latency();
    if !net_rules(kz) || !(3..=7).contains(&lat) || kz.in_bench { return None; }
    if !me.grounded || me.in_hitstun() || me.shield_stun || me.is_held() || busy(me) > 0 || c.parried { return None; }
    if !o.grounded || o.in_hitstun() || o.frozen || o.is_held() || o.is_lying() || o.at_ledge || c.stage.offstage(o.pos_x, o.pos_y) { return None; }
    let moving_in = [*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_TURN_DASH, *FIGHTER_STATUS_KIND_TURN_RUN,
                     *FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN, *FIGHTER_STATUS_KIND_JUMP_SQUAT].contains(&o.status);
    if moving_in || attacking(o.status) || special_live(c) || special_startup(c, kz).is_some() || power_dunk(c).is_some() { return None; }
    if o.lag_left > lat { return None; }
    let closing = (-o.speed_x * toward(c)).max(0.0);
    if c.now.distance_x() - closing * lat as f32 >= 17.0 || (o.pos_y - me.pos_y).abs() >= 8.0 { return None; }
    const WHY: &str = "en ligne : il est au contact : esquive calée sur son grab";
    let anchor = o.lag_left > 0;
    if kz.net_choice.map_or(true, |(_, at)| frame > at + 50 || frame < at) {
        let p = net_p_grab(kz);
        let seen = kz.net_g + kz.net_h;
        let pd = if kz.sits.bad_now(WHY) { 0.0 } else if anchor { if seen < 0.5 { 1.0 } else { (p + 0.25).clamp(0.2, 0.95) } } else { p };
        let dodge = net_roll(frame, (kz.net_g * 16.0) as u64 + 7) < pd;
        kz.net_choice = Some((dodge, frame));
        crate::log!("[kazuyabot] f{} en ligne : il arrive au contact ({}) : {} | ses grabs {:.1}, ses coups {:.1} : esquive {:.0} % du temps", frame,
                    if anchor { "il lui reste du lag" } else { "il est libre" }, if dodge { "esquive calée sur son grab" } else { "bouclier" }, kz.net_g, kz.net_h, pd * 100.0);
    }
    let (dodge, _) = kz.net_choice?;
    if !dodge || (anchor && o.lag_left + 3 > lat) { return None; }
    kz.net_dodge_at = frame; kz.keep_since = 0; kz.keep_wait = 0;
    kz.net_choice = Some((false, frame));
    Some(react(c, kz, plan, WHY, vec![Step::Hold(2, BotInput { shield: true, stick_y: -127, ..n() }), Step::Hold(1, n())]))
}

pub(crate) fn hs_plan(c: &Ctx, kz: &KzBrain) -> f32 {
    let o = &c.now.opponent;

    if kz.lat_extra() == 0 { return o.hitstun_left; }
    opp_now(c, kz).actionable_in as f32
}

fn dash_ewgf_reach(kz: &KzBrain) -> f32 { 3.5 + data::get(K::Ewgf).reach.x1 + kz.opp_size.0 / 2.0 - 1.0 + 7.0 }

pub(crate) fn net_band(kz: &KzBrain) -> (f32, f32) {
    let lo = 17.0 + kz.lat_extra() as f32 * 0.5 + 1.5;
    (lo, (dash_ewgf_reach(kz) - 2.0).max(lo + 1.5))
}

fn net_initiative(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, rng: &mut Rng) -> bool {
    let d = c.now.distance_x();
    let soon = op.init_soon(d, 20.0);
    let gain = kz.sits.gain_now("EWGF en dash depuis debout").filter(|g| g.1 >= 3).map(|g| g.0);
    let p = (0.9 - 2.0 * soon).clamp(0.15, 0.8) * match gain { Some(g) if g < -5.0 => 0.5, Some(g) if g > 5.0 => 1.25, _ => 1.0 };
    let go = rng.chance(p.clamp(0.1, 0.9));
    static SAID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let (frame, l) = (c.now.frame_count, SAID.load(std::sync::atomic::Ordering::Relaxed));
    if frame >= l + 240 || frame < l {
        SAID.store(frame, std::sync::atomic::Ordering::Relaxed);
        crate::log!("[kazuyabot] f{} en ligne : initiative : à {:.0} il lance quelque chose {:.0} % du temps en 20 f{} : je prends l'initiative {:.0} % des occasions (cette fois : {})", frame, d, soon * 100.0,
                    gain.map_or(String::new(), |g| format!(", mes engagements ici ont rapporté {:+.0} en moyenne", g)), p.clamp(0.1, 0.9) * 100.0, if go { "oui" } else { "non, je le laisse venir" });
    }
    go
}

fn net_walk(c: &Ctx, kz: &mut KzBrain, target_x: f32, why: &str) -> Option<BotInput> {
    if !net_rules(kz) || kz.in_bench { return None; }
    let (p, o) = (&c.now.me, &c.now.opponent);
    if !p.grounded || busy(p) > 0 || p.in_shield || kz.ctx == Some(ICtx::Step) || is_running(p) || p.at_ledge { return None; }
    if why.starts_with("défense") || o.in_hitstun() || o.is_held() || o.is_lying() || o.at_ledge || c.stage.offstage(o.pos_x, o.pos_y) { return None; }

    let dropping = !o.grounded && c.now.distance_x() < 45.0 && o.pos_y - p.pos_y < 70.0;
    if !(in_his_zone(c, kz, 0.0) || in_his_dash_zone(c, kz) || dropping) { return None; }
    let fwd = toward(c);
    let dx = target_x - p.pos_x;
    let d = c.now.distance_x();
    let closing = -o.speed_x * fwd;
    let room_back = if fwd > 0.0 { p.pos_x - c.stage.edge_left } else { c.stage.edge_right - p.pos_x };

    let (lo, _) = net_band(kz);
    let floor_d = lo + closing.max(0.0) * kz.latency() as f32;
    let frame = c.now.frame_count;
    let wob = (net_roll(frame / 31, 3) - 0.5) * 3.0;
    let need = dx * fwd + wob;
    let step = if need > 1.5 && d > floor_d + 0.5 && closing < 0.5 && o.grounded { fwd }
               else if need < -2.5 && closing < 0.5 && room_back > 14.0 { -fwd } else { 0.0 };
    if frame >= kz.net_said + 300 || frame < kz.net_said {
        kz.net_said = frame;
        crate::log!("[kazuyabot] f{} en ligne : dans le rayon de ses coups ({:.0}) : je reste libre ({}) : ni crouch dash ni dash, le bouclier et l'esquive sortent tout de suite", frame, d,
                    if step == 0.0 { "debout sur place" } else if step == fwd { "j'avance en marchant" } else { "je recule en marchant" });
    }
    kz.sits.note("en ligne : je reste libre");

    Some(if step != 0.0 { st(step * 0.7, 0.0) } else { n() })
}

fn net_tilt(c: &Ctx, kz: &mut KzBrain, mut i: BotInput) -> BotInput {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if !kz.tilt_off && kz.tilt_at != 0 && frame <= kz.tilt_at + kz.latency() as u64 + 6 && me.status == *FIGHTER_STATUS_KIND_JUMP_SQUAT {
        kz.tilt_off = true;
        crate::log!("[kazuyabot] f{} bouclier incliné vers le haut : un saut est sorti juste après : inclinaison COUPÉE pour ce lancement", frame);
    }
    if kz.tilt_off || !net_rules(kz) || kz.in_bench || !i.shield || !me.in_shield || !me.grounded { return i; }
    if i.stick_x != 0 || i.stick_y != 0 || i.attack || i.grab || i.special || i.jump { return i; }
    let above = o.pos_y - me.pos_y;
    let from_above = !o.grounded && above > 8.0 && attacking(o.status) && o.lag_left > 0 && c.now.distance_x() < 30.0 && !o.in_hitstun();
    let dunk = power_dunk(c).is_some() && c.now.distance_x() < 35.0;
    if !from_above && !dunk { return i; }
    if frame > kz.tilt_at + 120 || frame < kz.tilt_at {
        crate::log!("[kazuyabot] f{} bouclier incliné vers le haut : son coup vient d'en haut (lui à {:+.0},{:+.0}{})", frame, o.pos_x - me.pos_x, above, if dunk { ", Power Dunk" } else { "" });
    }
    kz.tilt_at = frame;
    i.stick_y = 57;
    i
}

fn net_low_air(c: &Ctx, kz: &mut KzBrain) -> Option<BotInput> {
    let (p, o) = (&c.now.me, &c.now.opponent);

    if kz.in_bench || p.grounded || p.at_ledge || p.in_hitstun() || p.is_held() || c.stage.offstage(p.pos_x, p.pos_y) { return None; }
    if (o.pos_x - p.pos_x).abs() >= 30.0 || o.in_hitstun() || p.speed_y > 0.5 { return None; }
    let floor = c.world().floor_at(p.pos_x, p.pos_y)?;
    let t_land = ((p.pos_y - floor) / (-p.speed_y).max(0.4)).ceil();
    let lat = kz.latency() as f32;
    if t_land >= lat + 4.0 { return None; }
    if kz.last_reason != Some("je me pose à côté de lui : pas d'aerial") {
        kz.last_reason = Some("je me pose à côté de lui : pas d'aerial");
        crate::log!("[kazuyabot] f{} je me pose dans {:.0} f à côté de lui ({:.0}) : pas d'aerial (il sortirait au sol){}", c.now.frame_count, t_land, (o.pos_x - p.pos_x).abs(),
                    if t_land <= lat - 1.0 { if pose_sure(c, t_land) { ", bouclier envoyé pour la pose" } else { ", pose au ras du bord : pas de bouclier d'avance (ce serait un airdodge dans le vide)" } } else { "" });
    }
    kz.sits.note("pas d'aerial à ras du sol");

    Some(if t_land <= lat - 1.0 && pose_sure(c, t_land) { BotInput { shield: true, ..n() } } else { n() })
}

pub(crate) fn pose_sure(c: &Ctx, t_land: f32) -> bool {
    let p = &c.now.me;
    let w = c.world();
    let x = p.pos_x + p.speed_x * t_land.max(0.0);
    let Some(fl) = w.floor_at(x, p.pos_y) else { return false };
    [-6.0f32, 6.0].iter().all(|d| w.floor_at(x + d, p.pos_y).map_or(false, |f| (f - fl).abs() < 6.0))
}

pub(crate) fn net_wave(c: &Ctx, kz: &KzBrain) -> Option<f32> {
    let (me, o) = (&c.now.me, &c.now.opponent);

    if kz.in_bench || !c.mu.name.eq_ignore_ascii_case("terry") || o.status != *FIGHTER_STATUS_KIND_SPECIAL_N { return None; }
    let d = c.now.distance_x();
    if o.facing * (me.pos_x - o.pos_x) <= 0.0 || d >= 95.0 || o.motion_frame > 60.0 { return None; }
    let ground_y = if o.grounded { o.pos_y } else { c.world().floor_at(o.pos_x, o.pos_y).unwrap_or(0.0) };
    if me.pos_y - ground_y > 14.0 || (me.grounded && (me.pos_y - ground_y).abs() > 6.0) { return None; }
    let (v, at_x) = if o.grounded { (WAVE_SPEED_GROUND, WAVE_START_X) } else { (WAVE_SPEED_AIR, WAVE_START_X) };
    let closing = (me.speed_x * toward(c)).max(0.0);

    let wave = kz.projectiles.iter().filter(|p| p.owner == kz.opp_object && p.age >= 2 && p.vx * (me.pos_x - p.x) > 0.0
        && (p.y - ground_y).abs() < 12.0 && p.vx.abs() > 0.3).min_by(|a, b| (a.x - me.pos_x).abs().total_cmp(&(b.x - me.pos_x).abs()));
    if let Some(p) = wave {
        let gap = ((me.pos_x - p.x).abs() - 5.5).max(0.0);
        return Some(gap / (p.vx.abs() + closing).max(0.5));
    }

    let eta = ((d - at_x - v * (o.motion_frame - WAVE_START_F)) / (v + closing)).max(WAVE_START_F - o.motion_frame);
    (eta > -2.0).then_some(eta)
}

pub const WAVE_START_F: f32 = 11.0;
pub const WAVE_START_X: f32 = 8.0;
pub const WAVE_SPEED_GROUND: f32 = 2.3;
pub const WAVE_SPEED_AIR: f32 = 2.3;

fn wave_guard(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let me = &c.now.me;
    if me.in_hitstun() || !me.grounded || c.stance.low_shield || matches!(plan, Plan::Running { is_combo: true, .. }) { return None; }
    let eta = net_wave(c, kz)?;
    let frame = c.now.frame_count;

    if frame > kz.wave_pick.0 + 20 {
        let cpu = crate::input::OPP_IS_CPU.load(std::sync::atomic::Ordering::Relaxed) == 1;
        let micro = format!("{}décision vague / {}", if cpu { "cpu : " } else { "" }, if c.now.distance_x() < 45.0 { "près" } else { "loin" });
        let opts = wave_answer_weights(kz.wave_pick.2);
        let mut rng = Rng::new(frame.wrapping_mul(2654435761) ^ 0x5eed);
        let k = kz.sits.pick_at(&micro, &opts, &mut rng) as u8;
        kz.sits.note(opts[k as usize].0);
        kz.sits.decide(&micro, opts[k as usize].0, frame);
        let (ok, n, _, _) = kz.sits.seen_at(&micro, opts[k as usize].0);
        crate::log!("[kazuyabot] f{} son Power Wave : {} (la dernière fois : {} ; appris dans « {} » : {}/{})", frame, opts[k as usize].0,
                    match kz.wave_pick.2 { 0 => "bouclier", 1 => "esquive", _ => "-" }, micro, ok, n);
        kz.wave_pick = (frame, k, k, 0);
    }
    kz.wave_pick.0 = frame;
    let lat = kz.latency() as f32;
    if kz.wave_pick.1 == 1 {

        if frame <= kz.wave_pick.3 + 8 && matches!(plan, Plan::Running { .. }) { return phases::run_plan(plan, c.f); }
        if kz.wave_pick.3 == 0 && busy(me) == 0 && wave_dodge_now(eta, lat) {
            kz.wave_pick.3 = frame;
            kz.spot_punish_until = frame + 40;
            crate::log!("[kazuyabot] f{} son Power Wave arrive dans {:.0} f : ESQUIVE SUR PLACE (intangible à son arrivée, libre juste après)", frame, eta);
            return Some(react(c, kz, plan, "vague : esquive sur place",
                              vec![Step::Hold(1, BotInput { shield: true, ..n() }), Step::Hold(2, BotInput { shield: true, stick_y: -127, ..n() }), Step::Hold(4, n())]));
        }
        if kz.wave_pick.3 != 0 && frame <= kz.wave_pick.3 + 25 { return Some(n()); }
    }
    let moving = kz.cd_run.is_some() || me.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP || is_dashing(me);
    let commit = if moving { WAVE_COMMIT } else { 0.0 };
    let shield_at = kz.latency() as f32 + 3.0 + commit;
    if eta <= shield_at && busy(me) <= 1 {
        if kz.last_reason != Some("son Power Wave arrive : bouclier") {
            kz.last_reason = Some("son Power Wave arrive : bouclier");
            crate::log!("[kazuyabot] f{} son Power Wave arrive dans {:.0} f (lui à {:.0}{}) : bouclier levé d'avance, la punition attend que la vague soit bloquée",
                        c.now.frame_count, eta.max(0.0), c.now.distance_x(), if moving { ", je bougeais : bouclier décidé plus tôt" } else { "" });
        }
        *plan = Plan::Idle; kz.commit = None; kz.cmd.cancel(); kz.cd_run = None;
        return Some(BotInput { shield: true, ..n() });
    }
    if eta <= shield_at + WAVE_HOLD && busy(me) == 0 && !moving && kz.commit.is_none() && !matches!(plan, Plan::Running { .. }) {
        if kz.last_reason != Some("son Power Wave arrive : je l'attends accroupi") {
            kz.last_reason = Some("son Power Wave arrive : je l'attends accroupi");
            crate::log!("[kazuyabot] f{} son Power Wave arrive dans {:.0} f (lui à {:.0}) : pas de mouvement vers lui, je l'attends accroupi, bouclier à {:.0} f", c.now.frame_count, eta, c.now.distance_x(), shield_at);
        }
        return Some(st(0.0, -1.0));
    }
    None
}

pub const WAVE_COMMIT: f32 = 8.0;

pub const WAVE_HOLD: f32 = 60.0;

pub(crate) fn rec_arrive_weights(last: u8) -> [(&'static str, f32); 2] {
    let w = |k: u8, p: f32| if k == last { p * 0.35 } else { p };
    [("retour : up B dès qu'il porte", w(0, 0.5)), ("retour : up B au plus bas", w(1, 0.5))]
}

pub(crate) fn far_wings_go(yq: f32, rise: f32, late: bool) -> bool { yq < if late { -(rise * 0.8) } else { -10.0 } }

pub(crate) fn far_hold_wings(out: f32, yq: f32, rise: f32) -> bool { out >= 55.0 && yq > -(rise * 0.85) }

pub(crate) fn wave_answer_weights(last: u8) -> [(&'static str, f32); 2] {
    let w = |k: u8, p: f32| if k == last { p * 0.35 } else { p };
    [("vague : bouclier", w(0, 0.6)), ("vague : esquive sur place", w(1, 0.4))]
}

pub(crate) fn wave_dodge_now(eta: f32, lat: f32) -> bool { eta >= lat + 5.0 && eta <= lat + 10.0 }

fn dodge_grab(c: &Ctx) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let grabbing = [*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN].contains(&o.status);
    if !grabbing || !me.grounded || me.in_hitstun() || busy(me) > 0 { return None; }

    let slide = if o.status == *FIGHTER_STATUS_KIND_CATCH { 0.0 } else { (-o.speed_x * toward(c)).max(0.0) * (9.0 - o.motion_frame).max(0.0) };
    if c.now.distance_x() - slide > 18.0 || (o.pos_y - me.pos_y).abs() > 8.0 || o.motion_frame > 6.0 { return None; }

    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static AT: AtomicU64 = AtomicU64::new(0);
    let (f, a) = (c.now.frame_count, AT.load(Relaxed));
    if f > a + 20 || f < a { AT.store(f, Relaxed); return Some(BotInput { shield: true, stick_y: -127, ..n() }); }
    if f <= a + 1 { return Some(BotInput { shield: true, stick_y: -127, ..n() }); }
    Some(n())
}

fn block_on_reaction(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {

    if let Some(d) = power_dunk(c) {
        let me = &c.now.me;
        if me.grounded && !me.in_shield && dunk_hits_pad(&d, &|_t| (me.pos_x, me.pos_y), 3.0).is_none() { return None; }
    }

    if kz.cs_ewgf_at != 0 && c.now.frame_count < kz.cs_ewgf_at + 20 && kz.commit.map_or(false, |cm| cm.mv == K::Ewgf) { return None; }
    if let Some(i) = crack_shoot_ewgf(c, kz, plan) { return Some(i); }
    let r = block_on_reaction_inner(c, kz, plan);
    if r.is_some() { return r; }

    let (me, o) = (&c.now.me, &c.now.opponent);
    if !me.grounded || me.in_hitstun() || busy(me) > 0 { return None; }

    {
        let frame = c.now.frame_count;
        let key = (o.motion, frame.saturating_sub(o.motion_frame.max(0.0) as u64));
        let coming = crate::brain::movedb::lookup(c.opp_moves, o.motion).map_or(false, |m| o.motion_frame < m.first as f32);
        if coming && kz.def_choice.map_or(false, |(k, _)| k == key) && kz.commit.is_none() && !matches!(plan, Plan::Running { .. })
            && kz.cd_run.is_none() && kz.ctx != Some(ICtx::Step) {
            kz.last_reason = Some("défense choisie : j'attends sa frame sur place");

            if me.in_shield { return Some(BotInput { shield: true, ..n() }); }
            return Some(n());
        }
    }
    let t = special_startup(c, kz)?;
    let reach = c.now.distance_x() - 55.0 < c.mu.threat_range * 1.4 && (o.pos_y - me.pos_y).abs() < 30.0;
    let facing_me = o.facing * (me.pos_x - o.pos_x) > 0.0 || c.now.distance_x() < 12.0;
    if !reach || !facing_me || c.stance.low_shield { return None; }
    if kz.last_reason != Some("j'attends son spécial") && kz.wait_special_log + 30 < c.now.frame_count {
        kz.wait_special_log = c.now.frame_count;
        crate::log!("[kazuyabot] f{} il prépare un spécial (fin dans {:.0} f, lui à {:.0}) : pas d'approche dedans, j'attends sur place puis bouclier", c.now.frame_count, t, c.now.distance_x());
    }
    kz.last_reason = Some("j'attends son spécial");
    *plan = Plan::Idle;
    kz.commit = None;

    if me.in_shield { return Some(BotInput { shield: true, ..n() }); }
    Some(n())
}
fn block_on_reaction_inner(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let real = &c.now.opponent;
    let me = &c.now.me;
    if !me.grounded || me.in_hitstun() || busy(me) > 0 { return None; }
    let pseudo;
    let m: &crate::brain::movedb::OppMove = match crate::brain::movedb::lookup(c.opp_moves, real.motion) {
        Some(m) => m,
        None => {

            if let Some(t) = special_startup(c, kz).filter(|_| real.facing * (me.pos_x - real.pos_x) > 0.0 || c.now.distance_x() < 12.0) {
                let first = (real.motion_frame.max(0.0) + t) as u16;
                pseudo = crate::brain::movedb::OppMove { motion: real.motion, first, last: first + 18,
                                                         hit: crate::brain::moves::Hit { damage: 15.0, angle: 45.0, bkb: 55.0, kbg: 70.0 }, fkb: 0, charged: false };
                &pseudo
            } else {

                let d = c.now.distance_x();
                let facing_me = real.facing * (me.pos_x - real.pos_x) > 0.0;
                if attacking(real.status) && real.lag_left > 0 && d < c.mu.threat_range * 1.1 && (real.pos_y - me.pos_y).abs() < 25.0
                    && facing_me && !c.stance.low_shield {
                    return Some(BotInput { shield: true, ..n() });
                }
                return None;
            }
        }
    };
    let before_hit = m.first as f32 - real.motion_frame;

    let lat_x = kz.lat_extra() as f32;
    let bh = before_hit - lat_x;

    let toward_me = (me.pos_x - real.pos_x).signum();

    let fixed = if real.status == *FIGHTER_STATUS_KIND_SPECIAL_S { 55.0 } else if real.status == *FIGHTER_STATUS_KIND_SPECIAL_LW { 30.0 }
        else if real.status == *FIGHTER_STATUS_KIND_ATTACK_DASH { 25.0 }

        else if own_special(real.status) { 55.0 } else { 0.0 };
    let toward_v = (real.speed_x * toward_me).max(0.0);
    let returning = !real.grounded && (c.stage.offstage(real.pos_x, real.pos_y) || real.pos_y < me.pos_y - 10.0);
    let travel = if before_hit < 1.0 && fixed > 0.0 { (toward_v * (m.last as f32 - real.motion_frame + 1.0).max(0.0) + 4.0).min(fixed) }
        else { toward_v * before_hit.max(0.0) + if returning { 0.0 } else { fixed } };
    let facing_me = real.facing * (me.pos_x - real.pos_x) > 0.0 || c.now.distance_x() < 12.0;
    let close = (c.now.distance_x() - if facing_me { travel } else { 0.0 }) < c.mu.threat_range * 1.4 && (real.pos_y - me.pos_y).abs() < 30.0;
    let hold = |kz: &mut KzBrain| { kz.shield_hold = c.now.frame_count + ((m.last as f32 - real.motion_frame).max(0.0) as u64 + 3).min(30); };

    if me.status == *FIGHTER_STATUS_KIND_DASH && close && (2.0..=14.0).contains(&bh) && !kz.rage {
        if let Some(i) = dash_ewgf(c, kz, plan, "défense : EWGF depuis le dash, à travers son coup", 0, None, None) { return Some(i); }
    }

    let parry_ok = !c.stance.low_shield && real.grounded && !m.charged && m.last.saturating_sub(m.first) <= 6
        && c.now.distance_x() < 18.0 && (real.pos_y - me.pos_y).abs() < 10.0 && before_hit >= kz.latency() as f32 + 4.0;

    if close && before_hit < 1.0 && real.motion_frame <= m.last as f32 + 1.0 && !c.stance.low_shield {
        hold(kz);
        return Some(BotInput { shield: true, ..n() });
    }
    if !close || before_hit < 1.0 || before_hit > 30.0 { return None; }
    let mut os = opp_now(c, kz);
    os.actionable_in = (bh.max(0.0) as u32).saturating_sub(1);
    os.in_move = true;

    const NAMES: [&str; 10] = ["coup plus rapide", "heaven's door (armure)", "EWGF à travers", "esquive sur place", "dragon uppercut",
                               "tombstone", "crouch dash dessous", "roll en arrière", "recul (dash arrière)", "bouclier"];
    let active = (m.last as f32 - m.first as f32).max(0.0);
    let frame = c.now.frame_count;
    let key = (real.motion, frame.saturating_sub(real.motion_frame.max(0.0) as u64));
    let back = -toward(c);
    let room_back = if back > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
    let his_free = real.lag_left as f32 - lat_x;
    let dmg = m.hit.damage * crate::brain::physics::ONE_V_ONE_DAMAGE;
    let (a0, a1) = data::get(K::HeavensDoor).armor;
    let high = real.pos_y > me.pos_y + 10.0 || (!real.grounded && real.pos_y > me.pos_y + 4.0);
    let rel = |kz: &KzBrain, k: K| kz.ctx.map_or(false, |x| kz.cmd.reliability(k, x) > 0.5);
    let lead = |kz: &KzBrain, k: K| kz.ctx.map_or(99.0, |x| lead_of(kz, k, x) as f32);
    let (du0, du1) = data::get(K::Du).intangible;
    let (tb0, tb1) = data::get(K::Tombstone).intangible;
    let can_shield = !c.stance.low_shield;

    let faster = search(c, kz, &os, 2).filter(|b| b.value > 2.0 && (b.hit_frame as f32) + 2.0 < bh && b.mv != K::Grab);
    if kz.def_choice.map_or(true, |(k, _)| k != key) {
        let mut opts: Vec<(u8, f32)> = Vec::new();
        if faster.is_some() { opts.push((0, 3.0)); }
        if dmg > 0.5 && dmg <= data::HD_ARMOR_DAMAGE && kz.ctx.is_some() && bh >= a0 as f32 && active <= (a1 - a0) as f32 && real.percent >= 100.0 { opts.push((1, 1.5)); }

        if rel(kz, K::Ewgf) && active <= 7.0 && bh >= lead(kz, K::Ewgf) + 3.0 { opts.push((2, 1.2)); }
        if can_shield && bh >= 3.0 && active <= 14.0 && c.now.distance_x() < 25.0 {
            let w = if his_free >= 38.0 { 3.0 } else { 1.0 } * if crate::brain::goals::is(crate::brain::goals::DISADV) || crate::brain::goals::is(crate::brain::goals::HURT) { 1.5 } else { 1.0 };
            opts.push((3, w));
        }
        if !kz.rage && rel(kz, K::Du) && active <= (du1 - du0) as f32 && bh >= lead(kz, K::Du) + du0 as f32 { opts.push((4, 0.5)); }
        if kz.ctx.map_or(false, |x| matches!(x, ICtx::Crouch | ICtx::Stand)) && kz.ctx.map_or(false, |x| kz.cmd.reliability(K::Tombstone, x) > 0.4)
            && (real.pos_y - me.pos_y).abs() < 12.0 && active <= (tb1 - tb0) as f32 && bh >= lead(kz, K::Tombstone) + tb0 as f32 { opts.push((5, 1.5)); }
        if high && bh >= 2.0 && active <= 9.0 && kz.ctx.map_or(false, |x| x != ICtx::Step && kz.cmd.cmd_reliability(Cmd::Cd, x) > 0.5) {
            let room = if toward(c) > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
            if room > 25.0 { opts.push((6, 0.8)); }
        }
        if can_shield && bh >= 3.0 && room_back > 40.0 { opts.push((7, 1.0)); }
        if bh >= 6.0 && room_back > 30.0 { opts.push((8, 0.7)); }
        if can_shield { opts.push((9, 6.0)); }

        let go_super = can_shield && [0xdfe1bd74fu64, 0x14cae29db5].contains(&real.motion);
        if parry_ok || go_super { opts.retain(|o| o.0 == 9); if let Some(o) = opts.first_mut() { o.1 = 20.0; } }

        for o in opts.iter_mut() {
            let rep = kz.def_hist.iter().rev().take(4).filter(|k| **k == o.0).count() as i32;
            o.1 *= 0.4f32.powi(rep);
            if let Some(r) = kz.sits.rate_now(&format!("défense : {}", NAMES[o.0 as usize])) { o.1 *= (r * 2.0).clamp(0.2, 1.6); }
            let (t, bad) = kz.def_stats[o.0 as usize];
            let k = if crate::brain::goals::is(crate::brain::goals::DEF) { 0.9 } else { 0.7 };
            if t >= 3 { o.1 *= (1.0 - k * bad as f32 / t as f32).max(0.15); }
        }
        let total: f32 = opts.iter().map(|o| o.1).sum();
        if total <= 0.0 { return None; }
        let h = (frame.wrapping_mul(2654435761) ^ real.motion.wrapping_mul(40503) ^ (kz.def_hist.len() as u64).wrapping_mul(97)) >> 5;
        let mut r = (h % 10000) as f32 / 10000.0 * total;
        let mut pick = opts[opts.len() - 1].0;
        for o in &opts { if r < o.1 { pick = o.0; break; } r -= o.1; }
        kz.def_choice = Some((key, pick));
        kz.sits.note(&format!("défense : {}", NAMES[pick as usize]));
        kz.def_hist.push(pick);
        if kz.def_hist.len() > 16 { kz.def_hist.remove(0); }
        let list: Vec<String> = opts.iter().map(|o| format!("{} {:.0} %", NAMES[o.0 as usize], o.1 / total * 100.0)).collect();
        crate::log!("[kazuyabot] f{} défense (pierre-feuille-ciseaux) : {} | tiré parmi : {}", frame, NAMES[pick as usize], list.join(", "));
    }
    let pick = kz.def_choice.map_or(9, |x| x.1);
    let shield_now = |kz: &mut KzBrain| -> Option<BotInput> {
        if c.stance.low_shield { return None; }
        if before_hit <= kz.latency() as f32 + if parry_ok { 7.0 } else { 4.0 } {
            if kz.last_reason != Some("bouclier : son coup arrive") {
                crate::log!("[kazuyabot] f{} bouclier : son coup arrive dans {:.0} f (tenu jusqu'à la fin de son coup)", c.now.frame_count, before_hit);
                kz.last_reason = Some("bouclier : son coup arrive"); kz.shield_said_at = c.now.frame_count;
            }
            hold(kz);
            Some(BotInput { shield: true, ..n() })
        } else { None }
    };
    let only_best = |kz: &mut KzBrain, k: K, extra: u32| -> Option<KCand> {
        let mut os2 = opp_now(c, kz);
        os2.actionable_in = (bh + active).max(0.0) as u32 + extra;
        os2.in_move = true;
        let b = kbot(c, kz);
        let w = c.world();
        let only = [k];
        with_know(kz, Some(&only[..]), |kn| plan::best(&b, &os2, &w, kn, 1))
    };
    let mark = |kz: &mut KzBrain, k: u8| { kz.def_pending = Some((k, frame)); };

    if matches!(pick, 3 | 7 | 8) {
        if let Some((k, f0)) = kz.def_pending {
            if k == pick && frame > f0 && frame <= f0 + 10 && matches!(plan, Plan::Running { .. }) {
                return phases::run_plan(plan, c.f);
            }
        }
    }
    match pick {
        0 => if let Some(best) = faster { mark(kz, 0); return Some(launch(c, kz, plan, &best, "défense : plus rapide que son coup", None)); },
        1 => {
            if bh + active > a1 as f32 { return None; }
            if bh >= a0 as f32 {

                let room = if toward(c) > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
                if let Some(e) = only_best(kz, K::HeavensDoor, 10).filter(|e| e.value > 2.0 && e.wait == 0 && e.kills && room >= 35.0) {
                    mark(kz, 1); return Some(launch(c, kz, plan, &e, "défense : heaven's door à travers son coup (armure)", None));
                }
            }
        }
        2 => {
            let ld = lead(kz, K::Ewgf);
            if bh + active > ld + 8.0 { return None; }
            if bh >= ld + 1.0 {
                if let Some(e) = only_best(kz, K::Ewgf, 8).filter(|e| e.value > 2.0 && e.wait == 0) {
                    mark(kz, 2); return Some(launch(c, kz, plan, &e, "défense : EWGF à travers son coup (invincible)", None));
                }
            }
        }
        3 => {
            if bh + active > 17.0 { return None; }

            if bh >= 3.0 + (kz.lat_extra().min(4) / 2) as f32 {
                kz.spot_punish_until = frame + 40;
                mark(kz, 3);
                crate::log!("[kazuyabot] f{} ESQUIVE SUR PLACE : son coup dans {:.0} f (actif {:.0} f){}", frame, bh, active,
                            if his_free >= 38.0 { format!(", il reste bloqué {:.0} f : punition à la sortie", his_free) } else { String::new() });

                return Some(react(c, kz, plan, "esquive sur place",
                                  vec![Step::Hold(1, BotInput { shield: true, ..n() }), Step::Hold(2, BotInput { shield: true, stick_y: -127, ..n() }), Step::Hold(4, n())]));
            }
        }
        4 | 5 => {
            let k = if pick == 4 { K::Du } else { K::Tombstone };
            let (i0, i1) = if pick == 4 { (du0, du1) } else { (tb0, tb1) };
            let ld = lead(kz, k);
            if bh + active > ld + i1 as f32 { return None; }
            if bh >= ld + i0 as f32 {
                if let Some(e) = only_best(kz, k, 12).filter(|e| e.value > 3.0 && e.wait == 0) {
                    mark(kz, pick);
                    return Some(launch(c, kz, plan, &e, if pick == 4 { "défense : dragon uppercut à travers son coup (intangible)" } else { "défense : tombstone à travers son coup (invincible)" }, None));
                }
            }
        }
        6 => {
            if bh + active > 11.0 { return None; }
            if bh >= 2.0 { mark(kz, 6); return Some(cd_move(c, kz, plan, 20.0, "défense : crouch dash sous son coup (haut du corps intangible)")); }
        }
        7 => {
            if bh > 9.0 { return None; }

            if bh >= 3.0 + kz.lat_extra().min(4) as f32 {
                mark(kz, 7);
                return Some(react(c, kz, plan, "défense : roll en arrière",
                                  vec![Step::Hold(1, BotInput { shield: true, ..n() }), Step::Hold(2, BotInput { shield: true, stick_x: -127, ..n() }), Step::Hold(4, n())]));
            }
        }
        8 => {

            if bh >= 4.0 + kz.lat_extra().min(4) as f32 {
                mark(kz, 8);
                return Some(react(c, kz, plan, "défense : recul (dash arrière)", vec![Step::Hold(2, n()), Step::Hold(10, BotInput::stick(-1.0, 0.0))]));
            }
        }
        _ => {}
    }

    let r = shield_now(kz);

    let feasible = me.grounded && !me.at_ledge && busy(me) == 0 && kz.ctx != Some(ICtx::Step) && before_hit > kz.latency() as f32;
    if r.is_some() && pick == 9 && feasible && kz.def_pending.map_or(true, |p| p.1 + 30 < frame) { mark(kz, 9); }
    r
}

pub(crate) fn special_startup(c: &Ctx, kz: &KzBrain) -> Option<f32> {
    let o = &c.now.opponent;
    let special = [*FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_HI, *FIGHTER_STATUS_KIND_SPECIAL_LW].contains(&o.status) || own_special(o.status);
    if !special || o.can_act || kz.opp_special.1 || o.in_hitstun() { return None; }
    if crate::brain::movedb::lookup(c.opp_moves, o.motion).is_some() { return None; }
    Some(o.lag_left as f32 + 1.0)
}

fn special_live(c: &Ctx) -> bool {
    let o = &c.now.opponent;
    own_special(o.status) && o.lag_left > 0
        && crate::brain::movedb::lookup(c.opp_moves, o.motion).map_or(false, |m| o.motion_frame <= m.last as f32 + 1.0)
}

pub(crate) fn own_special(s: i32) -> bool {
    if cfg!(test) { s == *FIGHTER_STATUS_KIND_SPECIAL_LW + 5000 }
    else { own_special_in(s, *FIGHTER_STATUS_KIND_SPECIAL_LW, *FIGHTER_STATUS_KIND_FINAL, crate::brain::kz::opp_facer()) }
}

pub(crate) fn own_special_in(s: i32, special_lw: i32, fin: i32, facer: bool) -> bool {
    s > special_lw && s != fin && !(facer && own_move_status(s))
}

pub(crate) fn own_move_status(s: i32) -> bool {
    [*FIGHTER_DOLLY_STATUS_KIND_TURN_AUTO, *FIGHTER_DOLLY_STATUS_KIND_SQUAT_TURN_AUTO, *FIGHTER_DOLLY_STATUS_KIND_WALK_BACK, *FIGHTER_DOLLY_STATUS_KIND_WALK_BRAKE_BACK,
     *FIGHTER_DOLLY_STATUS_KIND_MISS_FOOT_BACK, *FIGHTER_DOLLY_STATUS_KIND_DASH_BACK, *FIGHTER_DOLLY_STATUS_KIND_TURN_RUN_BACK,
     *FIGHTER_RYU_STATUS_KIND_TURN_AUTO, *FIGHTER_RYU_STATUS_KIND_SQUAT_TURN_AUTO, *FIGHTER_RYU_STATUS_KIND_WALK_BACK, *FIGHTER_RYU_STATUS_KIND_WALK_BRAKE_BACK,
     *FIGHTER_RYU_STATUS_KIND_MISS_FOOT_BACK, *FIGHTER_RYU_STATUS_KIND_DASH_BACK, *FIGHTER_RYU_STATUS_KIND_TURN_RUN_BACK,
     *FIGHTER_DEMON_STATUS_KIND_TURN_AUTO, *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO, *FIGHTER_DEMON_STATUS_KIND_WALK_BACK, *FIGHTER_DEMON_STATUS_KIND_WALK_BRAKE_BACK,
     *FIGHTER_DEMON_STATUS_KIND_MISS_FOOT_BACK, *FIGHTER_DEMON_STATUS_KIND_DASH_BACK, *FIGHTER_DEMON_STATUS_KIND_TURN_RUN_BACK].contains(&s)
}

fn attacking(s: i32) -> bool {
    [*FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_STATUS_KIND_ATTACK_DASH, *FIGHTER_STATUS_KIND_ATTACK_S3, *FIGHTER_STATUS_KIND_ATTACK_HI3,
     *FIGHTER_STATUS_KIND_ATTACK_LW3, *FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_HI4, *FIGHTER_STATUS_KIND_ATTACK_LW4,
     *FIGHTER_STATUS_KIND_ATTACK_AIR].contains(&s) || (*FIGHTER_STATUS_KIND_SPECIAL_N..=*FIGHTER_STATUS_KIND_SPECIAL_LW).contains(&s)
}

const PROJ_R: f32 = 3.0;

fn projectile_threat(c: &Ctx, kz: &KzBrain) -> Option<(Proj, u32)> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let mut threat: Option<(Proj, u32)> = None;

    for p in kz.projectiles.iter().filter(|p| p.owner == kz.opp_object && p.age >= 1) {
        let speed = (p.vx * p.vx + p.vy * p.vy).sqrt();
        if !p.hitbox && speed < 0.4 { continue; }

        if !p.hitbox && TETHER_KINDS.contains(&p.kind) { continue; }
        let stuck_to_him = (p.x - o.pos_x).abs() < 10.0 && (p.y - o.pos_y).abs() < 16.0 && (p.vx - o.speed_x).abs() < 0.35 && (p.vy - o.speed_y).abs() < 0.35;
        if !p.hitbox && stuck_to_him { continue; }
        if p.vx * (me.pos_x - p.x) <= 0.0 && (p.x - me.pos_x).abs() > 6.0 { continue; }

        let mut q = *p;
        if me.grounded { q.vx -= me.speed_x; }
        if let Some(t) = projectiles::first_contact(&q, 45, me.pos_x - 5.5, me.pos_x + 5.5, me.pos_y - 1.0, me.pos_y + 21.0, PROJ_R) {
            if threat.map_or(true, |(_, bt)| t < bt) { threat = Some((*p, t)); }
        }
    }
    threat
}

fn note_projectile(c: &Ctx, kz: &mut KzBrain, p: &Proj, t: u32, what: &'static str) {
    kz.proj_last = Some((p.id, c.now.frame_count, what));
    if kz.proj_logged.contains(&p.id) || kz.proj_log_count >= 60 { return; }
    kz.proj_logged.rotate_right(1);
    kz.proj_logged[0] = p.id;
    kz.proj_log_count += 1;
    crate::log!("[kazuyabot] f{} projectile (type {}, hitbox {}, vitesse {:+.1},{:+.1}) arrive dans {} f : {}", c.now.frame_count, p.kind,
                if p.hitbox { "vue" } else { "pas vue" }, p.vx, p.vy, t, what);
}

fn urgent_projectile(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let me = &c.now.me;
    if me.in_hitstun() || me.is_held() || busy(me) > 0 || kz.ref_watch.is_some() { return None; }
    let (p, t) = projectile_threat(c, kz)?;
    let lat = kz.latency();

    if me.grounded && !me.in_shield {
        let (_, py0) = projectiles::predict(&p, t);
        let ground_wave = p.vx.abs() >= 1.0 && p.ay.abs() < 0.05 && p.vy.abs() < 0.3 && py0 - me.pos_y < 8.0;
        let th = t.saturating_sub(kz.lat_extra());

        let far = (c.now.opponent.pos_x - me.pos_x).abs() >= 80.0;
        if ground_wave && far && th >= ks::JUMP_SQUAT + 8 && th <= ks::JUMP_SQUAT + 16 {
            note_projectile(c, kz, &p, t, "onde au sol : saut complet par-dessus, vers lui");
            kz.cmd.cancel();
            kz.cd_watch = None;
            kz.motion_lock = 0;
            return Some(react(c, kz, plan, "Power Wave : saut complet par-dessus, vers lui",
                              vec![Step::Hold(plan::FULL_HOLD + 1, BotInput { jump: true, ..st(0.7, 0.0) }), Step::Hold(24, st(0.8, 0.0))]));
        }
    }

    let moving = kz.cd_run.is_some() || me.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP || is_dashing(me);
    if t > lat + 4 + kz.lat_extra() + if moving && kz.lat_extra() >= 2 { WAVE_COMMIT as u32 } else { 0 } { return None; }
    let (_, py) = projectiles::predict(&p, t);
    let high = py - me.pos_y > 8.0;
    if me.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP && high && kz.step_frame + t <= 12 {
        note_projectile(c, kz, &p, t, "crouch dash en cours : il passe sur le haut du corps intangible");
        return None;
    }
    if me.grounded {
        if c.stance.low_shield && me.shield_hp < 12.0 { note_projectile(c, kz, &p, t, "bouclier presque cassé : pas de bouclier"); return None; }
        note_projectile(c, kz, &p, t, "bouclier tout de suite");
        kz.cmd.cancel();
        kz.cd_watch = None;
        kz.cd_run = None;
        kz.motion_lock = 0;
        return Some(react(c, kz, plan, "bouclier : projectile", vec![Step::Hold(t + 6, BotInput { shield: true, ..n() })]));
    }

    if !kz.my_airdodge_used && !c.stage.offstage(me.pos_x, me.pos_y) && t + 1 >= lat + 2 && kz.commit.is_none() && matches!(plan, Plan::Idle) {
        note_projectile(c, kz, &p, t, "airdodge");
        return Some(react(c, kz, plan, "airdodge : projectile", vec![Step::Hold(1, BotInput { shield: true, ..n() }), Step::Hold(4, n())]));
    }
    note_projectile(c, kz, &p, t, "rien de possible (en l'air sans airdodge)");
    None
}

fn projectile_defense(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, threat: (Proj, u32)) -> Option<BotInput> {
    let me = &c.now.me;
    if !me.grounded || me.in_hitstun() || busy(me) > 0 || kz.ref_watch.is_some() { return None; }
    let frame = c.now.frame_count;
    let (p, t_real) = threat;

    let lat_x = kz.lat_extra();
    let t_hit = t_real.saturating_sub(lat_x);
    let side = (p.x - me.pos_x).signum();
    let fwd = toward(c);
    let (_, py) = projectiles::predict(&p, t_real);
    let rel_y = py - me.pos_y;
    let opp_d = c.now.distance_x();
    let o = &c.now.opponent;

    if rel_y > 6.0 && side == fwd {
        if let Some(x) = kz.ctx {
            let start = if x == ICtx::Step { 0 } else { 2 };
            if t_hit >= start + 2 && t_hit <= start + 11 && kz.cmd.cmd_reliability(Cmd::Cd, x) > 0.3 {
                return Some(cd_move(c, kz, plan, 40.0, "crouch dash sous son projectile"));
            }
            if x == ICtx::Step && kz.step_frame + t_real <= 12 { return Some(hold_df(c, kz)); }
        }
    }

    let fast = p.vx.abs() >= 1.2 && p.ay.abs() < 0.05;

    let jump_ok = !c.mu.name.eq_ignore_ascii_case("terry") || opp_d > 70.0;
    if jump_ok && fast && rel_y < 6.0 && t_hit >= ks::JUMP_SQUAT + 8 && t_hit <= ks::JUMP_SQUAT + 16 {
        return Some(react(c, kz, plan, "saut complet par-dessus son projectile", vec![Step::Hold(plan::FULL_HOLD + 1, BotInput { jump: true, ..st(0.7, 0.0) }), Step::Hold(24, st(0.8, 0.0))]));
    }

    let straight = p.ay.abs() < 0.05 && p.vy.abs() < 1.2 && p.vx.abs() >= 0.8;
    let coming = p.age >= 3 && straight && t_hit <= 24 && p.vx * (me.pos_x - p.x) > 0.0;
    if let Some(x) = kz.ctx.filter(|x| crate::config::REFLECT_ON && coming && matches!(x, ICtx::Stand | ICtx::Walk)) {

        let known = kz.reflect.kinds.iter().any(|k| k.0 == p.kind);
        let chance = if known || p.vx.abs() >= 1.5 { kz.reflect.chance(p.kind) } else { 0.0 };
        let lsk_ok = kz.cmd.reliability(K::Lsk, x) > 0.3;

        let safe = opp_d > 38.0 || o.lag_left > 25;
        if side == fwd && chance >= 0.45 && lsk_ok && safe {
            let lead = lead_of(kz, K::Lsk, x);
            let early = kz.reflect.early.max(0) as u32;

            let zone = data::LSK_REFLECT_ZONE;
            let (r0, r1) = data::LSK_REFLECT;
            for press in lead..=lead + 3 {
                let advance = 1.6 * press as f32;
                let bx = me.pos_x + fwd * advance;
                let (x0, x1) = if fwd > 0.0 { (bx + zone.x0, bx + zone.x1) } else { (bx - zone.x1, bx - zone.x0) };
                let Some(tz) = projectiles::first_contact(&p, 45, x0, x1, me.pos_y + zone.y0, me.pos_y + zone.y1, PROJ_R) else { continue };
                let tz = tz.saturating_sub(lat_x);
                let open = press + r0.saturating_sub(early);
                let close = press + r1;
                if tz >= open && tz <= close {
                    if press > lead { return None; }
                    kz.stats.reflect_tries += 1;
                    kz.ref_watch = Some(RefWatch { id: p.id, kind: p.kind, start: frame + (lat_x + lead) as u64, my_pct: me.percent, side });
                    let cand = KCand { ap: Ap::Wait, dir: fwd, mv: K::Lsk, facing: fwd, wait: 0, press: lead, hit_frame: tz, value: 1.0,
                                       kills: false, ctx: x, aux: 0, land: 0, ff: 0, end: lead + data::get(K::Lsk).faf, gap: 0.0, pred: None };
                    crate::log!("[kazuyabot] f{} REFLECT : LSK pour le projectile (type {}) qui arrive dans {} f", frame, p.kind, t_hit);
                    return Some(launch(c, kz, plan, &cand, "reflect au Left Splits Kick", None));
                }
                if tz < open { break; }
            }
        }
    }

    if t_real <= kz.latency() + 4 + kz.lat_extra() && !(c.stance.low_shield && me.shield_hp < 12.0) {
        note_projectile(c, kz, &p, t_real, "bouclier");
        return Some(react(c, kz, plan, "bouclier : projectile", vec![Step::Hold(t_real + 6, BotInput { shield: true, ..n() })]));
    }
    None
}

fn hold_grab(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> BotInput {
    if kz.throw_done { return phases::run_plan(plan, c.f).unwrap_or_default(); }
    let now = c.now;
    let (p, o) = (&now.me, &now.opponent);
    let pick = pick_throw(c, kz, p.pos_x, p.pos_y, p.facing, o.percent);
    let name = if pick.rd { "rage drive" } else { data::throw(pick.t).name };
    crate::log!("[kazuyabot] f{} grab -> {}{} (valeur {:.0}) à {:.0} % | marges de kill (meilleure DI / sans DI) : {}", now.frame_count, name,
                if pick.sure { " : KILL" } else if pick.likely { " : KILL s'il DI mal" } else { "" }, pick.value, o.percent, pick.margins);
    kz.throw_done = true;
    if !pick.rd && pick.t == data::KThrow::D { kz.dthrow_at = now.frame_count; }

    kz.throw_faf = if pick.rd { None } else { Some(kz.throw_faf_for(pick.t)) };
    *plan = Plan::absolute(throw_steps(&pick, p.facing), true);
    phases::run_plan(plan, c.f).unwrap_or_default()
}

struct ThrowPick { rd: bool, t: data::KThrow, value: f32, sure: bool, likely: bool, margins: String }

fn throw_steps(pick: &ThrowPick, facing: f32) -> Vec<Step> {
    let td = data::throw(pick.t);
    if pick.rd { return vec![Step::Hold(24, n())]; }
    vec![Step::Hold(2, st(td.stick.0 * facing, td.stick.1)), Step::Hold(td.release, n())]
}

pub fn throw_choice(c: &Ctx, kz: &KzBrain, bx: f32, by: f32, facing: f32, pct: f32) -> (&'static str, String) {
    let p = pick_throw(c, kz, bx, by, facing, pct);
    (if p.rd { "rage drive" } else { data::throw(p.t).name }, format!("valeur {:.0} | {}", p.value, p.margins))
}

fn pick_throw(c: &Ctx, kz: &KzBrain, bx: f32, by: f32, facing: f32, pct: f32) -> ThrowPick {
    let w = c.world();
    let mut kill: Option<(Option<data::KThrow>, f32)> = None;
    let mut likely: Option<(Option<data::KThrow>, f32)> = None;
    let mut margins = Vec::new();
    let mut consider = |t: Option<data::KThrow>, m: f32, mn: f32, name: &str| {
        margins.push(format!("{} {:+.0}/{:+.0}", name, m, mn));
        if m >= 0.0 && kill.map_or(true, |(_, bm)| m > bm) { kill = Some((t, m)); }
        if mn >= 0.0 && likely.map_or(true, |(_, bm)| mn > bm) { likely = Some((t, mn)); }
    };
    if kz.rage {
        consider(None, plan::rage_drive_margin_with(pct, &c.body, bx, by, facing, &w, false),
                 plan::rage_drive_margin_with(pct, &c.body, bx, by, facing, &w, true), "rage drive");
    }
    for t in data::THROWS {
        consider(Some(t), plan::throw_margin(t, pct, &c.body, bx, by, facing, &w, kz.rage),
                 plan::throw_margin_with(t, pct, &c.body, bx, by, facing, &w, kz.rage, true), data::throw(t).name);
    }
    let margins = margins.join(", ");
    let mk = |t: Option<data::KThrow>, value: f32, sure: bool, likely: bool, margins: String|
        ThrowPick { rd: t.is_none(), t: t.unwrap_or(data::KThrow::D), value, sure, likely, margins };

    let to_edge = (bx - c.stage.edge_left).min(c.stage.edge_right - bx);
    if pct >= 140.0 && to_edge < 35.0 && kill.is_none() { return mk(Some(data::KThrow::U), 1000.0, true, false, format!("{} | up throw au rebord dès 140 % (tes tests)", margins)); }
    if let Some((t, m)) = kill { return mk(t, 1000.0 + m, true, false, margins); }

    if kz.rage {
        let m_nodi = plan::rage_drive_margin_with(pct, &c.body, bx, by, facing, &w, true);
        if m_nodi >= -20.0 || pct >= 100.0 { return mk(None, 900.0 + m_nodi, false, m_nodi >= 0.0, margins); }
    }

    if pct < 100.0 && kz.facts.dthrow_ewgf != 0 {
        return mk(Some(data::KThrow::D), 500.0, false, false, format!("{} | down throw (sa suite : EWGF, sous 100 %)", margins));
    }

    let _ = likely;
    let mut best: (data::KThrow, f32) = (data::KThrow::D, f32::MIN);
    let mut pos_notes = Vec::new();
    for t in data::THROWS {
        let td = data::throw(t);
        let dir = if td.stick.0 == 0.0 { facing } else { td.stick.0 * facing };
        let pre = pct + td.pre * crate::brain::physics::ONE_V_ONE_DAMAGE;

        let pos = throw_position_value(&td, pre, c, kz, bx, by, facing, &w) * if pct < 100.0 { 0.5 } else { 1.0 };
        pos_notes.push(format!("{} {:+.0}", td.name, pos));

        let b = KBot { x: bx, y: by, vx: 0.0, vy: 0.0, facing, grounded: true, has_dj: true,
                       busy: kz.throw_faf_for(t).saturating_sub(td.release), in_shield: false, crouch_frames: 0, rage: kz.rage, wings_ok: true,
                       ctx: Some(ICtx::Stand), step_frame: 0, dashing: false, cj_reps: 0, repeat_in: 0, smash_ok: true, buffer_ok: true, early_ok: true, jump_k: 0, air_k: 0, jump_held: false, lsk_risk: false };
        let (vx0, vy0) = (bx + td.at.0 * facing, by + td.at.1);
        let follow = [-1.0f32, 1.0].iter().map(|di| {
            let l = plan::launch(&td.hit, pre, &c.body, dir, td.grounded, *di, 1.0, kz.rage);
            let os = OppState { x: vx0, y: vy0 + 2.0, vx: l.vx, vy: l.vy, grounded: false, percent: pre + td.hit.damage * 1.2,
                                actionable_in: plan::actionable_after(&l), body: c.body, lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };

            with_know(kz, None, |k| plan::best_from(&b, &os, &w, k, 2, &[K::Grab]).map(|x| x.value.max(0.0)).unwrap_or(0.0))
        }).fold(f32::MAX, f32::min);
        let v = (td.pre + td.hit.damage) * 1.2 + follow + pos;
        if v > best.1 { best = (t, v); }
    }
    mk(Some(best.0), best.1, false, false, format!("{} | position : {}", margins, pos_notes.join(", ")))
}

pub(crate) fn throw_position_value(td: &data::ThrowData, pre: f32, c: &Ctx, kz: &KzBrain, bx: f32, by: f32, facing: f32, w: &crate::brain::planner::World) -> f32 {
    let dir = if td.stick.0 == 0.0 { facing } else { td.stick.0 * facing };
    let (x0, y0) = (bx + td.at.0 * facing, by + td.at.1 + 2.0);
    let (le, re) = w.edges;
    let half = ((re - le) / 2.0).max(30.0);
    let cx = (le + re) / 2.0;
    let me_c = ((bx - cx).abs() / half).min(1.0);
    [-1.0f32, 0.0, 1.0].iter().map(|di| {
        let l = plan::launch(&td.hit, pre, &c.body, dir, td.grounded, *di, 1.0, kz.rage);
        let t = plan::actionable_after(&l);
        let (x, _) = crate::brain::physics::trajectory_end(x0, y0, &l, &c.body, t);
        let out = if x < le { le - x } else if x > re { x - re } else { 0.0 };
        if out > 0.0 { (6.0 + 0.08 * pre + 0.1 * out.min(60.0)).min(20.0) }
        else { 5.0 * (((x - cx).abs() / half).min(1.0) - me_c) }
    }).fold(f32::MAX, f32::min)
}

fn practice(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {

    if !crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed) { return None; }
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if !(o.on_rebirth() || o.status == *FIGHTER_STATUS_KIND_DEAD) { return None; }
    if !me.grounded || frame < kz.last_practice + 18 { return None; }
    let s = c.stage;
    if me.pos_x - s.edge_left < 32.0 || s.edge_right - me.pos_x < 32.0 { return None; }
    let x = kz.ctx?;

    const ORDER: [(Cmd, K); 16] = [
        (Cmd::Ewgf, K::Ewgf), (Cmd::DFtilt, K::DFtilt1), (Cmd::CrouchJab, K::CrouchJab), (Cmd::Dgf, K::Dgf), (Cmd::UFtilt, K::UFtilt1),
        (Cmd::DBtilt, K::DBtilt), (Cmd::Utilt, K::Utilt1), (Cmd::Tombstone, K::Tombstone), (Cmd::Csk, K::Csk),
        (Cmd::UBtilt, K::UBtilt), (Cmd::Du, K::Du), (Cmd::SpinDemon, K::SpinDemon), (Cmd::Btilt, K::Btilt), (Cmd::Ftilt, K::Ftilt),
        (Cmd::Dtilt, K::Dtilt), (Cmd::Wgf, K::Wgf),
    ];

    let needs = |cm: Cmd, cx: ICtx| -> bool {
        if cm.n_variants(cx) == 0 { return false; }
        let (tries, ok) = kz.cmd.attempts(cm, cx);
        ok < 2 && tries < 14
    };
    for (cm, id) in ORDER {
        if !needs(cm, x) { continue; }

        if kz.rage && cm == Cmd::Du { continue; }

        if x == ICtx::Step && (kz.step_frame < 2 || kz.step_frame > 9) { break; }
        let fwd = cmd_fwd(c, kz);
        let cand = KCand { ap: Ap::Wait, dir: fwd, mv: id, facing: fwd, wait: 0, press: lead_of(kz, id, x), hit_frame: lead_of(kz, id, x) + data::get(id).startup,
                           value: 0.0, kills: false, ctx: x, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
        kz.last_practice = frame;
        kz.stats.practice += 1;
        crate::log!("[kazuyabot] f{} entraînement (il est au respawn) : {} {} (variante {})", frame, cm.name(), x.name(), kz.cmd.variant(cm, x));
        let i = launch(c, kz, plan, &cand, "entraînement", None);
        kz.watch = None;
        kz.commit = None;
        kz.stats.planned = kz.stats.planned.saturating_sub(1);
        return Some(i);
    }

    if x != ICtx::Crouch && ORDER.iter().any(|(cm, _)| needs(*cm, ICtx::Crouch)) {
        kz.last_practice = frame;
        return Some(react(c, kz, plan, "entraînement : accroupi", vec![Step::Hold(9, st(0.0, -1.0))]));
    }
    if (ORDER.iter().any(|(cm, _)| needs(*cm, ICtx::Step)) || (kz.cd.chain_ok < 2 && kz.cd.chain_fail < 12)) && x != ICtx::Step {
        kz.last_practice = frame.saturating_sub(30);
        return Some(cd_move(c, kz, plan, 30.0, "entraînement : crouch dash"));
    }
    if x == ICtx::Step && kz.cd.chain_ok < 2 && kz.cd.chain_fail < 12 {
        return Some(cd_move(c, kz, plan, 30.0, "entraînement : crouch dash rechaîné"));
    }
    None
}

fn respawn_wait(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let d2 = ((o.pos_x - me.pos_x).powi(2) + (o.pos_y - me.pos_y).powi(2)).sqrt();
    if d2 < 16.0 && !o.on_rebirth() && o.speed_y <= 0.5 {

        if let Some(i) = net_contact(c, kz, plan) { return i; }
        return BotInput { shield: true, ..n() };
    }
    let side = if me.pos_x >= o.pos_x { 1.0 } else { -1.0 };
    let target = (o.pos_x + side * 28.0).clamp(c.stage.edge_left + 15.0, c.stage.edge_right - 15.0);
    if (target - me.pos_x).abs() > 6.0 { return move_to(c, kz, plan, target, "son respawn : placement"); }
    space_dance(c, kz, plan, rng, true)
}

fn hold_df(c: &Ctx, kz: &KzBrain) -> BotInput { st(0.71 * cmd_fwd(c, kz), -0.71) }

fn cd_ride(c: &Ctx, kz: &KzBrain, keep_df: bool) -> BotInput { if kz.step_frame < 3 || keep_df { hold_df(c, kz) } else { n() } }

fn cd_left(kz: &KzBrain) -> f32 { (kz.step_frame + 1..=data::cd::LEN).map(|f| kz.cd.disp_at(f)).sum() }

fn cd_feint(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, kind: EarlyKind, why: &'static str) -> Option<BotInput> {
    let fwd = cmd_fwd(c, kz);
    cdloop::start(c, kz, plan, kind, fwd, why)
}

pub fn cd_feint_with(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, m: usize, fi: usize, kind: EarlyKind, why: &'static str) -> Option<BotInput> {
    let x = kz.ctx.filter(|x| *x != ICtx::Step)?;
    if kz.cmd.cmd_reliability(Cmd::Cd, x) < 0.3 { return None; }
    let (seq, start) = cmd::cd_frames(kz.cmd.variant(Cmd::Cd, x), x)?;
    let frame = c.now.frame_count;
    let fwd = cmd_fwd(c, kz);
    let fl = |i: BotInput| -> BotInput { let mut i = i; if fwd < 0.0 { i.stick_x = i.stick_x.saturating_neg(); i.cstick_x = i.cstick_x.saturating_neg(); } i };
    let at = crate::brain::kz::EARLY_AT[fi];

    let mut steps: Vec<Step> = seq.into_iter().map(|i| Step::Hold(1, fl(i))).collect();
    let nn = crate::brain::kz::early_neutral(m);
    if at > 2 + nn { steps.push(Step::Hold(at - 2 - nn, fl(DF))); }
    steps.extend(crate::brain::kz::early_steps(m, fl));

    steps.push(Step::Hold(2, fl(crate::brain::kz::early_after_for(kind))));
    kz.cmd.expect_cmd(Cmd::Cd, frame + start as u64, c.now.me.status, x);
    let idx = (start as u32 + at - 1) as u64;
    let hold = crate::brain::kz::early_hold(m) as u64;
    kz.early_watch = Some(EarlyWatch { m, fi, at: frame + idx + hold + kz.latency() as u64 + 2, want: kind });
    kz.rescue_cancel = Some((kind, frame + idx + kz.latency() as u64 + 2));
    kz.cancel_trace = Some((m, fi));

    kz.motion_lock = frame + idx + hold + 1 + kz.latency() as u64;
    if kz.last_reason != Some(why) {
        crate::log!("[kazuyabot] f{} {} ({}, frame {}) (distance {:.0})", frame, why, crate::brain::kz::early_name(m), at, c.now.distance_x());
        kz.last_reason = Some(why);
    }
    kz.commit = None;
    *plan = Plan::absolute(steps, false).replan_on_hit();
    Some(phases::run_plan(plan, c.f).unwrap_or_default())
}

fn cd_move(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, need: f32, why: &'static str) -> BotInput {
    let frame = c.now.frame_count;
    let fwd = cmd_fwd(c, kz);
    let fl = |i: BotInput| -> BotInput { let mut i = i; if fwd < 0.0 { i.stick_x = i.stick_x.saturating_neg(); i.cstick_x = i.cstick_x.saturating_neg(); } i };
    match kz.ctx {
        Some(ICtx::Step) => {
            let f = kz.step_frame;
            let chain = kz.cd.chain_works() && need > cd_left(kz) + 5.0;

            let lat = kz.latency();
            let p = &c.now.me;
            let room = if p.facing > 0.0 { c.stage.edge_right - p.pos_x } else { p.pos_x - c.stage.edge_left };

            let zin = in_his_zone(c, kz, 10.0) && !why.starts_with("défense") && !why.contains("sous son") && !why.starts_with("entraînement");
            if zin && f <= 9 && !kz.cd_stop_failed(frame) {
                if let Some(i) = cdloop::start_in_cd(c, kz, plan, EarlyKind::Crouch, 0, "crouch dash annulé accroupi (à sa portée : pas de dash)") { return i; }
            }
            if cdloop::wave_ok(kz, need, room) && f <= 12 && !zin {
                if let Some(i) = cdloop::start_in_cd(c, kz, plan, EarlyKind::Dash, 0, "wavedash") { return i; }
            }

            if !cdloop::wave_ok(kz, need, room) && need + 2.0 < cd_left(kz) && f <= 10 && kz.cd_loop.rate(2) >= 0.5 && !kz.cd_stop_failed(frame) {
                let mut at = f + 2;
                let mut covered = 0.0;
                while at < 12 && covered + kz.cd.disp_at(at) <= need { covered += kz.cd.disp_at(at); at += 1; }
                if let Some(i) = cdloop::start_in_cd(c, kz, plan, EarlyKind::Crouch, at, "crouch dash arrêté sur la cible") { return i; }
            }
            if chain && f + 1 + lat >= kz.cd.chain_at && kz.cd_watch.is_none() {
                kz.cd_watch = Some(CdWatch { at_frame: f + 1 + lat, deadline: frame + lat as u64 + 6 });
                *plan = Plan::absolute(vec![Step::Hold(1, fl(DF)), Step::Hold(1, st(0.0, -1.0)), Step::Hold(3, fl(DF))], false);
                kz.commit = None;
                kz.motion_lock = frame + 3 + lat as u64;
                return phases::run_plan(plan, c.f).unwrap_or_default();
            }
            cd_ride(c, kz, chain)
        }
        Some(x) => {
            let Some((seq, start)) = cmd::cd_frames(kz.cmd.variant(Cmd::Cd, x), x) else { return st(fwd * 0.8, 0.0) };
            kz.cmd.expect_cmd(Cmd::Cd, frame + start as u64, c.now.me.status, x);
            if kz.last_reason != Some(why) {
                crate::log!("[kazuyabot] f{} {} (distance {:.0}, à couvrir {:.0})", frame, why, c.now.distance_x(), need);
                kz.last_reason = Some(why);
            }

            let p = &c.now.me;
            let room = if fwd > 0.0 { c.stage.edge_right - p.pos_x } else { p.pos_x - c.stage.edge_left };
            let zin = in_his_zone(c, kz, 10.0) && !why.starts_with("défense") && !why.contains("sous son") && !why.starts_with("entraînement");
            if zin {
                if let Some(i) = cdloop::start(c, kz, plan, EarlyKind::Crouch, fwd, "petit pas : CDC (à sa portée : pas de dash)") { return i; }
            }
            if need > 14.0 && cdloop::wave_ok(kz, need, room) && !zin {
                if let Some(i) = cdloop::start(c, kz, plan, EarlyKind::Dash, fwd, "wavedash") { return i; }
            }

            let mut steps: Vec<Step> = seq.into_iter().map(|i| Step::Hold(1, fl(i))).collect();
            steps.push(Step::Hold(2, fl(DF)));
            *plan = Plan::absolute(steps, false);
            kz.commit = None;

            kz.motion_lock = frame + start as u64 + 1 + kz.latency() as u64;
            phases::run_plan(plan, c.f).unwrap_or_default()
        }

        None => st(fwd * 0.8, 0.0),
    }
}

pub(crate) const BACK_CDC_MIN: f32 = 8.0;

pub(crate) const FLICK_WINDOW: u64 = 4;

pub(crate) const LSK_WINDOW: u64 = 16;

const FWD_FULL: BotInput = BotInput { stick_x: 125, stick_y: -22, ..BotInput::NEUTRAL };

fn c_down_a() -> BotInput { crate::brain::kz::macros::to_input((0x81, 0, -71, 0, -71)) }

pub(crate) fn wave_steps(m: usize, fl: impl Fn(BotInput) -> BotInput) -> Vec<Step> {
    if m == 1 { vec![Step::Hold(3, c_down_a()), Step::Hold(2, fl(FWD_FULL))] }
    else { vec![Step::Hold(1, st(0.0, -1.0)), Step::Hold(3, fl(DF))] }
}
fn wave_reentry(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, need: f32) -> Option<BotInput> {
    let p = &c.now.me;

    if p.status != *FIGHTER_STATUS_KIND_DASH || p.motion_frame > 5.0 || need < cdloop::WAVE_MIN_NEED || !kz.wave.usable() || kz.cd_loop.rate(3) < 0.5 { return None; }
    let fwd = p.facing;
    let room = if fwd > 0.0 { c.stage.edge_right - p.pos_x } else { p.pos_x - c.stage.edge_left };
    if room < cdloop::WAVE_MIN_ROOM { return None; }
    cdloop::start_reentry(c, kz, plan, "wavedash : relance")
}

fn back_move(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, need: f32) -> BotInput {
    let p = &c.now.me;
    let back = -toward(c);
    let to_edge = if back < 0.0 { p.pos_x - c.stage.edge_left } else { c.stage.edge_right - p.pos_x };

    if to_edge < 14.0 { return st(0.0, -1.0); }

    if in_his_zone(c, kz, 0.0) { kz.sits.note("à sa portée : pas de recul en backdash"); return st(0.0, -1.0); }

    if need > 14.0 && to_edge > 35.0 && kz.ctx.map_or(false, |x| x != ICtx::Step) && c.now.distance_x() >= BACK_CDC_MIN {
        let (_, _, rel) = kz.early.best(EarlyKind::Back, false);
        if rel >= 0.6 { if let Some(i) = cd_feint(c, kz, plan, EarlyKind::Back, "recul : crouch dash puis backdash") { return i; } }
    }
    if need > 14.0 && kz.ctx == Some(ICtx::Stand) && p.status != *FIGHTER_DEMON_STATUS_KIND_DASH_BACK {

        return react(c, kz, plan, "backdash (recul)", vec![Step::Hold(1, st(-1.0, 0.0)), Step::Hold(1, n())]);
    }

    if c.now.distance_x() >= BACK_CDC_MIN && to_edge > 35.0 && kz.ctx.map_or(false, |x| x != ICtx::Step) {
        if let Some(i) = cd_feint(c, kz, plan, EarlyKind::Back, "recul : crouch dash puis backdash") { return i; }
    }
    st(0.0, -1.0)
}

fn move_to(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, target_x: f32, why: &'static str) -> BotInput {

    if let Some(i) = net_walk(c, kz, target_x, why) { return i; }
    let p = &c.now.me;
    let dx = target_x - p.pos_x;
    let fwd = toward(c);
    let s = c.stage;
    let near_edge = (target_x - s.edge_left).abs() < 14.0 || (s.edge_right - target_x).abs() < 14.0;
    if kz.ctx == Some(ICtx::Step) {
        if dx * fwd > 4.0 && !near_edge { return cd_move(c, kz, plan, dx.abs(), why); }
        return cd_ride(c, kz, false);
    }
    if dx * fwd > 4.0 {
        let need = dx.abs();
        let room = if fwd > 0.0 { s.edge_right - p.pos_x } else { p.pos_x - s.edge_left };

        let zin = (in_his_zone(c, kz, 10.0) || in_his_dash_zone(c, kz)) && !why.starts_with("défense") && !why.contains("sous son");
        if zin && kz.ctx != Some(ICtx::Step) && !is_running(p) && !near_edge && room >= 22.0 && kz.ctx.is_some() {
            if c.now.distance_x() < 16.0 { return st(0.0, -1.0); }
            if let Some(i) = cd_feint(c, kz, plan, EarlyKind::Crouch, "petit pas : CDC (à sa portée : pas de dash)") { return i; }
            return st(0.0, -1.0);
        }

        if is_running(p) && p.facing == fwd && !near_edge && !zin { if let Some(i) = wave_reentry(c, kz, plan, need) { return i; } }

        if is_running(p) { return st(0.0, -1.0); }

        if near_edge || room < 22.0 { return st(dx.signum() * if need > 15.0 { 0.9 } else { 0.6 }, 0.0); }

        if kz.ctx.is_none() { return if p.grounded { st(0.0, -1.0) } else { n() }; }

        if need < 9.0 {

            if let Some(i) = cd_feint(c, kz, plan, EarlyKind::Crouch, "petit pas : CDC") { return i; }
            return n();
        }
        return cd_move(c, kz, plan, need, why);
    }
    if dx * fwd < -4.0 { return back_move(c, kz, plan, dx.abs()); }
    n()
}

fn opp_pred(c: &Ctx, k: u32) -> (f32, f32, bool) {
    let o = &c.now.opponent;
    if o.grounded { return (o.pos_x + o.speed_x * k as f32, o.pos_y, true); }
    let g = c.body.gravity.max(0.04);
    let fs = c.body.fall_speed.max(1.0);
    let floor = c.world().floor_at(o.pos_x, o.pos_y).unwrap_or(f32::MIN);
    let (mut x, mut y, mut vy) = (o.pos_x, o.pos_y, o.speed_y);
    for _ in 0..k {
        x += o.speed_x;
        vy = (vy - g).max(-fs);
        y += vy;
        if vy < 0.0 && y <= floor { return (x, floor, true); }
    }
    (x, y, false)
}

fn opp_land_in(c: &Ctx) -> Option<u32> {
    if c.now.opponent.grounded { return Some(0); }
    (1..=40u32).find(|k| opp_pred(c, *k).2)
}

fn read_cand(c: &Ctx, kz: &KzBrain, only: &[K], stuck: u32, max_wait: u32) -> Option<KCand> { read_cand_d(c, kz, only, stuck, max_wait, 1) }

fn read_cand_d(c: &Ctx, kz: &KzBrain, only: &[K], stuck: u32, max_wait: u32, depth: u32) -> Option<KCand> {

    if c.now.frame_count < kz.read_cooldown { return None; }
    let o = &c.now.opponent;
    let free = o.lag_left == 0 && !o.in_hitstun() && !o.frozen && !o.is_held();
    let cands: Vec<KCand> = if depth <= 1 { read_cands(c, kz, only, stuck, max_wait) } else {
        let mut os = opp_now(c, kz);
        os.actionable_in = os.actionable_in.max(stuck);
        os.in_move = true;
        let b = kbot(c, kz);
        let w = c.world();
        let mut v = Vec::new();
        for id in only {
            let one = [*id];
            let Some(cand) = with_know(kz, None, |k| plan::best_root(&b, &os, &w, &Know { root_max_wait: max_wait, ..*k }, depth, &[], Some(&one[..]))) else { continue };
            if read_ok(c, &cand, max_wait) { v.push(cand); }
        }
        v
    };
    let mut top: Option<(KCand, f32)> = None;
    for cand in cands {
        let killish = cand.kills || cand.value >= plan::LIKELY_KILL_VALUE - 60.0;
        let score = if free && killish && cand.hit_frame > 10 { 45.0 - cand.hit_frame as f32 } else { cand.value };
        if top.as_ref().map_or(true, |(_, sc)| score > *sc) { top = Some((cand, score)); }
    }
    top.map(|(cand, _)| cand)
}

fn read_ok(c: &Ctx, cand: &KCand, max_wait: u32) -> bool {
    if cand.value <= 0.0 || cand.wait > max_wait { return false; }

    if matches!(cand.mv, K::Grab | K::Gates) && !cand.kills && c.now.opponent.percent >= 80.0 { return false; }

    if cand.mv == K::Du && !cand.kills { return false; }

    if cand.mv == K::HeavensDoor {
        let me = &c.now.me;
        let room = if cand.facing > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
        if !cand.kills || room < 35.0 { return false; }
    }
    true
}

fn read_cands(c: &Ctx, kz: &KzBrain, only: &[K], stuck: u32, max_wait: u32) -> Vec<KCand> {
    if c.now.frame_count < kz.read_cooldown { return Vec::new(); }
    let mut os = opp_now(c, kz);
    os.actionable_in = os.actionable_in.max(stuck);
    os.in_move = true;
    let b = kbot(c, kz);
    let w = c.world();
    let found = with_know(kz, Some(only), |k| plan::best_each(&b, &os, &w, &Know { root_max_wait: max_wait, ..*k }, only));
    let mut out: Vec<KCand> = Vec::with_capacity(found.len());
    for id in only {
        let Some(cand) = found.iter().find(|x| x.mv == *id).copied() else { continue };
        if read_ok(c, &cand, max_wait) && !out.iter().any(|x| x.mv == cand.mv) { out.push(cand); }
    }
    out
}

pub const FERPS_SHORT: f32 = 10.0;
pub fn ferps_spot(c: &Ctx, kz: &KzBrain, travel: f32) -> Option<(f32, &'static str)> {
    let o = &c.now.opponent;
    let w = c.world();
    let plats: Vec<(f32, f32, f32)> = w.plats[..w.n_plats.min(4)].iter().copied().filter(|p| p.0 > 3.0).collect();
    if plats.is_empty() { return None; }
    let on_plat = |x: f32, y: f32| plats.iter().copied().find(|p| (y - p.0).abs() < 3.0 && x >= p.1 - 2.0 && x <= p.2 + 2.0);
    let (lx, plat, why) = if o.grounded {
        let p = on_plat(o.pos_x, o.pos_y)?;
        (o.pos_x, p, "il est posé")
    } else {
        let (on, x, py, _) = ferps_cross(c, kz, &combo_state(c, kz), &w, &plats);
        if !on { return None; }
        let corr = kz.ferps_xerr.iter().find(|r| r.0 == c.stage.id && r.2 >= 3).map_or(0.0, |r| r.1.clamp(-8.0, 8.0));
        let xc = x + corr;
        let p = plats.iter().copied().find(|p| (p.0 - py).abs() < 1.0 && xc >= p.1 - 4.0 && xc <= p.2 + 4.0)?;
        (xc, p, "là où il se pose")
    };
    let (_, x0, x1) = plat;
    if x1 - x0 < 8.0 { return Some(((x0 + x1) / 2.0, why)); }
    Some(((lx - travel * FERPS_SHORT).clamp(x0 + 3.0, x1 - 3.0), why))
}

pub const FERPS_PAST: f32 = 9.5;

pub fn ferps_dash_frames(gap: f32) -> u32 { (((gap + FERPS_PAST - 13.0) / 1.2).round() as i32).clamp(1, 6) as u32 }

pub fn ferps_demo_plan(c: &Ctx, contact: u64, fwd: f32) -> Option<(Plan, u32)> { ferps_demo_plan_at(c, contact, fwd, false) }

pub fn ferps_demo_plan_at(c: &Ctx, contact: u64, fwd: f32, early: bool) -> Option<(Plan, u32)> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    if !me.grounded { return None; }
    let w = c.world();
    let mut best: Option<(f32, f32, f32)> = None;

    let st = c.stage;

    let lead_f = (contact + 48).saturating_sub(c.now.frame_count) as f32;
    let moving: Vec<(f32, f32, f32)> = st.platforms[..st.n_platforms.min(6)].iter()
        .map(|p| (p.y - st.plat_dy, p.x0 + p.vx * lead_f, p.x1 + p.vx * lead_f)).collect();
    let mut plats: Vec<(f32, f32, f32)> = if moving.is_empty() { w.plats[..w.n_plats.min(4)].to_vec() } else { moving };
    plats.extend(w.plats[..w.n_plats.min(4)].iter().copied());
    let _ = &w;
    for &(py, x0, x1) in &plats {
        if py < me.pos_y + 8.0 || py > me.pos_y + 45.0 { continue; }

        if o.pos_x < x0 - 30.0 || o.pos_x > x1 + 30.0 { continue; }
        if best.map_or(true, |b| py < b.0) { best = Some((py, x0, x1)); }
    }
    let (py, px0, px1) = best?;

    let stand = py - me.pos_y;

    let need = me.pos_x.clamp(px0 + 3.0, px1 - 3.0) - me.pos_x;

    if need.abs() > 28.0 { return None; }

    let rest_raw = (need.abs() / 0.85).ceil() as u32;
    let drift = if need.abs() < 1.0 { BotInput::neutral() } else { BotInput::stick(need.signum() * fwd.signum(), 0.0) };

    const CUM: [f32; 13] = [1.6, 3.0, 4.4, 5.6, 6.7, 7.7, 8.6, 9.4, 10.1, 10.7, 11.2, 11.6, 11.9];
    let j = (1..12usize).find(|&j| CUM[j + 1] + 20.2 >= stand + 0.6)? as u32;

    let j = (j as i32 + crate::brain::kz::FERPS_J_SHIFT.load(std::sync::atomic::Ordering::Relaxed)).clamp(1, 11) as u32;
    let rest = rest_raw.saturating_sub(6 + j).min(29);
    let n = BotInput::neutral();
    let dash_f = ferps_dash_frames((o.pos_x - me.pos_x).abs());
    let sched: Vec<(u32, u32, BotInput)> = vec![

        (22, 6 - dash_f, n),
        (28 - dash_f, dash_f, BotInput::stick(1.0, 0.0)),
        (28, 2, BotInput { jump: true, ..BotInput::stick(-1.0, 0.0) }),
        (30, 4, BotInput { jump: true, ..n }),
        (34, 2 + j, drift),
        (36 + j, 2, BotInput { jump: true, ..drift }),
        (38 + j, 2, drift),
        (40 + j, 3, BotInput { attack: true, ..n }),
        (43 + j, rest, drift),
        (43 + j + rest, 30 - rest, n),
    ];

    let rel = c.now.frame_count.saturating_sub(contact) as u32;

    let held = (o.stick_x * o.stick_x + o.stick_y * o.stick_y).sqrt() > 0.3;

    let _ = held;

    let lx = (crate::input::LAT_NOW.load(std::sync::atomic::Ordering::Relaxed).max(1) - 1).min(6);
    let wait_di = if early { 0 } else { 6u32.saturating_sub(lx) };
    let shift = rel.saturating_sub(27).max(wait_di);
    if shift > 8 { return None; }

    let mut steps = Vec::new();
    let mut cur = rel;
    for (st, len, i) in sched {
        if len == 0 { continue; }
        let (st, end) = if shift > 0 { (st + shift, st + shift + len) } else { (st, st + len) };
        if end <= cur { continue; }
        if st > cur { steps.push(Step::Hold(st - cur, n)); cur = st; }
        steps.push(Step::Hold(end - cur, i));
        cur = end;
    }
    Some((Plan::seq(steps, fwd, true), j))
}

pub fn ferps_di_check(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> bool {
    let frame = c.now.frame_count;
    cover_resolve(c, kz);

    if kz.ferps_land.is_some() && !c.now.me.grounded && c.now.me.speed_y < 0.0 && !kz.dgf_buffer {
        if let Plan::Running { steps, index, .. } = &*plan {
            let nair_done = !steps.iter().skip(*index).any(|st| matches!(st, Step::Hold(_, b) if b.attack));
            let (me, o) = (&c.now.me, &c.now.opponent);
            let teching = [*FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_DOWN_STAND,
                           *FIGHTER_STATUS_KIND_DOWN_STAND_FB, *FIGHTER_STATUS_KIND_DOWN, *FIGHTER_STATUS_KIND_DOWN_WAIT].contains(&o.status) || o.is_lying();
            let teching = teching && o.grounded && o.pos_y > 8.0;
            let plat_below = c.world().plats[..c.world().n_plats.min(4)].iter().any(|p| me.pos_y - p.0 > 0.0 && me.pos_y - p.0 < 14.0 && me.pos_x >= p.1 - 2.0 && me.pos_x <= p.2 + 2.0);
            if nair_done && teching && plat_below {
                let end_x = roll_end_x(c, kz).unwrap_or(o.pos_x);
                let in_place = [*FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_DOWN_STAND, *FIGHTER_STATUS_KIND_DOWN,
                                *FIGHTER_STATUS_KIND_DOWN_WAIT].contains(&o.status) || o.is_lying();
                let away = !in_place && (end_x - me.pos_x).abs() > (o.pos_x - me.pos_x).abs();
                if in_place || away {
                    let pick = cover_pick(kz, if in_place { 0 } else { 1 }, o.percent, (end_x - me.pos_x).abs());
                    if COVER_MV[pick] == K::Dgf {
                        kz.dgf_buffer = true;
                        crate::log!("[kazuyabot] f{} Ferps : il {} sur la plateforme : DGF bufferisé pendant la descente du nair (bas tenu, relevé + A à l'atterrissage)", frame, if in_place { "tech sur place" } else { "roll" });
                        *plan = Plan::seq(vec![Step::Hold(40, BotInput::stick(0.0, -1.0))], me.facing, true);
                    }
                }
            }
        }
    }
    if c.now.me.grounded && kz.ferps_land.is_none() { kz.dgf_buffer = false; if frame > kz.nair_hit_at + 45 { kz.ferps_ff = false; } }

    if let Some(ct) = kz.ferps_land {
        let me = &c.now.me;

        let over_plat = c.world().plats[..c.world().n_plats.min(4)].iter().any(|p| me.pos_y > p.0 + 0.5 && me.pos_y - p.0 < 14.0 && me.pos_x >= p.1 + 1.0 && me.pos_x <= p.2 - 1.0);
        let nair_hit = kz.nair_hit_at > ct && frame > kz.nair_hit_at + 1;
        if !me.grounded && !kz.ferps_ff && !kz.dgf_buffer && (nair_hit || over_plat) && me.speed_y < 0.3 {
            if let Plan::Running { steps, index, .. } = &*plan {
                if !steps.iter().skip(*index).any(|st| matches!(st, Step::Hold(_, b) if b.attack)) {
                    kz.ferps_ff = true;
                    crate::log!("[kazuyabot] f{} Ferps : {} : fastfall jusqu'à la plateforme", frame, if nair_hit { "le nair l'a touché" } else { "je redescends au-dessus de la plateforme" });
                    *plan = Plan::seq(vec![Step::Hold(2, BotInput::neutral()), Step::Hold(40, BotInput::stick(0.0, -1.0))], me.facing, true);
                }
            }
        }
    }

    if kz.ferps_land.is_none() || c.now.me.grounded { kz.ferps_nair_wait = 0; }

    let aimed = false;
    if kz.ferps_land.is_some() && !c.now.me.grounded {
        if let Plan::Running { steps, index, facing: pf, .. } = &mut *plan {
            let i = *index;
            let nair_at = (i..steps.len()).find(|&k| matches!(&steps[k], Step::Hold(_, b) if b.attack));
            if let Some(k) = nair_at.filter(|&k| k >= i) {
                let (me, o) = (&c.now.me, &c.now.opponent);
                let w = c.world();
                let travel = if *pf < 0.0 { -1.0 } else { 1.0 };
                if let Some((tx, why)) = ferps_spot(c, kz, travel) {

                    let until: u32 = (i..k).map(|q| phases::step_len(&steps[q])).sum::<u32>();
                    let t_land = until as f32 + 20.0;
                    let err = tx - (me.pos_x + me.speed_x * t_land);
                    let want = if err.abs() < 1.5 { 0.0 } else { (err / 4.0).clamp(-1.0, 1.0) };
                    let rel = want * travel;
                    let sx = BotInput::stick(rel, 0.0).stick_x;

                    for q in i..steps.len() { if let Step::Hold(_, b) = &mut steps[q] { if !b.attack { b.stick_x = sx; } } }
                    if kz.ferps_aim_logged != kz.last_hit_at {
                        kz.ferps_aim_logged = kz.last_hit_at;
                        crate::log!("[kazuyabot] f{} Ferps : je vise x{:.0} sur la plateforme ({}) ; lui à x{:.0} ; nair au temps de ta démo, pas sur lui", c.now.frame_count, tx, why, o.pos_x);
                    }
                    let _ = &w;
                }
            }
        }
    }
    if !aimed && kz.ferps_land.is_some() && !c.now.me.grounded && kz.ferps_nair_wait < 12 {
        if let Plan::Running { steps, index, left, .. } = &mut *plan {
            let i = *index;
            let next_is_nair = *left <= 1 && i + 1 < steps.len() && matches!(&steps[i], Step::Hold(_, b) if !b.attack)
                && matches!(&steps[i + 1], Step::Hold(_, b) if b.attack);
            if next_is_nair {
                let (me, o) = (&c.now.me, &c.now.opponent);
                let lat = 1.0 + kz.lat_extra() as f32;
                let touch = (8..=16).any(|t| {
                    let t = t as f32 + lat;
                    let my = me.pos_y + me.speed_y * t - 0.055 * t * t;
                    let mx = me.pos_x + me.speed_x * t;
                    let oy = o.pos_y + o.speed_y * t - if o.grounded { 0.0 } else { 0.05 * t * t };
                    let oy = if o.grounded { o.pos_y } else { oy.max(c.world().plats[..c.world().n_plats.min(4)].iter().map(|p| p.0).filter(|&py| py <= o.pos_y + 0.5).fold(f32::MIN, f32::max)) };
                    let ox = o.pos_x + if o.grounded { 0.0 } else { o.speed_x * t };
                    let dy = oy - my;

                    let front = (ox - mx) * me.facing;
                    front > -1.0 && front < 17.0 && dy > -12.0 && dy < 18.0
                });
                if touch {
                    *left += 1;
                    kz.ferps_nair_wait += 1;
                    if kz.ferps_nair_wait == 1 { crate::log!("[kazuyabot] f{} Ferps : le nair le toucherait (lui {:+.0},{:+.0}) : nair retardé jusqu'à ce qu'il ne le touche plus", frame, o.pos_x - me.pos_x, o.pos_y - me.pos_y); }
                } else if kz.ferps_nair_wait > 0 {
                    crate::log!("[kazuyabot] f{} Ferps : nair après {} frame(s) d'attente (ne le touche plus)", frame, kz.ferps_nair_wait);
                    kz.ferps_nair_wait = 12;
                }
            }
        }
    }

    if let Some(ct) = kz.ferps_land {
        let rel = frame.saturating_sub(ct) as u32;
        if rel > 120 || !matches!(plan, Plan::Running { .. }) { kz.ferps_land = None; }

        else if rel > 48 && c.now.me.grounded && {
            let st = c.now.me.status;
            let landing = [*FIGHTER_STATUS_KIND_LANDING, *FIGHTER_STATUS_KIND_LANDING_LIGHT, *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR].contains(&st);
            let leaving = [*FIGHTER_STATUS_KIND_JUMP_SQUAT, *FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_TURN_DASH, *FIGHTER_STATUS_KIND_TURN, *FIGHTER_STATUS_KIND_TURN_RUN].contains(&st);
            landing || (!leaving && rel > 62 + kz.lat_extra())
        } {
            kz.ferps_land = None;
            *plan = Plan::Idle;
            crate::log!("[kazuyabot] f{} Ferps : posé (y{:.0}) : la suite (couverture de son tech) prend la main", frame, c.now.me.pos_y);
            return true;
        }
    }

    if kz.ferps_land.is_some() && c.now.me.grounded && kz.ferps_hold < 6 {
        let (me, o) = (&c.now.me, &c.now.opponent);
        let readable = !o.frozen && !o.grounded && (o.speed_x.abs() > 0.01 || o.speed_y.abs() > 0.01);
        if readable {
            if let Plan::Running { steps, index, left, .. } = &mut *plan {
                let i = *index;
                let before_rar = *left <= 1 && i + 1 < steps.len()
                    && matches!(&steps[i], Step::Hold(_, b) if !b.jump && b.stick_x != 0)
                    && matches!(&steps[i + 1], Step::Hold(_, b) if b.jump);
                if before_rar {
                    let fwd = if o.pos_x >= me.pos_x { 1.0 } else { -1.0 };
                    let w = c.world();
                    let (path, _) = crate::brain::planner::opp_path(&combo_state(c, kz), &w);
                    let ox_c = if path.is_empty() { o.pos_x } else { path[26.min(path.len() - 1)].0 };

                    let spot = ferps_spot(c, kz, fwd).map_or(ox_c - fwd * FERPS_SHORT, |x| x.0);
                    let remaining = (spot - me.pos_x) * fwd;
                    if remaining > 20.0 {
                        *left += 1;
                        kz.ferps_hold = kz.ferps_hold.saturating_add(1);
                        if kz.ferps_hold == 1 || kz.last_reason != Some("ferps : dash prolongé") {
                            kz.last_reason = Some("ferps : dash prolongé");
                            crate::log!("[kazuyabot] f{} Ferps : il sera à x{:.0} au nair, la place du nair est à {:.0} de Kazuya : dash prolongé", frame, ox_c, remaining);
                        }
                    }
                }
            }
        }
    }
    let mut give_up: Option<u32> = None;
    if let (Some((ct, _)), Plan::Running { steps, index, left, .. }) = (kz.ferps_run, &mut *plan) {
        let o = &c.now.opponent;
        let unknown = o.frozen || (!o.grounded && o.speed_x.abs() < 0.01 && o.speed_y.abs() < 0.01);
        let rel = frame.saturating_sub(ct) as u32;
        let i = *index;
        let before_rar = c.now.me.grounded && *left <= 1 && i + 1 < steps.len()
            && matches!(&steps[i], Step::Hold(_, b) if !b.jump)
            && matches!(&steps[i + 1], Step::Hold(_, b) if b.jump);

        if unknown && before_rar && !kz.ferps_early {
            if rel <= 46 { *left += 1; kz.ferps_hold = kz.ferps_hold.saturating_add(1); return false; }
            give_up = Some(rel);
        }
    }
    if let Some(rel) = give_up {
        crate::log!("[kazuyabot] f{} Ferps ABANDONNÉE avant le saut : toujours figé à +{} (trajectoire illisible) : combo normal, pas de demi-tour", frame, rel);
        kz.ferps_run = None; kz.ferps_land = None; kz.ferps_hold = 0;
        *plan = Plan::Idle;
        return true;
    }
    let Some((ct, j)) = kz.ferps_run else { return false };
    let rel = frame.saturating_sub(ct) as u32;
    if rel > 35 + j + kz.ferps_hold || !matches!(plan, Plan::Running { .. }) { kz.ferps_run = None; kz.ferps_hold = 0; return false; }
    let o = &c.now.opponent;

    if o.frozen || rel < 33 || (!o.grounded && o.speed_x.abs() < 0.01 && o.speed_y.abs() < 0.01) { return false; }
    let os = combo_state(c, kz);
    let w = c.world();

    let me_y = c.now.me.pos_y;
    let plats: Vec<(f32, f32, f32)> = w.plats[..w.n_plats.min(4)].iter().copied().filter(|p| p.0 > me_y + 8.0 && p.0 - me_y <= 45.0).collect();
    let (on_plat, px, py, why) = ferps_cross(c, kz, &os, &w, &plats);
    if py > 0.0 { kz.ferps_pred = Some((frame, px, py)); }
    crate::log!("[kazuyabot] f{} Ferps : vérification sur sa vraie trajectoire : {}", frame, why);
    kz.ferps_run = None;
    kz.ferps_hold = 0;
    let vx = o.speed_x * if o.pos_x >= c.now.me.pos_x { 1.0 } else { -1.0 };
    if on_plat { crate::log!("[kazuyabot] f{} Ferps : sa trajectoire (vitesse {:+.2} vers l'extérieur) le pose bien sur la plateforme : je continue", frame, vx); return false; }
    kz.ferps_land = None;

    if c.now.me.grounded && c.now.me.status != *FIGHTER_STATUS_KIND_JUMP_SQUAT {
        crate::log!("[kazuyabot] f{} Ferps ABANDONNÉE avant le saut (pas de demi-tour) : sa trajectoire (vitesse {:+.2} vers l'extérieur) ne le pose pas sur la plateforme : combo normal", frame, vx);
        kz.no_foot_until = frame + 90;
        *plan = Plan::Idle;
    } else {
        crate::log!("[kazuyabot] f{} Ferps ABANDONNÉE (déjà en saut) : il ne va pas sur la plateforme : suite en l'air (nair, pas de footstool)", frame);
        kz.no_foot_until = frame + 90;
        let mut st = Vec::new();

        if rel < 34 { st.push(Step::Hold(34 - rel, BotInput { jump: true, ..BotInput::neutral() })); }
        st.push(Step::Hold(36u32.saturating_sub(rel.max(34)).max(1), BotInput::neutral()));
        *plan = Plan::seq(st, c.now.me.facing, true);
    }
    true
}

pub fn jab_reset_followup(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let t = kz.jab_reset?;
    let frame = c.now.frame_count;
    if frame > t + 45 || c.now.me.in_hitstun() { kz.jab_reset = None; return None; }
    if kz.last_hit_mv != Some(K::CrouchJab) || kz.last_hit_at < t { return None; }
    let o = &c.now.opponent;
    if let Some(i) = try_now(c, kz, plan, &[K::Ewgf], o.lag_left.max(o.hitstun_left as u32).max(8), 6, "tech raté > crouch jab > EWGF instant") {
        kz.jab_reset = None;
        return Some(i);
    }
    None
}

pub(crate) fn roll_x_at(c: &Ctx, kz: &KzBrain, dt: f32) -> Option<f32> {
    const F: [f32; 11] = [0.0, 0.047, 0.122, 0.211, 0.347, 0.494, 0.656, 0.811, 0.925, 0.983, 1.0];
    let o = &c.now.opponent;
    let xe = roll_end_x(c, kz)?;
    let total = (o.motion_frame + o.lag_left as f32).max(1.0);
    let f = |u: f32| { let v = u.clamp(0.0, 1.0) * 10.0; let i = (v as usize).min(9); F[i] + (F[i + 1] - F[i]) * (v - i as f32) };
    let (f0, f1) = (f(o.motion_frame / total), f((o.motion_frame + dt) / total));
    if f0 >= 0.999 { return Some(xe); }
    Some(o.pos_x + (xe - o.pos_x) * ((f1 - f0) / (1.0 - f0)).clamp(0.0, 1.0))
}

fn roll_end_x(c: &Ctx, kz: &KzBrain) -> Option<f32> {
    let o = &c.now.opponent;

    if o.status == *FIGHTER_STATUS_KIND_CLIFF_ESCAPE {
        let d = if kz.ledge_roll_d > 5.0 { kz.ledge_roll_d } else { 38.0 };
        let (el, er) = (c.stage.edge_left, c.stage.edge_right);
        return Some(if (o.pos_x - el).abs() < (o.pos_x - er).abs() { el + d } else { er - d });
    }
    let ground_roll = [*FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B].contains(&o.status);
    if !ground_roll && ![*FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_DOWN_STAND_FB].contains(&o.status) { return None; }

    let x0 = match kz.tech_track { Some((m, x0, _)) if m == o.motion => x0, _ => o.pos_x };
    let moved = o.pos_x - x0;
    let dir = if o.speed_x.abs() > 0.05 { o.speed_x.signum() } else if moved.abs() > 0.5 { moved.signum() }
              else if o.status == *FIGHTER_STATUS_KIND_ESCAPE_F { o.facing } else if o.status == *FIGHTER_STATUS_KIND_ESCAPE_B { -o.facing }
              else { return Some(o.pos_x) };
    let total = kz.tech_dx.iter().find(|e| e.0 == o.motion).map_or(if ground_roll { 28.0 } else { 30.0 }, |e| e.1.abs());
    let x = o.pos_x + dir * (total - moved.abs()).max(0.0);
    let w = c.world();
    Some(if w.floor_at(x, o.pos_y + 1.0).is_some() { x } else { o.pos_x })
}

const COVER_MV: [K; 4] = [K::Dgf, K::DevilFist, K::CrouchJab, K::Utilt1];

pub const DOWN_GETUP: f32 = 25.0;
const COVER_PRIOR: [(f32, f32); 4] = [(3.0, 4.0), (2.0, 4.0), (2.0, 5.0), (2.0, 5.0)];
fn cover_pick(kz: &KzBrain, kind: u8, pct: f32, dist: f32) -> usize {
    let bk = (pct / 20.0).clamp(0.0, 7.0) as u8;
    let total: u32 = kz.cover.iter().filter(|r| r.1 == kind && r.2 == bk).map(|r| r.4).sum();
    let mut best = (1usize, f32::MIN);
    for (i, mv) in COVER_MV.iter().enumerate() {
        let m = data::get(*mv);
        let reach = if *mv == K::DevilFist { 60.0 } else { m.reach.x1 + m.dx + 3.0 };
        if dist > reach { continue; }
        let (ok, n) = kz.cover.iter().find(|r| r.0 == i as u8 && r.1 == kind && r.2 == bk).map_or((0, 0), |r| (r.3, r.4));
        let rate = (ok as f32 + COVER_PRIOR[i].0) / (n as f32 + COVER_PRIOR[i].1);
        let explore = 0.25 * (((total + 1) as f32).ln() / (n as f32 + 1.0)).sqrt();

        let _ = explore;
        let explore = if *mv == K::Dgf { 10.0 } else { 0.0 };
        if rate + explore > best.1 { best = (i, rate + explore); }
    }
    best.0
}
pub fn cover_resolve(c: &Ctx, kz: &mut KzBrain) {
    let Some((i, kind, bk, at)) = kz.cover_pending else { return };
    let frame = c.now.frame_count;

    let o = &c.now.opponent;
    let in_option = [*FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_DOWN_STAND,
                     *FIGHTER_STATUS_KIND_DOWN_STAND_FB, *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK, *FIGHTER_STATUS_KIND_DOWN,
                     *FIGHTER_STATUS_KIND_DOWN_WAIT].contains(&o.status) || o.is_lying();
    let hit_now = kz.last_hit_at > at && kz.last_hit_mv == Some(COVER_MV[i as usize]);
    if !hit_now && (o.in_shield || (!in_option && !o.in_hitstun() && !o.frozen && !o.in_hitlag)) && !kz.cover_free {
        kz.cover_free = true;
        crate::log!("[kazuyabot] f{} couverture du tech : il est LIBRE avant le contact ({}) : pas true, compté raté", frame, if o.in_shield { "bouclier" } else { "actionnable" });
    }
    let hit = hit_now && !kz.cover_free;
    if !hit_now && !kz.cover_free && frame < at + 45 { return; }
    kz.cover_pending = None;
    kz.cover_free = false;
    let row = match kz.cover.iter_mut().find(|r| r.0 == i && r.1 == kind && r.2 == bk) { Some(r) => r, None => { kz.cover.push((i, kind, bk, 0, 0)); kz.cover.last_mut().unwrap() } };
    row.4 += 1; if hit { row.3 += 1; }
    const KN: [&str; 4] = ["sur place", "roll qui s'éloigne", "roll vers moi", "attaque de relevé"];
    crate::log!("[kazuyabot] f{} couverture du tech : {} sur {} à {}-{} % -> {} ({} / {})", frame, data::get(COVER_MV[i as usize]).name, KN[kind as usize % 4], bk as u32 * 20, bk as u32 * 20 + 19, if hit { "TOUCHÉ" } else { "raté" }, row.3, row.4);
    kz.save();
}

pub(crate) fn tech_cover(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    if !me.grounded || (o.pos_y - me.pos_y).abs() > 4.0 { return None; }
    let lying = o.is_lying() || [*FIGHTER_STATUS_KIND_DOWN_WAIT, *FIGHTER_STATUS_KIND_DOWN].contains(&o.status);
    let tech = [*FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_DOWN_STAND,
                *FIGHTER_STATUS_KIND_DOWN_STAND_FB, *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK].contains(&o.status);
    if !tech && !lying { return None; }
    let landing = [*FIGHTER_STATUS_KIND_LANDING, *FIGHTER_STATUS_KIND_LANDING_LIGHT, *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR].contains(&me.status);

    let free = busy(me) == 0 && (!landing || me.can_act);

    let down_left = if lying { o.lag_left.min((DOWN_GETUP - o.motion_frame).max(1.0) as u32) } else { o.lag_left };
    let end_x = roll_end_x(c, kz).unwrap_or(o.pos_x);
    let frame = c.now.frame_count;

    let coin = (frame.wrapping_mul(2654435761) >> 13) & 1 == 0;
    let cj_rate = kz.sits.rate_now("crouch jab").unwrap_or(0.5);
    let wait_rate = kz.sits.rate_now("tech raté : j'attends son relevé").unwrap_or(0.5);
    let do_cj = if (cj_rate - wait_rate).abs() > 0.2 { cj_rate > wait_rate } else { coin };
    if lying && !o.invuln && free && (o.pos_x - me.pos_x).abs() <= 10.0 && !do_cj && me.pos_y <= 8.0 && down_left > 16 && kz.jab_reset.map_or(true, |f| frame > f + 120) {
        if kz.last_reason != Some("tech raté : j'attends son relevé") {
            kz.last_reason = Some("tech raté : j'attends son relevé");
            kz.sits.note("tech raté : j'attends son relevé");
            crate::log!("[kazuyabot] f{} tech raté : mixup, j'attends son option de relevé pour la punir (pas de crouch jab cette fois)", frame);
        }
    }

    if lying && !o.invuln && (free || busy(me) <= 4) && (o.pos_x - me.pos_x).abs() <= 17.0 {
        let lx = kz.lat_extra();
        let in_time = |x: &KCand| x.hit_frame + lx + 2 <= down_left;
        if let Some(cand) = read_cand(c, kz, &[K::Dgf], down_left.max(2), 6).filter(|x| in_time(x)) {
            let i = launch(c, kz, plan, &cand, "tech raté : DGF instant", Some(down_left));
            kz.macro_next = Some((K::Dgf, K::DBtilt, frame));
            return Some(i);
        }
        if free && (do_cj || me.pos_y > 8.0 || down_left <= 16) {
            if let Some(cand) = read_cand(c, kz, &[K::CrouchJab, K::DFtilt1], down_left.max(2), 3).filter(|x| in_time(x)) {
                let why = format!("tech raté : {} avant son relevé (il se relève dans {} f), puis EWGF", data::get(cand.mv).name, down_left);
                kz.jab_reset = Some(frame);
                return Some(launch(c, kz, plan, &cand, &why, Some(down_left)));
            }
        }
    }
    if lying { return if me.pos_y > 8.0 { Some(n()) } else { None }; }
    if me.pos_y > 8.0 {

        let rolling = roll_end_x(c, kz).is_some();

        if rolling && (end_x - o.pos_x).abs() < 0.5 && o.motion_frame < 4.0 { return Some(n()); }
        let away = rolling && (end_x - me.pos_x).abs() > (o.pos_x - me.pos_x).abs();
        let in_place = [*FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_DOWN_STAND].contains(&o.status);
        if (in_place || away) && o.status != *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK {
            let b = kbot(c, kz);
            let ctx = b.ctx.unwrap_or(ICtx::Stand);
            let kind: u8 = if in_place { 0 } else { 1 };
            let pick = cover_pick(kz, kind, o.percent, (end_x - me.pos_x).abs());
            let cmv = COVER_MV[pick];
            let lead = lead_of(kz, cmv, ctx);
            let dir = if end_x >= me.pos_x { 1.0 } else { -1.0 };
            let df = data::get(cmv);

            let land_left = if landing { busy(me).min(8) } else { busy(me) };
            let getup_start = [*FIGHTER_STATUS_KIND_DOWN_STAND, *FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_DOWN_STAND_FB, *FIGHTER_STATUS_KIND_PASSIVE_FB].contains(&o.status) && o.motion_frame < 4.0;

            let inv_left = if o.invuln || getup_start {
                kz.invuln_end.iter().find(|x| x.0 == o.motion).map(|&(_, e)| e)
                    .or(invuln_end_default(o.status)).map_or(0, |e| (e - o.motion_frame).max(0.0).ceil() as u32)
            } else { 0 };
            let hit_at = lead + df.startup.saturating_sub(1);

            let wait = land_left.saturating_sub(4).max((inv_left + 1).saturating_sub(hit_at + kz.lat_extra()));
            let mut cand = KCand { ap: Ap::Wait, dir, mv: cmv, facing: dir, wait, press: wait + lead, hit_frame: wait + lead + df.startup.saturating_sub(1),
                               value: 1.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
            let mut why = format!("après la Ferps : {} DIRECT (table de couverture), il {} (fin vers {:+.0}, bouton dans {} f, intangible encore {} f)", df.name, if in_place { "tech / se relève sur place" } else { "roll en s'éloignant" }, end_x - me.pos_x, wait, inv_left);

            let late = cand.hit_frame as i32 + kz.lat_extra() as i32 - (inv_left as i32 + 1);
            let e = data::get(K::Ewgf);
            if in_place && late >= 3 && (end_x - me.pos_x).abs() <= e.reach.x1 + kz.dx(K::Ewgf) + 2.0 && kz.cmd.reliability(K::Ewgf, ctx) > 0.5 && kz.cur_frame >= kz.ewgf_block_until {
                let el = lead_of(kz, K::Ewgf, ctx);
                let hit_e = el + e.startup.saturating_sub(1);
                let wait_e = land_left.saturating_sub(el).max((inv_left + 1).saturating_sub(hit_e + kz.lat_extra()));
                why = format!("après la Ferps : le {} arriverait {} f après la fin de son intangibilité (pas true) : EWGF calé sur la fin de son intangibilité ({} f), sûr sur bouclier", df.name, late, inv_left);
                cand = KCand { ap: Ap::Wait, dir, mv: K::Ewgf, facing: dir, wait: wait_e, press: wait_e + el, hit_frame: wait_e + hit_e,
                               value: 1.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
            }
            let cmv = cand.mv;
            let i = launch(c, kz, plan, &cand, &why, None);

            if cmv == COVER_MV[pick] { kz.cover_pending = Some((pick as u8, kind, (o.percent / 20.0).clamp(0.0, 7.0) as u8, frame)); kz.cover_free = false; }

            if matches!(cmv, K::DevilFist | K::Dgf) { kz.macro_next = Some((cmv, K::DBtilt, frame)); }
            return Some(i);
        }
        if !free { return Some(n()); }
        let mut os = opp_now(c, kz);
        os.x = end_x;
        os.actionable_in = os.actionable_in.max(60);
        let b = kbot(c, kz);
        let w = c.world();

        let only = [K::Dgf];
        let only2 = [K::DevilFist];
        let pick = with_know(kz, Some(&only[..]), |k| plan::best(&b, &os, &w, k, 1)).filter(|x| x.value > 0.0)
            .or_else(|| with_know(kz, Some(&only2[..]), |k| plan::best(&b, &os, &w, k, 1)).filter(|x| x.value > 0.0));
        if let Some(p) = pick {
            let why = format!("après la Ferps : {} vers là où il roll (vers moi)", data::get(p.mv).name);
            let i = launch(c, kz, plan, &p, &why, None);
            kz.macro_next = Some((p.mv, K::DBtilt, frame));
            return Some(i);
        }

        return Some(n());
    }
    if !free { return None; }

    let gap = if o.status == *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK { 16.0 } else { 9.0 };
    let side = if me.pos_x <= end_x { -1.0 } else { 1.0 };
    let target = (end_x + side * gap).clamp(c.stage.edge_left + 3.0, c.stage.edge_right - 3.0);
    if (target - me.pos_x).abs() > 4.0 {
        let why = if o.status == *FIGHTER_STATUS_KIND_PASSIVE_FB { "tech roll : je vais là où il se pose" }
                  else if o.status == *FIGHTER_STATUS_KIND_DOWN_STAND_FB { "roll de relevé : je vais là où il se pose" }
                  else if lying { "tech raté : je me place pour son relevé" } else { "tech sur place : je reste à portée" };
        return Some(move_to(c, kz, plan, target, why));
    }
    None
}

pub fn bench_try(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, only: &[K], why: &str) -> Option<BotInput> { try_now(c, kz, plan, only, 30, 12, why) }
fn try_now(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, only: &[K], stuck: u32, max_wait: u32, why: &str) -> Option<BotInput> {

    if kz.rage && only.contains(&K::Grab) && !only.contains(&K::RageDrive) {
        if let Some(rd) = read_cand(c, kz, &[K::RageDrive], stuck, max_wait) {
            if rd.kills { let w = format!("{} : rage drive à l'input (KILL)", why); return Some(launch(c, kz, plan, &rd, &w, Some(stuck))); }
        }
    }
    let best = read_cand(c, kz, only, stuck, max_wait)?;
    Some(launch(c, kz, plan, &best, why, Some(stuck)))
}

fn cj_inf_bonus(c: &Ctx, kz: &KzBrain, cand: &KCand, p_hit: f32) -> f32 {
    if cand.mv != K::CrouchJab || cand.kills || !kz.cdc.works_at(c.now.opponent.percent) { return 0.0; }

    let (me, o) = (&c.now.me, &c.now.opponent);
    let room = if o.pos_x >= me.pos_x { c.stage.edge_right - o.pos_x } else { o.pos_x - c.stage.edge_left };
    if !plan::loop_reaches_kill(o.percent, room) { return 0.0; }
    p_hit * (110.0 - cand.value.min(80.0)).max(0.0)
}

fn pick_engage(c: &Ctx, kz: &KzBrain, op: &OpponentModel, picks: &[K], stuck: u32, max_wait: u32) -> Option<(KCand, f32, f32, f32)> {
    let mut all: Vec<(KCand, f32, f32, f32)> = Vec::new();

    {
        static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let f = c.now.frame_count;
        let l = LAST.load(std::sync::atomic::Ordering::Relaxed);
        if f >= l + 180 || f < l {
            LAST.store(f, std::sync::atomic::Ordering::Relaxed);
            let d = (c.now.opponent.pos_x - c.now.me.pos_x).abs();
            const NAMES: [&str; 7] = ["aerial", "dash attack", "grab", "Power Wave / Burn Knuckle", "saut", "poke au sol", "attend"];
            let ip = op.init_probs(d);
            let mut v: Vec<(usize, f32)> = ip.iter().copied().enumerate().collect();
            v.sort_by(|a, b| b.1.total_cmp(&a.1));
            crate::log!("[kazuyabot] f{} lecture neutral : à {:.0} il lance {:.0} % du temps en 20 f ; surtout {} {:.0} %, {} {:.0} %, {} {:.0} % (portée de ses attaques {:.0})",
                        f, d, op.init_soon(d, 20.0) * 100.0, NAMES[v[0].0], v[0].1 * 100.0, NAMES[v[1].0], v[1].1 * 100.0, NAMES[v[2].0], v[2].1 * 100.0, op.attack_range);
        }
    }

    for cand in read_cands(c, kz, picks, stuck, max_wait) {

        if cand.mv == K::Gates && c.now.opponent.percent < 80.0 && !cand.kills { continue; }
        if cand.mv == K::HeavensDoor && !cand.kills { continue; }

        if cand.mv == K::CrouchJab && !cand.kills && c.now.opponent.percent >= 90.0 {
            let (me, o) = (&c.now.me, &c.now.opponent);
            let room = if o.pos_x >= me.pos_x { c.stage.edge_right - o.pos_x } else { o.pos_x - c.stage.edge_left };
            if room < 30.0 { continue; }
        }

        if matches!(cand.mv, K::Jab1 | K::Jab12) && !cand.kills && c.now.frame_count <= kz.last_hit_at + 60 && matches!(kz.last_hit_mv, Some(K::Nair | K::Ewgf)) { continue; }
        if cand.mv == K::Grab && !kz.rage && c.now.opponent.percent >= 80.0 && kz.cmd.reliability(K::Gates, ICtx::Stand) > 0.5 {
            let f = toward(c);
            let behind = if f > 0.0 { c.now.me.pos_x - c.stage.edge_left } else { c.stage.edge_right - c.now.me.pos_x };
            if behind < 50.0 { continue; }
        }
        let (ev, ph, ps) = engage_ev(c, op, &cand);

        if matches!(cand.mv, K::Grab | K::Gates) && !cand.kills && !c.now.opponent.in_shield && ps < 0.30 { continue; }

        let ev = match kz.sits.rate_now(data::get(cand.mv).name) { Some(r) => ev + (r - 0.5) * 6.0, None => ev };

        let laggy = matches!(cand.mv, K::Grab | K::Gates | K::DashAttack | K::Usmash | K::Fsmash | K::Dsmash | K::DevilFist | K::HeavensDoor | K::Dgf);
        let ev = if laggy && !cand.kills && !c.now.opponent.in_shield { ev - 4.0 * (1.0 - ph).max(0.3) } else { ev };

        use crate::brain::goals as gl;
        if gl::is(gl::WHIFF) && ph < 0.55 && !cand.kills { continue; }
        if gl::is(gl::EWGF) && matches!(cand.mv, K::Ewgf | K::Wgf) && ph < 0.6 { continue; }
        let ev = if (gl::is(gl::NEUTRAL) || gl::is(gl::HURT)) && laggy && !cand.kills { ev - 3.0 } else { ev };
        let combo_goal = gl::is(gl::COMBO) || gl::is(gl::COMBO2);
        let ev = if combo_goal && matches!(cand.mv, K::CrouchJab | K::Ewgf | K::DFtilt1) { ev + 1.5 }
                 else if combo_goal && matches!(cand.mv, K::Jab1 | K::Jab12 | K::Ftilt | K::FlashPunch | K::Dtilt) { ev - 1.0 } else { ev };
        if gl::is(gl::GRAB) && matches!(cand.mv, K::Grab | K::Gates) && ph < 0.55 && !cand.kills { continue; }
        let ev = if gl::is(gl::OPEN) && matches!(cand.mv, K::Ewgf | K::CrouchJab) { ev + 1.0 } else { ev };
        let ev = if gl::is(gl::KILLS) && cand.kills { ev + 3.0 } else { ev };

        let rep = kz.recent_engage.iter().rev().take(4).filter(|k| **k == cand.mv).count() as f32;

        let core = matches!(cand.mv, K::CrouchJab | K::Ewgf);

        let hard = kz.situ_hard("corps à corps") || kz.situ_hard("engage") || kz.situ_hard("approche");
        let mix = if hard { if rep > 0.0 { -1.2 * rep } else { 0.8 } }
                  else if core { 0.0 } else if rep > 0.0 { -0.6 * rep } else if kz.recent_engage.len() >= 3 { 0.3 } else { 0.0 };

        let inf = 0.0;

        let pct = c.now.opponent.percent;

        let opener = ph * reward_of(kz, cand.mv, pct, cand.kills);
        let model = ev + mix + inf + opener + cj_inf_bonus(c, kz, &cand, ph);

        let total = match kz.sits.gain_now(data::get(cand.mv).name) {
            Some((g, n)) if !cand.kills => { let n = n.min(20) as f32; (4.0 * model + n * g) / (4.0 + n) }
            _ => model,
        };

        let n_seen = kz.sits.gain_now(data::get(cand.mv).name).map_or(0, |x| x.1) as f32;
        let h = (c.now.frame_count.wrapping_mul(2654435761) ^ (cand.mv as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15)) >> 11;
        let noise = ((h % 2001) as f32 / 1000.0 - 1.0) * 5.0 / (1.0 + n_seen).sqrt();
        all.push((cand, total + if cand.kills { 0.0 } else { noise }, ph, ps));
    }
    all.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    #[cfg(test)]
    if std::env::var("KZDBG").is_ok() {
        for (cd, ev, ph, ps) in &all { println!("  DBG engage {:?} ap {:?} ctx {:?} wait {} hit {} value {:.1} gap {:.1} -> ev {:.1} ph {:.2} ps {:.2}", cd.mv, cd.ap, cd.ctx, cd.wait, cd.hit_frame, cd.value, cd.gap, ev, ph, ps); }
        for id in picks { if !all.iter().any(|a| a.0.mv == *id) { println!("  DBG engage {:?} : pas de candidat", id); } }
    }
    let mut best: Option<(KCand, f32, f32, f32)> = all.first().copied();
    for (i, e) in all.iter().enumerate() {
        if plan::over_budget() { break; }
        if i >= 3 && e.0.mv != K::Ewgf { continue; }
        if e.0.kills { continue; }
        let Some(deep) = read_cand_d(c, kz, &[e.0.mv], stuck, max_wait, 2) else { continue };
        let (ev, ph, ps) = engage_ev(c, op, &deep);
        let ev = ev + cj_inf_bonus(c, kz, &deep, ph) + ph * reward_of(kz, deep.mv, c.now.opponent.percent, deep.kills);
        if best.as_ref().map_or(true, |b| ev > b.1) { best = Some((deep, ev, ph, ps)); }
    }
    best
}

pub fn reward_of(kz: &KzBrain, mv: K, pct: f32, kills: bool) -> f32 {
    if kills { return 60.0; }
    let prior = reward_prior(kz, mv, pct);

    match kz.rew_measured(mv, pct) {
        Some((m, n)) => { let n = n.min(40) as f32; (prior * 20.0 + m * n) / (20.0 + n) }
        None => prior,
    }
}

pub(crate) fn gates_pays(kz: &KzBrain, pct: f32) -> bool {
    reward_of(kz, K::Gates, pct, false) > reward_of(kz, K::Grab, pct, false) + 3.0
}

fn reward_prior(kz: &KzBrain, mv: K, pct: f32) -> f32 {
    match mv {

        K::Ewgf | K::Wgf => 60.0,

        K::CrouchJab => if kz.cdc.works_at(pct) && pct < plan::LOOP_KILL_PCT { 60.0 } else if pct < 60.0 { 55.0 } else { 8.0 },

        K::Grab => [44.0, 17.0, 19.0, 19.0][KzBrain::rew_band(pct) as usize],

        K::Gates => 26.0,
        K::DFtilt1 | K::Utilt1 => 25.0,
        K::Nair => if pct <= 20.0 { 25.0 } else { 6.0 },
        K::Dgf | K::DevilFist => 35.0,
        K::Dtilt => 10.0,
        K::Jab1 | K::Jab12 | K::FlashPunch | K::Ftilt => 2.0,
        _ => 4.0,
    }
}

pub fn engage_ev(c: &Ctx, op: &OpponentModel, cand: &KCand) -> (f32, f32, f32) {
    let m = data::get(cand.mv);
    let ap = op.vs_approach.probabilities();
    let pr = |i: usize| ap.get(i).copied().unwrap_or(0.0);
    let t = cand.hit_frame as f32;

    let q = ((t - 10.0) / 20.0).clamp(0.0, 0.8);

    let r = q + (1.0 - q) * 0.3;

    let shielding_now = c.now.opponent.in_shield && c.now.opponent.grounded;
    let p_shield = if shielding_now { 0.85_f32.max(q * pr(0)) } else { q * pr(0) + (1.0 - q) * 0.4 * pr(0) };
    let p_jump = r * pr(1);
    let p_attack = pr(2) * 0.6;
    let p_dodge = r * (pr(3) + pr(4));
    let p_retreat = r * pr(5);
    let p_hit = (1.0 - p_shield - p_jump - p_attack - p_dodge - p_retreat).max(0.05);

    let p = &c.now.me;
    let back_to_ledge = {
        let back = -toward(c);
        let to_edge = if back < 0.0 { p.pos_x - c.stage.edge_left } else { c.stage.edge_right - p.pos_x };
        to_edge < 25.0
    };
    let endlag = m.faf.saturating_sub(m.startup) as f32;

    let sp = if m.reach.x1 > 1.0 { (cand.gap / (m.reach.x1 + 5.0)).clamp(0.0, 1.2) } else { 0.5 };
    let spaced = sp > 0.75;

    let danger = 1.0 + (p.percent / 120.0).min(1.0);
    let whiff = ((endlag / 2.5).clamp(3.0, 25.0) * if spaced { 0.7 } else { 1.0 } + if back_to_ledge { 4.0 } else { 0.0 }) * danger;

    let value = if cand.kills { 120.0 } else if cand.value >= 700.0 { 110.0 } else if cand.value >= plan::LIKELY_KILL_VALUE - 60.0 { 85.0 } else { cand.value.min(80.0) };
    let grabby = matches!(cand.mv, K::Grab | K::HeavensDoor | K::RageDrive | K::Gates);

    let on_shield = if matches!(cand.mv, K::Ewgf | K::Wgf) { if spaced { c.mu.kazuyamishima.ewgf_block_adv } else { c.mu.kazuyamishima.ewgf_block_adv.min(-11) } } else { m.on_shield };
    let shield_cost = if grabby { -value }
        else if on_shield >= 0 { -2.0 }
        else if (-on_shield) as u32 > c.mu.fastest_oos_frame { ((if spaced { 5.0 } else { 12.0 }) + 0.5 * ((-on_shield) as f32 - c.mu.fastest_oos_frame as f32) + if back_to_ledge { 4.0 } else { 0.0 }) * danger }
        else { 3.0 };

    let armor_wins = cand.mv == K::HeavensDoor && light_pokes(c) >= 0.5;
    let wins_trade = armor_wins || (!grabby && ((m.intangible.0 <= 2 && m.intangible.1 + 1 >= m.startup) || m.startup <= 6));
    let trade_cost = if wins_trade { -value * 0.8 } else { 10.0 * danger };

    let ewgf_bonus = if cand.mv == K::Ewgf { 4.0 } else { 0.0 };
    let ev = p_hit * value - p_shield * shield_cost - (p_jump + p_dodge) * whiff - p_retreat * whiff * 0.4 - p_attack * trade_cost
        + 2.0 * (sp.min(1.0) - 0.5) + ewgf_bonus;

    let o = &c.now.opponent;
    let dist = (o.pos_x - p.pos_x).abs();
    let p_start = op.init_soon(dist, t);
    let ip = op.init_probs(dist);
    let reach = m.reach.x1 + m.dx;
    let outranges = !grabby && reach + 2.0 >= op.attack_range.max(12.0) && sp > 0.6;
    let anti_air = matches!(cand.mv, K::Utilt1 | K::Utilt12 | K::Ewgf | K::Usmash | K::Uair | K::Nair | K::Dgf);
    let lose = trade_cost.max(6.0);
    let v_aerial = if anti_air && !grabby { value * 0.8 } else if wins_trade { value * 0.6 } else { -lose };
    let v_dash = if wins_trade || outranges { value * 0.8 } else { -lose };
    let v_grab = if grabby { -lose * 0.5 } else { value * 0.9 };
    let v_proj = if grabby { -6.0 } else if dist > reach + 10.0 { -6.0 } else { value * 0.5 };
    let v_jump = -whiff * 0.8;
    let v_poke = if wins_trade || outranges { value * 0.7 } else { -lose };
    let v_camp = ev;
    let vals = [v_aerial, v_dash, v_grab, v_proj, v_jump, v_poke, v_camp];
    let ev_init: f32 = ip.iter().zip(vals.iter()).map(|(p, v)| p * v).sum();
    let ev = (1.0 - p_start) * ev + p_start * ev_init;
    (ev, p_hit, p_shield)
}

fn light_pokes(c: &Ctx) -> f32 {
    let fast: Vec<_> = c.opp_moves.iter().filter(|m| m.first > 0 && m.first <= 15 && m.hit.damage > 0.5).collect();
    if fast.is_empty() { return 0.5; }
    fast.iter().filter(|m| m.hit.damage * crate::brain::physics::ONE_V_ONE_DAMAGE <= data::HD_ARMOR_DAMAGE).count() as f32 / fast.len() as f32
}

fn air_reaction(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, plan: &mut Plan) -> Option<BotInput> {
    let (p, o) = (&c.now.me, &c.now.opponent);
    if !p.grounded || o.grounded || o.in_hitstun() || o.frozen || o.is_held() { return None; }
    let above = o.pos_y - p.pos_y;
    if above <= 2.0 { return None; }
    let (px, py, _) = opp_pred(c, 9);
    let dxp = (px - p.pos_x).abs();
    let dyp = py - p.pos_y;

    let after_dthrow = kz.dthrow_at > 0 && c.now.frame_count <= kz.dthrow_at + 120 && o.percent > 15.0;
    if after_dthrow && o.status != *FIGHTER_STATUS_KIND_ESCAPE_AIR && !attacking(o.status)
        && (o.status == *FIGHTER_STATUS_KIND_JUMP_AERIAL || o.speed_y > 0.3) && busy(p) == 0 {
        let b = kbot(c, kz);
        let w = c.world();
        let os = opp_now(c, kz);
        let only = [K::Uair];
        if let Some(cand) = with_know(kz, Some(&only[..]), |k| plan::best(&b, &os, &w, k, 1)).filter(|x| x.mv == K::Uair && x.value > 0.0) {
            kz.dthrow_at = 0;
            return Some(launch(c, kz, plan, &cand, "après le down throw : il saute -> up air", None));
        }
    }
    if o.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR {
        return airdodge_landing(c, kz, plan);
    }

    if o.lag_left > 0 && attacking(o.status) && dxp < 16.0 && dyp < 26.0 && o.speed_y <= 0.5 {
        kz.shield_said_at = c.now.frame_count;
        return Some(react(c, kz, plan, "bouclier : il descend sur nous avec un coup", vec![Step::Hold(3, BotInput { shield: true, ..n() })]));
    }
    if o.lag_left == 0 && dxp < 20.0 && dyp < 34.0 {

        let cross = {
            let fwd = toward(c);
            let (hx, _, _) = opp_pred(c, 11 + kz.lat_extra());
            (hx - (p.pos_x + fwd * kz.dx(K::Ewgf))) * fwd < 6.0
        };
        if airdodge_wait(c, kz, op).is_none() && !cross {

            if let Some(i) = try_now(c, kz, plan, &[K::Ewgf], 14, 3, "anti-air : EWGF") { return Some(i); }
        }
    }
    if o.lag_left == 0 {
        if let Some(t) = opp_land_in(c) {
            let (lx, _, _) = opp_pred(c, t);

            let more = kz.lat_extra();

            let swinging = net_rules(kz) && net_lands_swinging(kz);
            if t <= 14 + more && (lx - p.pos_x).abs() < 26.0 && above < 30.0 + more as f32 * 2.5 && !swinging {

                if o.percent < 45.0 {
                    if let Some(i) = try_now(c, kz, plan, &[K::CrouchJab], t + 3, t + 2, "punition d'atterrissage : crouch jab (infini)") { return Some(i); }
                }
                if let Some(i) = try_now(c, kz, plan, &[K::Ewgf, K::RageDrive, K::CrouchJab, K::DFtilt1, K::Utilt1, K::Jab1, K::Jab12], t + 3, t + 2, "punition d'atterrissage") { return Some(i); }
            }
        }
    }

    if let Some(pa) = airdodge_wait(c, kz, op) {
        if let Some(t) = opp_land_in(c) {
            let (lx, _, _) = opp_pred(c, t);
            let side = if p.pos_x >= lx { 1.0 } else { -1.0 };
            let target = (lx + side * 10.0).clamp(c.stage.edge_left + 10.0, c.stage.edge_right - 10.0);
            static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let (f, l) = (c.now.frame_count, LAST.load(std::sync::atomic::Ordering::Relaxed));
            if f >= l + 90 || f < l {
                LAST.store(f, std::sync::atomic::Ordering::Relaxed);
                crate::log!("[kazuyabot] f{} avantage : il retombe avec son airdodge (il s'en sert {:.0} % du temps ici) : pas d'anti-air dans le vide, je me place à 10 de son atterrissage et je punis son option", f, pa * 100.0);
            }
            if t > 6 && (target - p.pos_x).abs() > 5.0 && (lx - p.pos_x).abs() < 70.0 {
                return Some(move_to(c, kz, plan, target, "avantage : j'attends son airdodge, placé pour punir son atterrissage"));
            }
        }
    }
    if o.lag_left == 0 && above > 15.0 && o.speed_y < 0.3 {
        if let Some(t) = opp_land_in(c) {
            let (lx, _, _) = opp_pred(c, t);
            let side = if p.pos_x >= lx { 1.0 } else { -1.0 };
            let bell = (t as f32 * 0.9).min(45.0);
            let lp = op.landing.probabilities();
            let known = op.landing.samples >= 4;
            let k = if known { (0..5).max_by(|a, b| lp[*a].total_cmp(&lp[*b])).unwrap_or(4) } else { 9 };
            let away = (lx - p.pos_x).signum();
            let (tx, why) = match k {
                1 if lp[1] >= 0.35 => (lx + side * (bell + 8.0).max(18.0), "avantage : il atterrit souvent en aerial : hors de sa cloche, je punis l'atterrissage"),
                0 if lp[0] >= 0.35 => (lx + side * 8.0, "avantage : il atterrit souvent en airdodge : sur son point d'atterrissage (son lag)"),
                3 if lp[3] >= 0.35 => (lx + away * bell * 0.7 - away * 14.0, "avantage : il dérive souvent loin : je vais là où il atterrit"),
                2 if lp[2] >= 0.35 => (lx + side * 12.0, "avantage : il fastfall souvent : près de son atterrissage"),
                _ => (lx + side * 18.0, "avantage : sous son atterrissage"),
            };
            let target = tx.clamp(c.stage.edge_left + 10.0, c.stage.edge_right - 10.0);
            if t > 6 && (target - p.pos_x).abs() > 6.0 && (lx - p.pos_x).abs() < 70.0 {
                return Some(move_to(c, kz, plan, target, why));
            }
        }
    }
    None
}

fn airdodge_wait(c: &Ctx, kz: &KzBrain, op: &OpponentModel) -> Option<f32> {
    let o = &c.now.opponent;
    if c.opp_airdodge_used || o.grounded || o.lag_left > 0 || o.in_hitstun() || attacking(o.status) { return None; }
    if o.status == *FIGHTER_STATUS_KIND_JUMP_SQUAT || o.speed_y > 0.5 { return None; }
    let land = op.landing.probabilities().first().copied().unwrap_or(0.0);
    let esc = o.is_tumbling() || c.now.frame_count <= kz.last_hit_at + 75;

    let off_ledge = c.now.frame_count <= kz.last_ledge_seen + 70;
    let pa = if esc { op.escape.probabilities().iter().take(4).sum::<f32>().max(land) } else if off_ledge { land.max(0.3) } else { land };

    (pa >= if esc || off_ledge { 0.25 } else { 0.40 }).then_some(pa)
}

pub(crate) const AD_LAND: u32 = 10;

const LANDING_PUNISH: [K; 13] = [K::Ewgf, K::Dgf, K::DashAttack, K::Ftilt, K::DFtilt1, K::DFtilt12, K::Jab1, K::Grab, K::RageDrive, K::Usmash, K::Fsmash, K::Dsmash, K::Du];

fn airdodge_landing(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {

    if let Some(cm) = kz.commit { if matches!(plan, Plan::Running { .. }) && c.now.frame_count <= cm.started + 40 { if let Some(i) = phases::run_plan(plan, c.f) { return Some(i); } } }
    let (p, o) = (&c.now.me, &c.now.opponent);
    if !p.grounded || o.grounded || o.speed_y > 0.0 { return None; }
    let t = opp_land_in(c)?;
    if t > 40 { return None; }
    let (lx, ly, _) = opp_pred(c, t);
    if (ly - p.pos_y).abs() > 6.0 || c.stage.offstage(lx, ly + 1.0) { return None; }
    let stuck = t + AD_LAND;

    let mut os = opp_now(c, kz);
    os.actionable_in = os.actionable_in.max(stuck);
    os.in_move = true;
    os.lands_untechable = true;
    let b = kbot(c, kz);
    let w = c.world();
    let mut top: Option<KCand> = None;

    let after_throw = kz.combo_hist.iter().any(|k| matches!(k, K::Grab) || data::get(*k).name.contains("throw") || data::get(*k).name == "lancer")
        || c.now.frame_count <= kz.last_hit_at + 150;

    let after_dthrow = kz.dthrow_at > 0 && c.now.frame_count <= kz.dthrow_at + 120 && o.percent > 15.0;
    let list: Vec<K> = if after_dthrow { [K::Dgf, K::DevilFist].iter().copied().chain(LANDING_PUNISH.iter().copied()).collect() } else { LANDING_PUNISH.to_vec() };
    for id in list {
        if id == K::Grab && after_throw { continue; }
        let one = [id];
        let Some(cand) = with_know(kz, Some(&one[..]), |k| plan::best(&b, &os, &w, k, 1)) else { continue };
        if cand.value <= 0.0 { continue; }

        if cand.hit_frame < t || cand.hit_frame + 1 >= stuck { continue; }

        if cand.mv == K::Ewgf && (cand.hit_frame as u64) < t as u64 + 2 + kz.lat_extra() as u64 { continue; }

        if o.in_hitstun() || o.is_tumbling() { continue; }

        let dgf_bonus = |k: K| if after_dthrow && matches!(k, K::Dgf | K::DevilFist) { 40.0 } else if after_throw && k == K::Dgf { 20.0 } else if k == K::Ewgf { 25.0 } else { 0.0 };
        let better = top.as_ref().map_or(true, |b| (cand.kills && !b.kills) || (cand.kills == b.kills && cand.value + dgf_bonus(cand.mv) > b.value + dgf_bonus(b.mv)));
        if better { top = Some(cand); }
    }

    if let Some(cand) = top.filter(|x| x.wait <= 3 || t <= 10) {
        return Some(launch(c, kz, plan, &cand, if after_throw { "après le lancer : sa tech / son atterrissage couvert (pas de regrab)" } else { "punition de son airdodge (atterrissage)" }, Some(stuck)));
    }
    if top.is_some() && (lx - p.pos_x).abs() <= ewgf_range(kz) * 0.9 { return Some(n()); }

    let side = if p.pos_x >= lx { 1.0 } else { -1.0 };
    let target = (lx + side * ewgf_range(kz) * 0.6).clamp(c.stage.edge_left + 8.0, c.stage.edge_right - 8.0);
    if t > 4 && (lx - p.pos_x).abs() > ewgf_range(kz) * 0.9 && (lx - p.pos_x).abs() < 70.0 {
        return Some(move_to(c, kz, plan, target, "son airdodge : je vais à son atterrissage"));
    }

    let crouch_ok = kz.cmd.reliability(K::Ewgf, ICtx::Crouch) >= 0.9;
    Some(if kz.ctx == Some(ICtx::Step) || !crouch_ok { n() } else { st(0.0, -1.0) })
}

pub(crate) fn ewgf_hit_on_ground(kz: &KzBrain) -> bool { kz.last_hit_oy <= 3.0 }

pub(crate) const EWGF_CJ_MAX_Y: [f32; 3] = [34.3, 36.2, 37.3];

pub(crate) const EWGF_FALL_AY: f32 = -0.052;

pub(crate) fn ewgf_fall_height(y: f32, vy: f32, nf: f32) -> f32 { y + vy * nf + EWGF_FALL_AY * nf * (nf + 1.0) / 2.0 }

fn ewgf_cj(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, os: &OppState) -> Option<BotInput> {
    let (p, o) = (&c.now.me, &c.now.opponent);
    if !p.grounded || p.in_hitstun() || busy(p) > 0 || kz.commit.is_some() || ferps_window(c, kz) { return None; }
    let w = c.world();
    let (path, land) = crate::brain::planner::opp_path(os, &w);
    let free = os.actionable_in.clamp(1, (crate::brain::planner::HORIZON - 1) as u32);
    let k = land.map_or(free, |l| l.clamp(1, free));
    let (fx, _) = path[(k - 1) as usize];
    let gap = (fx - p.pos_x).abs();
    let frame = c.now.frame_count;
    let fwd = if fx >= p.pos_x { 1.0 } else { -1.0 };

    let room = if fwd > 0.0 { c.stage.edge_right - fx } else { fx - c.stage.edge_left };
    if room < 20.0 { return None; }
    let back_room = if fwd > 0.0 { p.pos_x - c.stage.edge_left } else { c.stage.edge_right - p.pos_x };
    let at_ledge = back_room <= 16.0;

    let lx = kz.lat_extra() as u64;
    let phys_hit: Option<u64> = if kz.last_hit_mv == Some(K::Ewgf) && kz.last_hit_at > 0 && os.actionable_in >= 2 {

        Some((frame + lx + os.actionable_in as u64).saturating_sub(3))
    } else { None };
    if let Some(t_hit) = phys_hit {

        if kz.cj_high_at > kz.last_hit_at { return None; }

        let d = frame.saturating_sub(kz.hs_start) as usize;
        if (4..=6).contains(&d) && o.pos_y - p.pos_y > EWGF_CJ_MAX_Y[d - 4] {
            kz.cj_high_at = frame;
            crate::log!("[kazuyabot] f{} EWGF > crouch jab à {:.0} % : à la frame {} de son vol il est à {:.1} (limite {:.1}) : il sera trop haut à la fin de son hitstun : pas true, le nair de la route", frame, o.percent, d, o.pos_y - p.pos_y, EWGF_CJ_MAX_Y[d - 4]);
            return None;
        }
        let st7 = data::get(K::CrouchJab).startup as u64;
        let press_at = t_hit.saturating_sub(st7.saturating_sub(1) + lx);
        if frame <= press_at + 1 {
            let left = press_at.saturating_sub(frame) as u32;

            let k_hit = (t_hit.saturating_sub(frame + lx) as usize).clamp(1, crate::brain::planner::HORIZON - 1);
            let (hx, _) = path[k_hit - 1];
            let gap_hit = (hx - p.pos_x).abs();
            let nf = t_hit.saturating_sub(frame) as f32;
            let steady = o.speed_y < 0.0 && kz.opp_ay < -0.02 && kz.opp_ay > -0.09;

            let ay = EWGF_FALL_AY;
            let up = ewgf_fall_height(o.pos_y, o.speed_y, nf) - p.pos_y;
            let top = data::get(K::CrouchJab).reach.y1;

            if (left <= 3 && up > top + 1.0) || (left > 3 && steady && up > top + 2.0) {
                kz.cj_high_at = frame;
                if kz.last_reason != Some("EWGF > crouch jab : trop haut à la fin de son hitstun") {
                    kz.last_reason = Some("EWGF > crouch jab : trop haut à la fin de son hitstun");
                    crate::log!("[kazuyabot] f{} EWGF > crouch jab à {:.0} % : il sera encore à {:.0} au-dessus 2 frames avant la fin de son hitstun ({} f après l'EWGF) : pas true ici, une autre suite", frame, o.percent, up, (t_hit + 1).saturating_sub(kz.last_hit_at));
                }
                return None;
            }
            let dir = if hx >= p.pos_x { 1.0 } else { -1.0 };
            let far = if at_ledge { 15.5 } else { 12.5 };

            if gap_hit > far && left >= 14 && p.facing * dir > 0.0 && kz.ctx.is_some() && kz.ctx != Some(ICtx::Step) {
                if let Some(i) = cd_feint(c, kz, plan, EarlyKind::Crouch, "EWGF > crouch jab : un pas vers lui") {
                    crate::log!("[kazuyabot] f{} EWGF > crouch jab à {:.0} % : il sera à {:.0} de Kazuya : un pas vers lui (crouch dash annulé accroupi), bouton dans {} f", frame, o.percent, gap_hit, left);
                    return Some(i);
                }
            }

            if left <= 3 && (p.status == *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO || (p.facing * dir < 0.0 && gap_hit > 1.5)) {
                if kz.last_reason != Some("EWGF > crouch jab : demi-tour accroupi en cours") {
                    kz.last_reason = Some("EWGF > crouch jab : demi-tour accroupi en cours");
                    crate::log!("[kazuyabot] f{} EWGF > crouch jab à {:.0} % : il est passé de l'autre côté, demi-tour accroupi en cours : le bouton part dès que Kazuya lui fait face", frame, o.percent);
                }
                return Some(st(0.0, -1.0));
            }
            if left <= 3 {
                if gap_hit > 17.5 {
                    crate::log!("[kazuyabot] f{} EWGF > crouch jab à {:.0} % : il sera à {:.0} (hors de portée) : pas de crouch jab dans le vide", frame, o.percent, gap_hit);
                    return None;
                }
                let cand = KCand { ap: Ap::Wait, dir, mv: K::CrouchJab, facing: dir, wait: left, press: left, hit_frame: left + st7 as u32 - 1,
                                   value: 1.0, kills: false, ctx: ICtx::Crouch, aux: 0, land: 0, ff: 0, end: 0, gap: gap_hit, pred: None };
                let why = format!("combo : EWGF > crouch jab calé sur son hitstun (contact {} f après l'EWGF, 2 frames avant qu'il soit libre ; il sera à {:.0} de Kazuya, {:.0} au-dessus)", (t_hit + 1).saturating_sub(kz.last_hit_at), gap_hit, up);
                return Some(launch(c, kz, plan, &cand, &why, None));
            }

            if kz.last_reason != Some("EWGF > crouch jab : accroupi, j'attends la fin de son hitstun") {
                kz.last_reason = Some("EWGF > crouch jab : accroupi, j'attends la fin de son hitstun");
                crate::log!("[kazuyabot] f{} EWGF > crouch jab à {:.0} % : en place (il sera à {:.0} de Kazuya, {:.0} au-dessus) : accroupi, bouton dans {} f (contact 2 frames avant la fin de son hitstun)", frame, o.percent, gap_hit, up, left);
            }
            return Some(st(0.0, -1.0));
        }

        return None;
    }

    let only = [K::CrouchJab];
    let hist = kz.combo_hist.clone();
    let b = kbot(c, kz);
    let cj = with_know(kz, Some(&only[..]), |kn| plan::best_from(&b, os, &w, kn, 1, &hist)).filter(|e| e.value > 0.0 && e.mv == K::CrouchJab);
    if let Some(e) = cj {
        if e.gap <= 14.5 || free < 20 {
            let why = format!("combo : EWGF > crouch jab (il retombe à {:.0}, écart au contact {:.0}){}", gap, e.gap, di_note(c, kz));
            return Some(launch(c, kz, plan, &e, &why, None));
        }
    }

    let far = if at_ledge { 15.5 } else { 12.5 };
    if gap > far && free >= 24 && p.facing * fwd > 0.0 && kz.ctx.is_some() && kz.ctx != Some(ICtx::Step) {
        if let Some(i) = cd_feint(c, kz, plan, EarlyKind::Crouch, "EWGF > crouch jab : un pas vers lui") {
            crate::log!("[kazuyabot] f{} EWGF > crouch jab à {:.0} % : il retombe à {:.0} de Kazuya : un pas vers lui (crouch dash annulé accroupi), libre dans {} f", frame, o.percent, gap, free);
            return Some(i);
        }
    }

    if kz.last_reason != Some("EWGF > crouch jab : accroupi, j'attends sa chute") {
        kz.last_reason = Some("EWGF > crouch jab : accroupi, j'attends sa chute");
        crate::log!("[kazuyabot] f{} EWGF > crouch jab à {:.0} % : en place (il retombe à {:.0} de Kazuya, libre dans {} f) : accroupi, le crouch jab part à 16 f du contact", frame, o.percent, gap, free);
    }
    Some(st(0.0, -1.0))
}

fn ledge_cj_route(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    if kz.bench_route || kz.in_bench || kz.commit.is_some() { return None; }
    if !me.grounded || me.status != *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2 { return None; }
    if !kz.fist_ok || me.jumps_left == 0 || !kz.combo_hist.contains(&K::Ewgf) { return None; }
    let fwd = me.facing.signum();
    let back_room = if fwd > 0.0 { me.pos_x - c.stage.edge_left } else { c.stage.edge_right - me.pos_x };
    let front = (o.pos_x - me.pos_x) * fwd;
    if back_room > 22.0 || front < 2.0 || front > 20.0 || !(o.in_hitstun() || o.in_hitlag) { return None; }
    let b = kbot(c, kz);
    if b.cj_reps == 0 || b.cj_reps >= 4 { return None; }
    let st7 = data::get(K::CrouchJab).startup;
    let cand = KCand { ap: Ap::Rep, dir: fwd, mv: K::CrouchJab, facing: fwd, wait: b.repeat_in, press: b.repeat_in, hit_frame: b.repeat_in + st7.saturating_sub(1),
                       value: 1.0, kills: false, ctx: ICtx::Crouch, aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
    let why = format!("dos au rebord ({:.0} derrière Kazuya) : crouch jab {} sur 4 (ta démo : le rebord le fait tomber, puis saut + side B)", back_room, b.cj_reps + 1);
    Some(launch(c, kz, plan, &cand, &why, None))
}

fn combo_nair_late(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let mut os = combo_state(c, kz);
    os.actionable_in = os.actionable_in.max(24);
    let b = kbot(c, kz);
    let w = c.world();
    let hist = kz.combo_hist.clone();
    let only = [K::Nair];
    let cand = with_know(kz, Some(&only[..]), |k| plan::best_where(&b, &os, &w, k, &hist, Some(&only[..]),
        &|x: &KCand| !matches!(x.ap, Ap::Idj | Ap::Djc | Ap::DoubleJump | Ap::ShortHop | Ap::JumpLate(..) | Ap::DashJump(_))))?;
    if cand.wait > 12 { return None; }
    Some(launch(c, kz, plan, &cand, "après l'EWGF : nair en descendant (le combo continue), pas de footstool", None))
}

fn chase(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (p, o) = (&c.now.me, &c.now.opponent);
    if !p.grounded || o.grounded || !o.in_hitstun() || o.frozen || o.is_held() || o.in_hitlag { return None; }
    if busy(p) > 0 || kz.commit.is_some() { return None; }

    if ferps_window(c, kz) { return Some(n()); }
    let os = combo_state(c, kz);
    let (path, land) = crate::brain::planner::opp_path(&os, &c.world());
    let free = os.actionable_in.clamp(1, (crate::brain::planner::HORIZON - 1) as u32);
    let k = land.map_or(free, |l| l.clamp(1, free));
    let (fx, _) = path[(k - 1) as usize];
    let side = if p.pos_x >= fx { 1.0 } else { -1.0 };
    let target = (fx + side * ewgf_range(kz) * 0.6).clamp(c.stage.edge_left + 8.0, c.stage.edge_right - 8.0);
    if (fx - p.pos_x).abs() > ewgf_range(kz) * 0.9 && (target - p.pos_x).abs() > 5.0 {
        return Some(move_to(c, kz, plan, target, "il est en hitstun : je le suis"));
    }

    if ferps_window(c, kz) { return Some(n()); }

    let crouch_ok = kz.cmd.reliability(K::Ewgf, ICtx::Crouch) >= 0.9;
    Some(if kz.ctx == Some(ICtx::Step) || !crouch_ok { n() } else { st(0.0, -1.0) })
}

pub fn lands_on_plat(c: &Ctx, s: &OppState, wd: &crate::brain::planner::World) -> Option<(f32, f32)> {
    let (path, land) = crate::brain::planner::opp_path(s, wd);
    if let Some(l) = land {
        let l = (l as usize).min(path.len() - 1);
        return (path[l].1 > 3.0).then_some(path[l]);
    }
    let n = path.len();
    if n < 2 { return None; }
    let plats: Vec<(f32, f32, f32)> = wd.plats[..wd.n_plats.min(4)].to_vec();

    for t in 1..n {
        let (x, y) = path[t];
        if y >= path[t - 1].1 { continue; }
        for &(py, x0, x1) in &plats {
            if py > 3.0 && y >= py - 1.0 && y - py < 15.0 && x >= x0 - 3.0 && x <= x1 + 3.0 { return Some((x, py)); }
        }
    }

    let (xe, ye) = path[n - 1];
    let vx = xe - path[n - 2].0;
    for &(py, x0, x1) in &plats {
        if py > 3.0 && ye > py {
            let fall = ((ye - py) / 1.6).max(1.0);
            let xl = xe + vx * fall;
            if xl >= x0 - 3.0 && xl <= x1 + 3.0 { return Some((xl, py)); }
        }
    }
    let _ = c;
    None
}

fn ledge_cj_fall(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if kz.combo_hist.last() != Some(&K::CrouchJab) || frame > kz.last_hit_at + 25 || me.grounded || me.in_hitstun() { return None; }
    if me.jumps_left == 0 || !kz.fist_ok || !(o.in_hitstun() || o.in_hitlag) || !o.grounded && o.pos_y > me.pos_y + 20.0 { return None; }
    let past = (me.pos_x - c.stage.edge_right).max(c.stage.edge_left - me.pos_x);
    if past < -2.0 || past > 14.0 || me.pos_y < -12.0 { return None; }
    let dir = (o.pos_x - me.pos_x).signum();
    if dir == 0.0 || (o.pos_x - me.pos_x).abs() > 35.0 { return None; }
    crate::log!("[kazuyabot] f{} crouch jabs au rebord : il glisse du bord -> saut instantané + side B vers lui (lui {:.0} %)", frame, o.percent);
    kz.commit = None;
    *plan = Plan::seq(vec![Step::Hold(1, BotInput { jump: true, ..n() }), Step::Hold(1, n()),
                           Step::Hold(2, BotInput { special: true, ..st(1.0, 0.0) }), Step::Hold(30, st(1.0, 0.0))], dir, true).allow_offstage();
    phases::run_plan(plan, c.f)
}

fn sits_tick(c: &Ctx, kz: &mut KzBrain) {
    use crate::brain::kz::sits::*;
    let (me, o) = (&c.now.me, &c.now.opponent);
    let s = c.stage;
    let frame = c.now.frame_count;
    let dx = (o.pos_x - me.pos_x).abs();
    let dy = o.pos_y - me.pos_y;
    let band = if dx < 20.0 { "collé" } else if dx < 50.0 { "mi-distance" } else { "loin" };
    let lvl = |y: f32| if y > 15.0 { "haut" } else if y < -15.0 { "bas" } else { "niveau du rebord" };
    let me_off = !me.grounded && s.offstage(me.pos_x, me.pos_y);
    let o_off = !o.grounded && s.offstage(o.pos_x, o.pos_y) && !o.at_ledge;
    let opp_near_edge = (o.pos_x - s.edge_left).abs().min((o.pos_x - s.edge_right).abs()) < 40.0;
    let terry = if o.in_shield { "Terry en bouclier" } else if o.status == *FIGHTER_STATUS_KIND_SPECIAL_N { "Terry en power wave" }
        else if !o.grounded && dy > 15.0 { "Terry au-dessus" } else if !o.grounded { "Terry saute" }
        else if o.lag_left > 0 { "Terry dans un coup" } else { "Terry au sol" };

    let cpu = crate::input::OPP_IS_CPU.load(std::sync::atomic::Ordering::Relaxed) == 1;
    let sit: Option<(u8, String)> = if me_off { Some((REC, format!("recovery {} / {}", lvl(me.pos_y), if opp_near_edge { "il garde le bord" } else { "bord libre" }))) }
        else if me.at_ledge { Some((REC, format!("moi au rebord / {}", if opp_near_edge { "il garde le bord" } else { "bord libre" }))) }
        else if o.at_ledge { Some((LEDGE, "ledgetrap".into())) }
        else if o_off { Some((EDGE, format!("edgeguard {} / {}", lvl(o.pos_y), if o.jumps_left > 0 { "saut gardé" } else { "plus de saut" }))) }
        else if !me.grounded && me.in_hitstun() { Some((JUGGLE, format!("juggle subi / {}", if dy < -10.0 { "Terry dessous" } else if dy > 10.0 { "Terry au-dessus" } else { "Terry à côté" }))) }
        else if me.in_shield { Some((SHIELD, format!("bouclier / {} / {}", band, terry))) }
        else if o.is_lying() || [*FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_DOWN_STAND,
                 *FIGHTER_STATUS_KIND_DOWN_STAND_FB, *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK, *FIGHTER_STATUS_KIND_DOWN_WAIT].contains(&o.status) {
            Some((TECHC, format!("tech chase / {}", cmd::status_name(o.status))))
        }
        else if me.grounded && !me.in_hitstun() && !o.in_hitstun() && !o.is_held() && !me.is_held() { Some((NEUTRAL, format!("neutral {} / {}", band, terry))) }
        else { None };

    if kz.sits.sit_now() == Some(LEDGE) && !o.at_ledge { kz.sits.refine(&cmd::status_name(o.status)); }
    let we_hit = kz.last_hit_at > kz.sits.hit_seen && kz.last_hit_at + 2 >= frame;
    if we_hit { kz.sits.hit_seen = kz.last_hit_at; }
    let opp_free_onstage = o.grounded && !s.offstage(o.pos_x, o.pos_y) && o.lag_left == 0 && !o.in_hitstun();
    let me_safe = (me.grounded && !me.in_hitstun()) || me.at_ledge;
    let dead = |p: &crate::game_state::FighterSnapshot| p.status == *FIGHTER_STATUS_KIND_DEAD;

    if dead(me) && !kz.sits.was_dead { let pct = kz.sits.last_pct; kz.sits.death(pct, frame); }
    kz.sits.was_dead = dead(me);

    let took = !dead(me) && me.percent > kz.sits.last_pct + 0.4;
    if !dead(me) { kz.sits.last_pct = me.percent; }
    let sit = sit.map(|(k, m)| (k, if cpu { format!("cpu : {}", m) } else { m }));

    let fine = format!("{}{} / {}", if o.percent < 40.0 { "% bas" } else if o.percent < 90.0 { "% moyen" } else { "% kill" },
                       if kz.rage { " / Rage" } else { "" },
                       if opp_cornered(c) { "il est coincé" } else if me_cornered(c) { "je suis coincé" } else { "centre" });
    kz.sits.gain_tick(frame, me.percent, o.percent, dead(me), dead(o), &fine);
    kz.sits.tick(sit, we_hit, took, dead(o), dead(me), opp_free_onstage, me_safe, frame);
}

fn jab12_followup(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if !matches!(kz.last_hit_mv, Some(K::Jab12) | Some(K::Jab1)) || frame > kz.last_hit_at + 30 || frame < kz.last_hit_at + 3 { return None; }
    if !me.grounded || me.in_hitstun() || busy_kz(c, kz) > 2 || kz.commit.is_some() || matches!(plan, Plan::Running { .. }) { return None; }
    if (o.pos_x - me.pos_x).abs() > 30.0 { return None; }
    let (picks, why): (&[K], &str) = if o.in_shield {
        if o.percent >= 80.0 { (&[K::Gates, K::Grab], "après le jab 1-2 : il bloque -> Gates of Hell") } else { (&[K::Grab], "après le jab 1-2 : il bloque -> grab") }
    } else if !o.grounded {
        (&[K::Ewgf, K::Usmash, K::Uair], "après le jab 1-2 : il saute -> EWGF / up smash / uair")
    } else if o.in_hitstun() {
        (&[K::Ewgf, K::CrouchJab], "après le jab 1-2 : encore en hitstun -> EWGF")
    } else {
        (&[K::Ewgf], "après le jab 1-2 : il attaque / bouge -> EWGF (invincible au démarrage)")
    };
    let r = try_now(c, kz, plan, picks, 14, 4, why);
    if r.is_some() { kz.sits.note(why); }
    r
}

fn wind_god_step(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (at, fwd, phase) = kz.slip?;
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if frame > at + 110 || me.in_hitstun() { kz.slip = None; return None; }

    if phase == 2 {
        if matches!(plan, Plan::Running { .. }) && !(me.grounded && me.pos_y < 6.0) {
            if let Some(i) = phases::run_plan(plan, c.f) { return Some(i); }
        }
        if me.grounded && me.pos_y < 6.0 {
            *plan = Plan::Idle;
            let hit = kz.last_hit_mv == Some(K::Nair) && kz.last_hit_at > at;

            crate::log!("[kazuyabot] f{} Wind God Step : posé {} f après le sature, nair {} : la suite du combo décide (lui {:.0} %)", frame, frame - at, if hit { "touché" } else { "pas touché" }, o.percent);
            if hit { kz.wgs_nair_at = frame; }
            kz.slip = None;
            return None;
        } else if !matches!(plan, Plan::Running { .. }) {

            return Some(st(0.0, -1.0));
        }
    }
    match phase {
        0 => {
            if let Some(i) = phases::run_plan(plan, c.f) { if matches!(plan, Plan::Running { .. }) { return Some(i); } }
            if !me.grounded {
                kz.slip = Some((at, fwd, 1));
                crate::log!("[kazuyabot] f{} Wind God Step : poussé hors de la plateforme ({} f après le sature) : bas-arrière", frame, frame - at);
                *plan = Plan::seq(vec![Step::Hold(2, st(-1.0, -1.0))], fwd, false).allow_offstage();
                return phases::run_plan(plan, c.f);
            }
            Some(n())
        }
        _ => {
            if let Some(i) = phases::run_plan(plan, c.f) { if matches!(plan, Plan::Running { .. }) { return Some(i); } }

            let nair_done = kz.last_hit_mv == Some(K::Nair) && kz.last_hit_at > at;
            if !me.grounded && !nair_done {
                if let Some(i) = try_now(c, kz, plan, &[K::Nair], 14, 6, "Wind God Step : nair en tombant (il tombe aussi)") { return Some(i); }

                let tx = o.pos_x - fwd * 8.0;
                let d = tx - me.pos_x;
                return Some(st(if d.abs() < 2.0 { 0.0 } else { d.signum() * if d.abs() > 8.0 { 1.0 } else { 0.5 } }, 0.0));
            }
            if me.grounded {

                let picks: &[K] = &[K::Ewgf, K::Dgf];
                if let Some(i) = try_now(c, kz, plan, picks, 14, 6, "Wind God Step : DGF / EWGF selon son %") {
                    kz.slip = None;
                    return Some(i);
                }
            }
            if me.grounded && !(o.in_hitstun() || o.is_lying() || o.lag_left > 0) { kz.slip = None; return None; }
            Some(st(0.0, 0.0))
        }
    }
}

fn second_nair_out(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if kz.combo_hist.last() != Some(&K::Nair) || kz.nair_hit_at == 0 || frame > kz.nair_hit_at + 35 { return None; }
    if kz.watch.map_or(false, |w| w.mv == K::Nair && w.hit_at > kz.nair_hit_at) { return None; }
    if !(o.in_hitstun() || o.frozen || o.in_hitlag) || o.in_hitlag { return None; }
    if !c.stage.offstage(o.pos_x, o.pos_y) || !kz.wings_ok || me.in_hitstun() || busy_kz(c, kz) > 0 { return None; }
    if (o.pos_x - me.pos_x).abs() > 45.0 { return None; }
    let b = kbot(c, kz);
    let os = combo_state(c, kz);
    let w = c.world();
    let only = [K::Nair];
    let cand = with_know(kz, Some(&only[..]), |k| plan::best(&b, &os, &w, k, 1)).filter(|x| x.mv == K::Nair && x.value > 0.0)?;
    let why = format!("2e nair hors de la scène (il est en hitstun dehors, lui {:.0} %) : je le suis, nair puis fastfall", o.percent);
    let i = launch(c, kz, plan, &cand, &why, None);
    *plan = std::mem::replace(plan, Plan::Idle).allow_offstage();
    Some(i)
}

pub fn ewgf_ferps_decision(c: &Ctx, kz: &KzBrain) -> Option<(bool, String)> {
    let w = kz.para_watch?;
    if w.release.is_some() || kz.last_hit_mv != Some(K::Ewgf) { return None; }
    let (me, o) = (&c.now.me, &c.now.opponent);
    if !me.grounded || !kz.ferps_ok_now() { return None; }
    let wd = c.world();
    let plats: Vec<(f32, f32, f32)> = wd.plats[..wd.n_plats.min(4)].iter().copied()
        .filter(|&(py, _, _)| py > 3.0 && py - me.pos_y >= 8.0 && py - me.pos_y <= 45.0).collect();
    if plats.is_empty() { return None; }
    let frame = c.now.frame_count;
    let elapsed = frame.saturating_sub(w.hit) as u32;
    let m = data::get(K::Ewgf);
    let mut hit = if w.grounded { m.hit_g } else { m.hit_a };
    hit.hs_mul = kz.calib.factor(K::Ewgf, w.grounded);
    let stale = kz.stale.factor(K::Ewgf);
    let rage = kz.rage;
    let dmg = hit.damage * crate::brain::physics::ONE_V_ONE_DAMAGE * stale * if rage { ks::RAGE_DAMAGE } else { 1.0 };
    let pre = (o.percent - dmg).max(0.0);
    let facing = w.facing.signum();
    let l0 = plan::launch(&hit, pre, &c.body, facing, w.grounded, 0.0, stale, rage);
    let own = ((dmg * 0.65 + 6.0) * 0.3) as u32;
    let (rel, _act) = kz.para_learned_at(kz.opp_pct_eff).unwrap_or(((l0.kb * 0.22 + 1.0).min(90.0) as u32, m.faf - m.startup + own));
    let rem = rel.saturating_sub(elapsed + 1);
    let lat = kz.lat_extra();
    let state = |di: f32| {
        let l = plan::launch(&hit, pre, &c.body, facing, w.grounded, di, stale, rage);
        let (rate, rate_t) = crate::brain::physics::speed_up(l.hitstun);
        let os = OppState { x: o.pos_x, y: o.pos_y, vx: l.vx, vy: l.vy, grounded: false, percent: o.percent,
                            actionable_in: rem + plan::actionable_after(&l), body: c.body, lands_untechable: false, in_move: false, lying: false, rate, rate_t, frozen: rem,
                            no_para: if o.invalid_para > 0 { o.invalid_para as u32 } else { crate::brain::planner::NO_PARA_FRAMES.saturating_sub(elapsed + 1) }, grav: 0.0, cap: 0.0 };
        advance_opp(os, &wd, lat)
    };
    let a = hit.angle.to_radians();
    let (ldx, ldy) = (a.cos() * facing, a.sin());
    let di = (facing * (ldx * o.stick_y - ldy * o.stick_x)).clamp(-1.0, 1.0);
    let held = (o.stick_x * o.stick_x + o.stick_y * o.stick_y).sqrt() > 0.3;

    let _ = (di, held);
    let dis: Vec<f32> = vec![-0.6, 0.0, 0.6];
    let judge = |s: &OppState| -> (bool, String) { let r = ferps_cross(c, kz, s, &wd, &plats); (r.0, r.3) };
    let _unused = |s: &OppState| -> (bool, String) {
        let (path, _land) = crate::brain::planner::opp_path(s, &wd);
        let free_t = s.actionable_in as usize;
        let peak = path.iter().map(|p| p.1).fold(f32::MIN, f32::max);
        let mut best: Option<(bool, String)> = None;
        for &(py, x0, x1) in &plats {
            if peak < py + 1.0 { continue; }

            let cross = (1..path.len()).find(|&t| path[t].1 < path[t - 1].1 && path[t - 1].1 >= py && path[t].1 <= py + 0.5);
            let (t, x) = match cross {
                Some(t) => (t, path[t].0),
                None => {
                    let n = path.len();
                    let (xe, ye) = path[n - 1];
                    if ye < py { continue; }
                    let vx = xe - path[n - 2].0;
                    let fall = ((ye - py) / 1.6).max(1.0);
                    (n + fall as usize, xe + vx * fall)
                }
            };
            let drift = if t > free_t { ((t - free_t) as f32).min(12.0) } else { 0.0 };
            let margin = 3.0 + drift;
            let on = x >= x0 - margin && x <= x1 + margin;
            let txt = format!("croise y{:.0} à x{:.0} (plateforme x{:.0}..{:.0}, marge {:.0})", py, x, x0, x1, margin);
            if on || best.is_none() { best = Some((on, txt)); }
            if on { break; }
        }
        best.unwrap_or((false, format!("ne monte pas au-dessus des plateformes (sommet y{:.0})", peak)))
    };
    let res: Vec<(f32, bool, String)> = dis.iter().map(|d| { let (ok, t) = judge(&state(*d)); (*d, ok, t) }).collect();
    let yes = res.iter().filter(|r| r.1).count();

    let go = yes == dis.len();
    let why = res.iter().map(|r| format!("DI {:+.1} : {}", r.0, r.2)).collect::<Vec<_>>().join(" | ");
    Some((go, format!("{} ({})", if go { "il va sur la plateforme : Ferps" } else { "il ne va pas sur la plateforme : combo normal" }, why)))
}

pub fn ferps_cross(c: &Ctx, kz: &KzBrain, s: &OppState, wd: &crate::brain::planner::World, plats: &[(f32, f32, f32)]) -> (bool, f32, f32, String) {
    let (path, _land) = crate::brain::planner::opp_path(s, wd);
    let free_t = s.actionable_in as usize;
    let peak = path.iter().map(|p| p.1).fold(f32::MIN, f32::max);

    let corr = kz.ferps_xerr.iter().find(|r| r.0 == c.stage.id && r.2 >= 3).map_or(0.0, |r| r.1.clamp(-8.0, 8.0));
    let mut best: Option<(bool, f32, f32, String)> = None;
    for &(py, x0, x1) in plats {
        if peak < py + 1.0 { continue; }
        let cross = (1..path.len()).find(|&t| path[t].1 < path[t - 1].1 && path[t - 1].1 >= py && path[t].1 <= py + 0.5);
        let (t, x) = match cross {
            Some(t) => (t, path[t].0),
            None => {
                let n = path.len();
                let (xe, ye) = path[n - 1];
                if ye < py { continue; }
                let vx = xe - path[n - 2].0;
                let fall = ((ye - py) / 1.6).max(1.0);
                (n + fall as usize, xe + vx * fall)
            }
        };
        let xc = x + corr;
        let drift = if t > free_t { ((t - free_t) as f32 * 0.8).min(10.0) } else { 0.0 };
        let margin = 2.0 + drift;
        let on = xc >= x0 - margin && xc <= x1 + margin;
        let txt = format!("croise y{:.0} à x{:.0}{} (plateforme x{:.0}..{:.0}, marge {:.0})", py, xc, if corr.abs() > 0.5 { format!(" [prévu {:.0}, correction apprise {:+.1}]", x, corr) } else { String::new() }, x0, x1, margin);
        if on || best.is_none() { best = Some((on, x, py, txt)); }
        if on { break; }
    }
    best.unwrap_or((false, 0.0, 0.0, format!("ne monte pas au-dessus des plateformes (sommet y{:.0})", peak)))
}

pub fn ewgf_to_plat(c: &Ctx, kz: &KzBrain) -> bool {

    if let Some((go, _)) = ewgf_ferps_decision(c, kz) { return go; }
    let (me, o) = (&c.now.me, &c.now.opponent);

    if let Some(rel_at) = kz.para_watch.and_then(|w| w.release) {
        if kz.last_hit_mv == Some(K::Ewgf) && me.grounded && kz.ferps_ok_now() && kz.lat_extra() <= 1 && c.now.frame_count <= rel_at + 2 && !o.grounded && o.in_hitstun() {
            let wd = c.world();
            let plats: Vec<(f32, f32, f32)> = wd.plats[..wd.n_plats.min(4)].iter().copied().filter(|&(py, _, _)| py > 3.0 && py - me.pos_y >= 8.0 && py - me.pos_y <= 45.0).collect();
            if !plats.is_empty() { return ferps_cross(c, kz, &combo_state(c, kz), &wd, &plats).0; }
        }
    }
    if kz.last_hit_mv != Some(K::Ewgf) || !me.grounded || !kz.ferps_ok_now() { return false; }
    let wd = c.world();
    let rise = if o.frozen || kz.paralysis_elapsed(c.now.frame_count).is_some() { 38.0 } else { 0.0 };
    wd.plats[..wd.n_plats.min(4)].iter().any(|&(py, x0, x1)| py > 3.0 && py - me.pos_y >= 8.0 && py - me.pos_y <= 45.0
        && o.pos_y + rise > py + 5.0 && o.pos_x >= x0 - 10.0 && o.pos_x <= x1 + 10.0)
}

pub fn ferps_window(c: &Ctx, kz: &KzBrain) -> bool {
    let f = c.now.frame_count;
    c.now.me.grounded && kz.last_hit_mv == Some(K::Ewgf) && f <= kz.last_hit_at + 40 && kz.ferps_run.is_none()
        && ferps_demo_plan(c, kz.last_hit_at, toward(c)).is_some()
}

fn dash_ewgf(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, why: &'static str, earliest: u32, latest: Option<u32>, at_x: Option<f32>) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if me.status != *FIGHTER_STATUS_KIND_DASH || !me.grounded || me.in_hitstun() || kz.cd_run.is_some() { return None; }
    if frame < kz.ewgf_block_until || frame < kz.dash_ewgf_at + 24 || c.stance.opp_invincible || kz.in_bench { return None; }

    if kz.dash_ewgf_stats.1 >= kz.dash_ewgf_stats.0 + 3 { return None; }
    let fwd = me.facing.signum();
    let t = 2 + data::get(K::Ewgf).startup + kz.lat_extra();
    if t < earliest || latest.map_or(false, |l| t + 1 >= l) { return None; }
    let (px0, py, _) = opp_pred(c, t);
    let px = at_x.unwrap_or(px0);
    let gap = (px - me.pos_x) * fwd;

    let reach = 3.5 + data::get(K::Ewgf).reach.x1 + kz.opp_size.0 / 2.0;
    if gap < 1.0 || gap > reach + 1.5 { return None; }
    let dy = py - me.pos_y;
    let falling = o.grounded || o.speed_y <= 0.3;
    if dy > 20.0 || dy < -6.0 || (!falling && dy > 4.0) { return None; }
    let end_x = me.pos_x + fwd * 8.0;
    if end_x < c.stage.edge_left + 3.0 || end_x > c.stage.edge_right - 3.0 { return None; }
    kz.dash_ewgf_at = frame;
    kz.dash_ewgf_check = true;
    kz.commit = None; kz.watch = None; kz.cmd.cancel();
    let dfa = BotInput { attack: true, stick_x: (90.0 * fwd) as i8, stick_y: -90, ..BotInput::NEUTRAL };
    *plan = Plan::absolute(vec![Step::Hold(1, st(0.0, -1.0)), Step::Hold(2, dfa), Step::Hold(1, n())], true);
    kz.motion_lock = frame + 3 + kz.latency() as u64;
    kz.last_engage = frame;
    kz.sits.note("EWGF depuis le dash");
    crate::log!("[kazuyabot] f{} plan -> EWGF DEPUIS LE DASH : {} (bas, bas-avant + A ; contact dans {} f, lui à {:+.0},{:+.0} au contact) | lui {:.0}% | moi {:.0}% | essais réussis {} / ratés {}",
                frame, why, t, gap, dy, o.percent, me.percent, kz.dash_ewgf_stats.0, kz.dash_ewgf_stats.1);
    phases::run_plan(plan, c.f)
}

pub fn dash_ewgf_verify(c: &Ctx, kz: &mut KzBrain) {
    if !kz.dash_ewgf_check { return; }
    let frame = c.now.frame_count;
    let me = &c.now.me;
    let dt = frame.saturating_sub(kz.dash_ewgf_at);
    if dt < 5 { return; }
    let cur = crate::brain::kz::current_move(me);
    if cur == Some(K::Ewgf) {
        kz.dash_ewgf_check = false;
        kz.dash_ewgf_stats.0 += 1;
        crate::log!("[kazuyabot] f{} EWGF depuis le dash : SORTI ({} réussis, {} ratés)", frame, kz.dash_ewgf_stats.0, kz.dash_ewgf_stats.1);
        kz.save();
    } else if dt >= 9 || me.in_hitstun() {
        kz.dash_ewgf_check = false;
        if !me.in_hitstun() {
            kz.dash_ewgf_stats.1 += 1;
            crate::log!("[kazuyabot] f{} EWGF depuis le dash : RATÉ, sorti : {} ({} réussis, {} ratés){}", frame,
                        cur.map_or_else(|| cmd::status_name(me.status).to_string(), |k| data::get(k).name.to_string()), kz.dash_ewgf_stats.0, kz.dash_ewgf_stats.1,
                        if kz.dash_ewgf_stats.1 >= kz.dash_ewgf_stats.0 + 3 { " -> abandonné (le jeu ne le sort pas)" } else { "" });
            kz.save();
        }
    }
}

fn dash_ewgf_chase(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, p: &KCand, left: u32) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let dashing = me.status == *FIGHTER_STATUS_KIND_DASH;
    if p.mv != K::Grab || p.kills || !(p.ap == Ap::Dash || dashing) || kz.rage || kz.in_bench { return None; }
    if kz.dash_ewgf_stats.1 >= kz.dash_ewgf_stats.0 + 3 || c.now.frame_count < kz.ewgf_block_until { return None; }
    if !me.grounded || me.in_hitstun() || !o.grounded || o.percent >= 140.0 || c.stance.opp_invincible { return None; }

    if !dashing && !(kz.ctx == Some(ICtx::Stand) && me.status == *FIGHTER_STATUS_KIND_WAIT) { return None; }

    static START: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let (f, s0) = (c.now.frame_count, START.load(std::sync::atomic::Ordering::Relaxed));
    if !dashing && f >= s0 + 3 && f < s0 + 30 { return None; }
    let fwd = toward(c);
    let gap = (o.pos_x - me.pos_x).abs();
    let reach = 3.5 + data::get(K::Ewgf).reach.x1 + kz.opp_size.0 / 2.0;
    let more = (gap - reach).max(0.0);
    let n_dash = (more / data::stats::INITIAL_DASH).ceil() as u32 + if dashing { 0 } else { 2 };
    let dash_left = if dashing { data::stats::DASH_FRAMES.saturating_sub(me.motion_frame as u32 + 1) } else { data::stats::DASH_FRAMES.saturating_sub(2) };
    if n_dash > dash_left { return None; }
    let t = n_dash + 2 + data::get(K::Ewgf).startup + kz.lat_extra();
    if t + 2 >= left { return None; }
    let end_x = me.pos_x + fwd * (more + 9.0);
    if end_x < c.stage.edge_left + 3.0 || end_x > c.stage.edge_right - 3.0 { return None; }
    if !dashing && (f >= s0 + 30 || f < s0) {
        START.store(f, std::sync::atomic::Ordering::Relaxed);
        crate::log!("[kazuyabot] f{} punition de loin : je cours, EWGF depuis le dash dès qu'il est à portée (lui à {:.0}, portée {:.0}, contact dans ~{} f, son lag {} f) au lieu du grab couru", f, gap, reach, t, left);
    }
    kz.commit = None; kz.watch = None;
    *plan = Plan::Idle;
    kz.sits.note("punition de loin : dash > EWGF");
    Some(BotInput { stick_x: (127.0 * fwd) as i8, ..BotInput::NEUTRAL })
}

fn dash_in_ewgf(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, plan: &mut Plan, beat: f32) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if me.status != *FIGHTER_STATUS_KIND_WAIT || kz.ctx != Some(ICtx::Stand) || !me.grounded || busy(me) > 0 || kz.rage || kz.in_bench { return None; }
    if kz.dash_ewgf_stats.1 >= kz.dash_ewgf_stats.0 + 3 || frame < kz.ewgf_block_until || frame < kz.dash_ewgf_at + 24 || c.stance.opp_invincible { return None; }
    if !o.grounded || o.invuln || o.in_hitstun() || o.percent >= 110.0 || (o.pos_y - me.pos_y).abs() > 6.0 { return None; }
    let fwd = toward(c);
    if me.facing * fwd < 0.0 { return None; }
    let gap = c.now.distance_x();

    let reach0 = dash_ewgf_reach(kz) - 7.0;
    if gap <= reach0 - 1.0 || gap > reach0 + 7.0 { return None; }
    let n_dash = (((gap - reach0) / data::stats::INITIAL_DASH).ceil() as u32 + 1).clamp(2, 5);
    let t = n_dash + 2 + data::get(K::Ewgf).startup + kz.lat_extra();
    let (px, _, _) = opp_pred(c, t);
    let gap_t = (px - me.pos_x) * fwd - (n_dash - 1) as f32 * data::stats::INITIAL_DASH;
    if gap_t < 1.0 || gap_t > reach0 + 1.0 { return None; }
    let end_x = me.pos_x + fwd * (n_dash as f32 * data::stats::INITIAL_DASH + 8.0);
    if end_x < c.stage.edge_left + 3.0 || end_x > c.stage.edge_right - 3.0 { return None; }
    let cand = KCand { ap: Ap::Wait, dir: fwd, mv: K::Ewgf, facing: fwd, wait: 0, press: n_dash + 2, hit_frame: t, value: 80.0, kills: false, ctx: ICtx::Walk,
                       aux: 0, land: 0, ff: 0, end: 0, gap, pred: None };
    let (ev, ph, _) = engage_ev(c, op, &cand);
    let total = ev + ph * reward_of(kz, K::Ewgf, o.percent, false);
    if total <= beat { return None; }
    kz.dash_ewgf_at = frame + n_dash as u64; kz.dash_ewgf_check = true;
    kz.commit = None; kz.watch = None; kz.cmd.cancel();
    let run = BotInput { stick_x: (127.0 * fwd) as i8, ..BotInput::NEUTRAL };
    let dfa = BotInput { attack: true, stick_x: (90.0 * fwd) as i8, stick_y: -90, ..BotInput::NEUTRAL };
    *plan = Plan::absolute(vec![Step::Hold(n_dash, run), Step::Hold(1, st(0.0, -1.0)), Step::Hold(2, dfa), Step::Hold(1, n())], true);
    kz.motion_lock = frame + n_dash as u64 + 3 + kz.latency() as u64;
    kz.last_engage = frame;
    kz.sits.note("EWGF en dash depuis debout");
    crate::log!("[kazuyabot] f{} plan -> EWGF EN DASH : j'engage (avant {} f, bas, bas-avant + A ; contact dans {} f ; valeur {:+.1} contre {:+.1} pour le coup debout) | lui {:.0}% à {:.0} (EWGF debout : {:.0}) | essais réussis {} / ratés {}",
                frame, n_dash, t, total, beat, o.percent, gap, reach0, kz.dash_ewgf_stats.0, kz.dash_ewgf_stats.1);
    phases::run_plan(plan, c.f)
}

fn dash_ewgf_engage(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, plan: &mut Plan) -> Option<BotInput> {
    let me = &c.now.me;
    if me.status != *FIGHTER_STATUS_KIND_DASH { return None; }
    let dir = toward(c);
    let t = 2 + data::get(K::Ewgf).startup + kz.lat_extra();
    let cand = KCand { ap: Ap::Wait, dir, mv: K::Ewgf, facing: dir, wait: 0, press: 2, hit_frame: t, value: 80.0, kills: false, ctx: ICtx::Walk,
                       aux: 0, land: 0, ff: 0, end: 0, gap: c.now.distance_x(), pred: None };
    let (ev, _, _) = engage_ev(c, op, &cand);
    if ev <= 2.0 { return None; }
    dash_ewgf(c, kz, plan, "j'engage (wavedash > EWGF)", 0, None, None)
}

fn save_for_kill(h: &crate::brain::opponent_model::Habit, pct: f32, kill: f32) -> bool {
    h.measured_adapt().map_or(false, |a| a > 0.6) && pct < kill
}

fn opp_cornered(c: &Ctx) -> bool {
    let (p, o, s) = (&c.now.me, &c.now.opponent, c.stage);
    let de = (o.pos_x - s.edge_left).min(s.edge_right - o.pos_x);
    o.grounded && de < 28.0 && (s.center() - o.pos_x).signum() == (p.pos_x - o.pos_x).signum()
}

fn me_cornered(c: &Ctx) -> bool {
    let (p, o, s) = (&c.now.me, &c.now.opponent, c.stage);
    let de = (p.pos_x - s.edge_left).min(s.edge_right - p.pos_x);
    p.grounded && de < 28.0 && (s.center() - p.pos_x).signum() == (o.pos_x - p.pos_x).signum()
}

fn ideal_x(c: &Ctx, op: &OpponentModel, kz: &KzBrain) -> f32 {
    let o = &c.now.opponent;
    let s = c.stage;
    let side = (s.center() - o.pos_x).signum();
    let side = if side == 0.0 { (c.now.me.pos_x - o.pos_x).signum() } else { side };
    let ewgf = ewgf_range(kz);

    let spacing = if c.mu.threat_range >= 28.0 { 1.15 } else if c.mu.weight >= 110.0 { 0.9 } else { 1.0 };

    let net = net_rules(kz);
    let his = (c.mu.threat_range * spacing).max(op.attack_range) + 3.0;
    let spacing = if his < ewgf { (his + ewgf) / 2.0 } else { his };

    let d = (c.now.me.pos_x - o.pos_x).abs();
    let ip = op.init_probs(d);
    let camp = ip[3] + ip[6];
    let attacks = ip[0] + ip[1] + ip[5];
    let soon = op.init_soon(d, 30.0);

    let second = c.mu.name.to_lowercase().contains("terry");

    let spacing = if camp > 0.5 && (!second || kz.camp_frames > 120) { ewgf * 0.85 }
                  else if attacks > 0.5 && soon > 0.3 { his + 2.0 } else { spacing };

    let spacing = if opp_cornered(c) {
        let cp = op.corner.probabilities();
        let k = (0..5).max_by(|a, b| cp[*a].total_cmp(&cp[*b])).unwrap_or(4);
        if op.corner.samples < 3 { his + 3.0 } else { match k { 0 => ewgf * 0.7, 1 => 30.0, 2 => 14.0, 3 => his + 3.0, _ => his + 1.0 } }
    } else { match op.mode { 1 => his + 2.0, 2 => ewgf * 0.75, 3 => his + 6.0, _ => spacing } };

    let spacing = if net { let (lo, hi) = net_band(kz); spacing.clamp(lo, if spacing > his { hi + 3.0 } else { hi }) } else { spacing };
    (o.pos_x + side * spacing).clamp(s.edge_left + 12.0, s.edge_right - 12.0)
}

fn ewgf_range(kz: &KzBrain) -> f32 { kz.dx(K::Ewgf) + data::get(K::Ewgf).reach.x1 + kz.opp_size.0 / 2.0 }

fn neutral(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    let now = c.now;
    let (p, o) = (&now.me, &now.opponent);
    let frame = now.frame_count;
    let d = now.distance_x();
    let dir = toward(c);
    let tr = c.mu.threat_range;
    if !p.grounded { return neutral_air(c, kz, plan, rng); }
    if let Some(i) = air_reaction(c, kz, op, plan) { return i; }

    if let Some(h) = kz.projectiles.iter().filter(|q| q.owner == kz.opp_object && q.age < 180 && q.vx.abs() + q.vy.abs() < 0.6)
        .filter(|q| (q.y - p.pos_y) > -6.0 && (q.y - p.pos_y) < 22.0)

        .filter(|q| (q.x - o.pos_x).abs() > 12.0 || (q.y - o.pos_y).abs() > 14.0)

        .filter(|q| q.hitbox || !TETHER_KINDS.contains(&q.kind))
        .min_by(|a, b| (a.x - p.pos_x).abs().partial_cmp(&(b.x - p.pos_x).abs()).unwrap_or(std::cmp::Ordering::Equal)).copied() {
        let dxh = h.x - p.pos_x;
        if dxh.abs() < 9.0 && !c.stance.low_shield {
            if kz.last_reason != Some("projectile posé : bouclier") {
                crate::log!("[kazuyabot] f{} projectile posé collé (type {}, à {:.0}) : bouclier", frame, h.kind, dxh);
                kz.last_reason = Some("projectile posé : bouclier");
            }
            return BotInput { shield: true, ..n() };
        }
        if dxh.abs() < 22.0 && kz.ctx != Some(ICtx::Step) {
            let away_x = (p.pos_x - dxh.signum() * 24.0).clamp(c.stage.edge_left + 12.0, c.stage.edge_right - 12.0);
            if (away_x - p.pos_x).abs() > 4.0 { return move_to(c, kz, plan, away_x, "je m'écarte de son projectile posé"); }
        }
    }
    let above = o.pos_y - p.pos_y;

    if let Some(i) = platform_play(c, kz, op, plan, rng) { return i; }

    if o.in_shield && d < tr * 1.4 { kz.opp_shield_frames += 1; } else { kz.opp_shield_frames = 0; }
    if kz.opp_shield_frames >= 3 && o.grounded && above.abs() < 6.0 {

        if kz.rage {
            if let Some(rd) = read_cand(c, kz, &[K::RageDrive], 22, 2) {
                if rd.kills { return launch(c, kz, plan, &rd, "il tient son bouclier : rage drive à l'input (KILL)", Some(22)); }
            }
        }

        if let Some(hd) = read_cand(c, kz, &[K::HeavensDoor], 20, 2) {
            if hd.kills { return launch(c, kz, plan, &hd, "il tient son bouclier : heaven's door (KILL)", Some(20)); }
        }

        if let Some(g) = read_cand(c, kz, &[K::Gates], 14, 2) {
            if g.kills || g.value >= plan::LIKELY_KILL_VALUE - 60.0 { return launch(c, kz, plan, &g, "il tient son bouclier : gates of hell (rebord dans mon dos)", Some(14)); }
        }

        if !kz.rage {
            if let Some(i) = try_now(c, kz, plan, &[K::Gates, K::Grab], 12, 2, "il tient son bouclier : gates of hell / grab") { return i; }
        }
        if let Some(i) = try_now(c, kz, plan, &[K::Grab], 12, 2, if kz.rage { "il tient son bouclier : grab (Rage Drive)" } else { "il tient son bouclier : grab" }) { return i; }
        if let Some(i) = try_now(c, kz, plan, &[K::HeavensDoor], 20, 2, "il tient son bouclier : heaven's door") { return i; }
        if let Some(i) = try_now(c, kz, plan, &[K::Ewgf], 14, 2, "il tient son bouclier : EWGF (plus sur bouclier)") { return i; }

        let bair_safe = (-data::get(K::Bair).on_shield) as u32 + 2 < c.mu.fastest_oos_frame;

        if false && bair_safe && d > 14.0 && rng.chance(0.5) {
            if let Some(i) = try_now(c, kz, plan, &[K::Bair], 14, 6, "il tient son bouclier : bair espacé (sûr contre son OOS)") { return i; }
        }
    }

    let closing = -o.speed_x * dir;

    let liar = op.honesty.samples >= 4 && op.liar() > 0.5;
    if o.grounded && o.lag_left == 0 && closing > 1.0 && d < 26.0 && !(liar && d > 16.0) {
        if let Some(i) = try_now(c, kz, plan, &[K::Jab1, K::Jab12, K::DFtilt1, K::Ewgf], 12, 2, "il court sur nous") { return i; }
    }

    if (op.mode == 2 || op.mode == 3 || liar) && o.grounded && o.lag_left == 0 && closing < -0.6 && d < ewgf_range(kz) + 12.0
        && frame >= kz.last_engage + 12 && p.grounded && busy(p) == 0 {
        kz.last_engage = frame;
        if let Some(i) = try_now(c, kz, plan, &[K::Ewgf], 14, 3, "il recule (défensif / bait) : j'avance, EWGF là où il va (overshoot)") { return i; }
    }

    let approaching = closing > 0.8;
    let near_ledge = c.stage.dist_to_edge(o.pos_x) < 35.0 || c.stage.dist_to_edge(p.pos_x) < 20.0;

    if d > 60.0 && d < 110.0 && o.grounded && !approaching && !near_ledge && !c.mu.reflects_projectiles && kz.ctx != Some(ICtx::Step)
        && frame > kz.last_blaster + 360 && frame > kz.last_ledge_seen + 180 && above.abs() < 12.0 && rng.chance(0.4) {
        kz.last_blaster = frame;
        kz.last_engage = frame;
        return react(c, kz, plan, "il attend de loin : devil blaster", vec![Step::Hold(2, BotInput { special: true, ..n() }), Step::Hold(30, n())]);
    }

    let free = o.lag_left == 0 && !o.in_hitstun();

    let cac = d < (ewgf_range(kz) * 0.75).max(15.0);

    if cac && free && o.in_shield && o.grounded && above.abs() < 8.0 && kz.ctx != Some(ICtx::Step) && frame >= kz.last_engage + 6 {
        kz.last_engage = frame;
        let picks: &[K] = if kz.rage { &[K::Grab] } else { &[K::Grab, K::Gates] };
        if let Some(i) = try_now(c, kz, plan, picks, 12, 2, "au corps à corps : il bloque, je l'attrape") { return i; }
    }
    if cac && free && !o.in_shield && o.grounded && above.abs() < 8.0 && kz.ctx != Some(ICtx::Step) && frame >= kz.last_engage + 6 + (frame % 3) * 2 {
        let aggr = c.stance.aggression.clamp(-1.0, 1.0);
        const CAC: [K; 11] = [K::Jab1, K::Jab12, K::CrouchJab, K::Ewgf, K::DFtilt1, K::Grab, K::Gates, K::Dtilt, K::Utilt1, K::DBtilt, K::RageDrive];
        let picks: &[K] = if kz.rage { &[K::Jab1, K::Jab12, K::CrouchJab, K::Ewgf, K::DFtilt1, K::Grab, K::RageDrive, K::Dtilt, K::Utilt1, K::DBtilt] } else { &CAC };
        kz.last_engage = frame;

        if !kz.rage { if let Some(i) = dash_ewgf_engage(c, kz, op, plan) { return i; } }
        if let Some((cand, ev, ph, ps)) = pick_engage(c, kz, op, picks, ENGAGE_STUCK, 2) {

            let low_reward = !cand.kills && c.now.opponent.percent < 80.0 && reward_of(kz, cand.mv, c.now.opponent.percent, false) < 5.0;

            let (mp, op_) = (c.now.me.percent, c.now.opponent.percent);
            let setplay = if mp >= op_ + 50.0 && mp >= 70.0 && !cand.kills { 3.0 } else if op_ >= mp + 50.0 && op_ >= 70.0 { -0.5 } else { 0.0 };
            if setplay > 0.0 && ev <= 0.5 - 0.5 * aggr + setplay && p.grounded && busy(p) == 0 && frame >= kz.setplay_out_at {
                kz.setplay_out_at = frame + 90;
                kz.sits.note("setplay défavorable : je sors du corps à corps");
                crate::log!("[kazuyabot] f{} setplay défavorable aux % (moi {:.0}, lui {:.0}) : je ne joue pas le corps à corps, je sors", frame, mp, op_);
                return react(c, kz, plan, "setplay défavorable : je sors", vec![Step::Hold(1, st(-1.0, 0.0)), Step::Hold(10, n())]);
            }
            if ev > 0.5 - 0.5 * aggr + setplay + hold_gain(kz) && !low_reward {
                let why = format!("au corps à corps : j'engage (valeur attendue {:+.1} : touche {:.0} %, bouclier {:.0} %)", ev, ph * 100.0, ps * 100.0);
                return launch(c, kz, plan, &cand, &why, Some(ENGAGE_STUCK));
            }
        }
    }

    let gap_ok = frame >= kz.last_engage + kz.next_gap;
    if gap_ok && free && o.grounded && above.abs() < 8.0 && d < ewgf_range(kz) + 22.0 {
        let aggr = c.stance.aggression.clamp(-1.0, 1.0);
        kz.last_engage = frame;

        kz.next_gap = (10.0 + rng.f32() * 14.0 - 8.0 * aggr).max(6.0) as u64;

        const PICKS: [K; 17] = [K::Ewgf, K::DFtilt1, K::Jab1, K::Jab12, K::Grab, K::Gates, K::HeavensDoor, K::CrouchJab, K::Utilt1, K::Ftilt, K::DBtilt,
                                K::Dtilt, K::RageDrive, K::FlashPunch, K::UFtiltFull, K::Nair, K::Fair];

        if !kz.rage { if let Some(i) = dash_ewgf_engage(c, kz, op, plan) { return i; } }

        let take = !net_rules(kz) || o.in_shield || net_initiative(c, kz, op, rng);
        let best = if take { pick_engage(c, kz, op, &PICKS, ENGAGE_STUCK, 3) } else { None };

        let best = best.filter(|(cd, _, _, _)| !(matches!(cd.mv, K::DFtilt1 | K::DFtilt12) && !cd.kills
            && c.now.distance_x() > ewgf_range(kz) * 0.9));

        if take && best.as_ref().map_or(true, |x| !x.0.kills && !matches!(x.0.mv, K::Ewgf | K::Wgf | K::CrouchJab)) {
            let beat = best.as_ref().map_or(2.0, |x| x.1.max(2.0));
            if let Some(i) = dash_in_ewgf(c, kz, op, plan, beat) { return i; }
        }
        if let Some((cand, ev, ph, ps)) = best {

            let air = data::get(cand.mv).kind == data::Kind::Air;

            let ctx_adj = if opp_cornered(c) && !c.now.opponent.in_shield && !cand.kills { 2.0 } else { 0.0 }
                + if me_cornered(c) && !cand.kills { 1.0 } else { 0.0 }
                + match op.mode { 2 => -0.5, 3 => 1.0, _ => 0.0 };
            let threshold = ctx_adj + 2.0 - 0.6 * aggr + if air && !(cand.mv == K::Nair && c.now.opponent.percent <= 20.0) { 2.0 } else { 0.0 };

            let threshold = threshold + hold_gain(kz).min(2.0);
            if ev > threshold {
                let rep = kz.recent_engage.iter().rev().take(4).filter(|k| **k == cand.mv).count();
                let last: Vec<&str> = kz.recent_engage.iter().rev().take(3).map(|k| data::get(*k).name).collect();
                let why = format!("j'engage (valeur attendue {:+.1} : touche {:.0} %, bouclier {:.0} %) | mixup : {} (derniers : {}{})", ev, ph * 100.0, ps * 100.0,
                                  if rep == 0 { "nouveau coup, il ne l'attend pas" } else { "déjà montré, mais le meilleur ici" },
                                  if last.is_empty() { "aucun".to_string() } else { last.join(", ") }, if ps > 0.35 { " ; il bloque souvent : grab / Gates plus probables" } else { "" });
                kz.recent_engage.push(cand.mv);
                if kz.recent_engage.len() > 8 { kz.recent_engage.remove(0); }

                return launch(c, kz, plan, &cand, &why, Some(ENGAGE_STUCK));
            }
            kz.stats.risky_skipped += 1;
            if kz.last_reason != Some("risque évité") {
                crate::log!("[kazuyabot] f{} risque évité : {} ne vaut pas le coup (valeur attendue {:+.1}, touche {:.0} %, il bloque {:.0} %)",
                            frame, data::get(cand.mv).name, ev, ph * 100.0, ps * 100.0);
                kz.last_reason = Some("risque évité");
            }
        }
    }

    let after_cdc = matches!(kz.ctx, Some(ICtx::Crouch) | Some(ICtx::Step));
    if after_cdc && free && o.grounded && above.abs() < 8.0 && d < ewgf_range(kz) + 6.0 && frame >= kz.last_engage + 12 && rng.chance(0.75) {

        let picks: &[K] = if d < 16.0 && o.percent < plan::LOOP_KILL_PCT { &[K::Ewgf, K::Wgf, K::CrouchJab] } else { &[K::Ewgf, K::Wgf] };
        if let Some((cand, ev, ph, ps)) = pick_engage(c, kz, op, picks, ENGAGE_STUCK, 2) {
            if ev > 0.0 {
                kz.last_engage = frame;
                let why = format!("CDC > {} (valeur attendue {:+.1} : touche {:.0} %, bouclier {:.0} %)", data::get(cand.mv).name, ev, ph * 100.0, ps * 100.0);
                return launch(c, kz, plan, &cand, &why, Some(ENGAGE_STUCK));
            }
        }
    }

    let target = ideal_x(c, op, kz);
    {
        let ip = op.init_probs(d);
        let second = c.mu.name.to_lowercase().contains("terry");

        if o.grounded && !attacking(o.status) && d > 30.0 && o.lag_left == 0 { kz.camp_frames += 1; } else if attacking(o.status) || d < 25.0 { kz.camp_frames = 0; }
        let posture = if opp_cornered(c) { 7u8 } else if me_cornered(c) { 8 }
                      else if ip[3] + ip[6] > 0.5 && (!second || kz.camp_frames > 120) { 1 }
                      else if op.mode == 1 { 4 } else if op.mode == 2 { 5 } else if op.mode == 3 { 6 }
                      else if second { 3 } else if ip[0] + ip[1] + ip[5] > 0.5 && op.init_soon(d, 30.0) > 0.3 { 2 } else { 0 };
        if posture != kz.posture { kz.posture = posture;
            crate::log!("[kazuyabot] f{} placement : {}", frame, match posture {
                1 => "il campe / zone : je me colle à la portée de l'EWGF côté centre, il doit agir (ou finir au rebord)",
                2 => "il attaque souvent à cette distance : juste hors de sa portée, prêt à punir son coup dans le vide à l'EWGF",
                3 => "contre Terry je joue en SECOND : mes hitbox là où il veut venir (celles qui battent ses engagements), je punis ce qu'il rate",
                4 => "il est en mode OFFENSIF : juste hors de sa portée, je punis ce qu'il rate (whiff punish)",
                5 => "il est en mode DÉFENSIF : je gagne du terrain petit à petit, je l'emmène au coin ; s'il recule, EWGF là où il va",
                6 => "il BAIT (il fait semblant de venir) : je ne mords pas à son début de mouvement, je punis son recul",
                7 => "il est COINCÉ : je ne commets pas, je me place pour son option habituelle de sortie et je la punis",
                8 => "je suis COINCÉ : patient, pas de ruée ni de roll évident ; bouclier, hitbox sûres, il doit venir",
                _ => "entre sa portée et celle de l'EWGF" }); }
    }

    if net_rules(kz) && p.grounded && busy(p) == 0 && kz.ctx != Some(ICtx::Step) {

        if !o.grounded && in_his_zone(c, kz, 0.0) && d < 16.0 + kz.lat_extra() as f32 * 2.0 && !c.stance.low_shield && net_lands_swinging(kz) {
            kz.sits.note("en ligne : bouclier d'avance");
            return BotInput { shield: true, ..n() };
        }
        if let Some(i) = net_walk(c, kz, target, "neutral") { return i; }
    }
    let dx = target - p.pos_x;

    if dx.abs() > 20.0 && p.grounded && busy(p) == 0 && kz.ctx != Some(ICtx::Step) {
        if frame >= kz.approach_until {
            let r = rng.f32();

            let _ = r;
            let terry = c.mu.name.to_lowercase().contains("terry") && kz.camp_frames <= 120;
            let cornered = opp_cornered(c) || me_cornered(c);

            let (prior, base) = approach_prior(terry, cornered, op.mode, c.mu.threat_range, c.mu.zoner);

            let it = op.intent;
            let prior = intent_prior(prior, it, cornered);
            let cpu = crate::input::OPP_IS_CPU.load(std::sync::atomic::Ordering::Relaxed) == 1;
            let micro = approach_micro(c.now.distance_x(), it, cpu);
            const ANAME: [&str; 4] = ["approche : CDC enchaînés", "approche : fair en atterrissage", "approche : replacement en dansant", "approche : dash arrière"];
            const AMODE: [u8; 4] = [5, 7, 4, 6];
            let opts: Vec<(&str, f32)> = ANAME.iter().zip(prior.iter()).map(|(n, p)| (*n, *p)).collect();
            let k = kz.sits.pick_at(&micro, &opts, rng);
            kz.approach_mode = AMODE[k];
            kz.sits.note(ANAME[k]);
            kz.sits.decide(&micro, ANAME[k], frame);
            let seen: Vec<String> = ANAME.iter().zip(prior.iter()).filter(|(_, p)| **p > 0.0).map(|(n, _)| {
                let (ok, t, gok, gt) = kz.sits.seen_at(&micro, n);
                format!("{} {}/{}{}", n.trim_start_matches("approche : "), ok, t, if gt > 0 { format!(" (cette partie {}/{})", gok, gt) } else { String::new() })
            }).collect();
            kz.approach_until = frame + 45 + (rng.f32() * 30.0) as u64;
            crate::log!("[kazuyabot] f{} {} ({} ; base : {} ; appris dans « {} » : {})", frame, ANAME[k],
                        crate::brain::opponent_model::intent_label(it), base, micro, seen.join(", "));
        }
        match kz.approach_mode {
            5 if dx * toward(c) > 0.0 => { let need = dx.abs(); return cd_move(c, kz, plan, need, "approche : CDC enchaînés"); }
            6 => { kz.approach_mode = 5; return react(c, kz, plan, "approche : dash arrière", vec![Step::Hold(1, st(-1.0, 0.0)), Step::Hold(8, n())]); }

            7 if dx * toward(c) > 0.0 && c.now.distance_x() > 22.0 && c.now.distance_x() < 55.0 => {
                kz.approach_mode = 5;

                return react(c, kz, plan, "approche : fair en atterrissage (auto-cancel)", vec![Step::Hold(2, BotInput { jump: true, ..st(1.0, 0.0) }),
                    Step::Hold(4, st(1.0, 0.0)), Step::Hold(2, BotInput { attack: true, ..st(1.0, 0.0) }), Step::Hold(30, st(0.6, 0.0))]);
            }
            4 => { kz.last_reason = None; return space_dance(c, kz, plan, rng, true); }
            _ => {}
        }
    }
    if dx.abs() > 6.0 { return move_to(c, kz, plan, target, "approche en crouch dash"); }

    if matches!(kz.posture, 3 | 4 | 5 | 6 | 8) && o.grounded && !o.in_shield {
        let his = c.mu.threat_range.max(op.attack_range);

        if frame >= kz.question_at && d > his + 10.0 && d < his + 22.0 && p.grounded && busy(p) == 0 && !net_rules(kz) {
            kz.question_at = frame + 240 + (rng.f32() * 180.0) as u64;
            kz.questions += 1;

            let offensive = kz.questions >= 3 && rng.f32() < if kz.posture == 5 { 0.5 } else { 0.35 };
            if offensive {
                if let Some(i) = try_now(c, kz, plan, &[K::Ewgf, K::Grab], 16, 4, "changement de rythme : je lui ai montré du défensif, cette fois je viens vraiment") {
                    kz.sits.note("changement de rythme : je viens vraiment");
                    return i;
                }
            }
            kz.sits.note("question : dash in > bouclier");
            crate::log!("[kazuyabot] f{} QUESTION : dash vers lui puis bouclier (il croit que je joue en second : que fait-il ?)", frame);
            return react(c, kz, plan, "question : dash in > bouclier", vec![Step::Hold(6, st(1.0, 0.0)), Step::Hold(22, BotInput { shield: true, ..n() })]);
        }

        let closing_now = -o.speed_x * toward(c) > 0.8;
        if !(closing_now || op.init_soon(d, 20.0) > 0.35) || kz.avail_frames > 40 { if !closing_now { kz.avail_frames = 0; } }
        else if d < his + 14.0 {
            kz.avail_frames += 1;
            if kz.last_reason != Some("disponible") {
                kz.last_reason = Some("disponible");
                crate::log!("[kazuyabot] f{} placement : à sa portée d'engagement ({:.0}) : je me commets, accroupi et disponible (bouclier / EWGF prêts), pas de danse", frame, d);
            }
            return BotInput::stick(0.0, -1.0);
        }
    }
    kz.last_reason = None;
    space_dance(c, kz, plan, rng, true)
}

fn platform_play(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, plan: &mut Plan, rng: &mut Rng) -> Option<BotInput> {
    let (p, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    let above = o.pos_y - p.pos_y;
    if !(o.grounded && p.grounded && above > 10.0 && above < 75.0) { kz.opp_plat_frames = 0; return None; }
    kz.opp_plat_frames += 1;
    let w = c.world();
    let plat = w.plats[..w.n_plats.min(4)].iter().copied()
        .find(|&(py, x0, x1)| (o.pos_y - py).abs() < 2.0 && o.pos_x >= x0 - 4.0 && o.pos_x <= x1 + 4.0);
    let free = o.lag_left == 0 && !o.in_hitstun() && !o.is_held();

    let stuck = o.is_lying() || o.status == *FIGHTER_STATUS_KIND_DOWN || (o.lag_left >= 18 && !o.in_hitstun());

    let camping = free && kz.opp_plat_frames > 120 && frame >= kz.last_engage + 30;
    if (stuck || camping) && plat.is_some() && kz.ctx.is_some() && kz.ctx != Some(ICtx::Step) && p.jumps_left > 0 {
        let (py, x0, x1) = plat.unwrap();
        let under = p.pos_x >= x0 - 14.0 && p.pos_x <= x1 + 14.0;

        if under && py - p.pos_y >= 12.0 && py - p.pos_y <= kz.dj.model().c_vy.powi(2) / (2.0 * ks::GRAVITY) + 8.0 {

            let toward = (o.pos_x - p.pos_x).signum();
            let b = kbot(c, kz);
            let best = [toward, 0.0].into_iter()
                .filter_map(|dir| with_know(kz, None, |k| plan::ferps_landing(&b, dir, &w, k, py)).map(|(land, ff, x, late)| (dir, land, ff, (x - o.pos_x).abs(), late)))
                .min_by(|a, b2| a.3.partial_cmp(&b2.3).unwrap_or(std::cmp::Ordering::Equal));

            let long_stuck = false;
            let _ = camping;
            if p.grounded && busy(p) == 0 && long_stuck {
                let fwd = toward;
                if let Some((pl, j)) = ferps_demo_plan(c, frame.saturating_sub(22), fwd) {
                    if camping { kz.last_engage = frame; kz.opp_plat_frames = 0; }
                    crate::log!("[kazuyabot] f{} Ferps tech (TA démo) vers sa plateforme : il est {} (double saut {} f après le décollage)", frame, cmd::status_name(o.status), j);
                    kz.ferps_land = Some(frame.saturating_sub(22));
                    kz.last_reason = Some("ferps tech");
                    *plan = pl;
                    return Some(phases::run_plan(plan, c.f).unwrap_or_default());
                }
            }
            if let Some((dir, land, ff, _, late)) = best.filter(|_| long_stuck) {
                if camping { kz.last_engage = frame; kz.opp_plat_frames = 0; }
                return Some(ferps_move(c, kz, plan, dir, b.busy, land, ff, late, None));
            }
        }
    }
    if free && frame >= kz.last_engage + kz.next_gap {
        let aggr = c.stance.aggression.clamp(-1.0, 1.0);
        kz.last_engage = frame;
        kz.next_gap = (22.0 + rng.f32() * 30.0 - 10.0 * aggr).max(14.0) as u64;
        const PICKS: [K; 9] = [K::Uair, K::Nair, K::Fair, K::Bair, K::Du, K::RageDrive, K::Wings, K::WingsAir, K::Ewgf];

        let sh_at = crate::brain::kz::SHIELD_HIT_AT.load(std::sync::atomic::Ordering::Relaxed);
        let shield_seen = o.in_shield || (sh_at > 0 && frame >= sh_at && frame <= sh_at + 240);
        if let Some((cand, ev, ph, ps)) = pick_engage(c, kz, op, &PICKS, 16, 8).filter(|x| x.0.kills || !shield_seen) {

            let (ev, ph) = (ev * 0.5, ph * 0.5);
            if ev > 4.0 - 0.5 * aggr {
                let why = format!("il est sur la plateforme : j'engage ({:+.1} : touche {:.0} %, bouclier {:.0} %)", ev, ph * 100.0, ps * 100.0);
                return Some(launch(c, kz, plan, &cand, &why, Some(16)));
            }
            if kz.last_reason != Some("plateforme : risque évité") {
                crate::log!("[kazuyabot] f{} il est sur la plateforme : {} ne vaut pas le coup ({:+.1})", frame, data::get(cand.mv).name, ev);
                kz.last_reason = Some("plateforme : risque évité");
            }
        }
    }

    let (x0, x1) = plat.map(|(_, a, b)| (a, b)).unwrap_or((o.pos_x - 12.0, o.pos_x + 12.0));
    let left = p.pos_x < (x0 + x1) / 2.0;
    let target = if left { x0 - 6.0 } else { x1 + 6.0 };
    let target = target.clamp(c.stage.edge_left + 12.0, c.stage.edge_right - 12.0);
    if (target - p.pos_x).abs() > 6.0 { return Some(move_to(c, kz, plan, target, "il est sur la plateforme : placement à côté")); }
    Some(space_dance(c, kz, plan, rng, true))
}

fn ferps_move(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, dir: f32, busy: u32, land: u32, ff: u32, late: u32, why: Option<&str>) -> BotInput {
    let drift = st(dir, 0.0);
    let js = ks::JUMP_SQUAT;
    let mut steps = Vec::new();
    if busy > 0 { steps.push(Step::Hold(busy, n())); }
    steps.extend([Step::Hold(js, BotInput { jump: true, ..n() }), Step::Hold(1 + late, drift), Step::Hold(1, BotInput { jump: true, ..drift }),
                  Step::Hold(1, BotInput { attack: true, ..n() })]);
    plan::ferps_fall(&mut steps, busy + js + 3 + late, land + 3, ff, land, drift);
    kz.commit = None;
    if let Some(why) = why {
        crate::log!("[kazuyabot] f{} Ferps tech : {} (double saut {} f après le décollage, posé dans {} f)", c.now.frame_count, why, 1 + late, land);
        kz.last_reason = Some("ferps tech");
    } else if kz.last_reason != Some("ferps tech") {
        crate::log!("[kazuyabot] f{} Ferps tech vers sa plateforme (il est {}{}, double saut {} f après le décollage)", c.now.frame_count, cmd::status_name(c.now.opponent.status),
                    if c.now.opponent.is_lying() { " : tech chase" } else { " : il campe dessus" }, 1 + late);
        kz.last_reason = Some("ferps tech");
    }

    *plan = Plan::absolute(steps, true).replan_on_hit();
    phases::run_plan(plan, c.f).unwrap_or_default()
}

fn space_dance(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, rng: &mut Rng, forward_ok: bool) -> BotInput {
    let frame = c.now.frame_count;
    let p = &c.now.me;
    let dir = toward(c);
    let s = c.stage;
    let room = if dir > 0.0 { s.edge_right - p.pos_x } else { p.pos_x - s.edge_left };
    let behind = if dir > 0.0 { p.pos_x - s.edge_left } else { s.edge_right - p.pos_x };

    let zone = in_his_zone(c, kz, 0.0);
    if zone && frame >= kz.zone_log + 240 {
        kz.zone_log = frame;
        crate::log!("[kazuyabot] f{} placement : à sa portée ({:.0}) et il est libre : ni dash ni backdash, seulement des CDC accroupis ; bouclier (parry) / EWGF prêts", frame, c.now.distance_x());
    }

    if kz.ctx == Some(ICtx::Step) {
        if kz.step_frame <= 9 && !kz.cd_stop_failed(frame) {
            let k = if !zone && behind > 35.0 && c.now.distance_x() < 24.0 && c.now.distance_x() >= BACK_CDC_MIN { EarlyKind::Back } else { EarlyKind::Crouch };
            if let Some(i) = cdloop::start_in_cd(c, kz, plan, k, 0, "crouch dash annulé (il tient l'espace)") { return i; }
        }
        return cd_ride(c, kz, false);
    }

    let o_ = &c.now.opponent;
    let rush = (-o_.speed_x * dir).max(0.0) * 8.0 >= 4.0;

    let _ = rush;
    let coming = !o_.grounded && c.now.distance_x() < 16.0 + kz.lat_extra() as f32 * 2.0;
    if zone && net_rules(kz) && !c.stance.low_shield && p.grounded && kz.ctx != Some(ICtx::Step) && coming && net_lands_swinging(kz) {
        static LOG_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let l = LOG_AT.load(std::sync::atomic::Ordering::Relaxed);
        if frame >= l + 240 || frame < l {
            LOG_AT.store(frame, std::sync::atomic::Ordering::Relaxed);
            crate::log!("[kazuyabot] f{} en ligne : à sa portée ({:.0}) et il est libre : bouclier levé d'avance (délai {} f : pas de défense à la réaction)", frame, c.now.distance_x(), kz.latency());
        }
        kz.sits.note("en ligne : bouclier d'avance");
        return BotInput { shield: true, ..n() };
    }

    if let Some(i) = net_walk(c, kz, p.pos_x, "danse") { return i; }
    if zone && c.now.distance_x() < 16.0 { kz.sits.note("à sa portée : je tiens ma place"); return st(0.0, -1.0); }
    if frame >= kz.dance_until {

        let cd_ok = forward_ok && room > 30.0 && behind > 18.0 && kz.ctx.is_some()
            && kz.ctx.map_or(false, |x| kz.cmd.cmd_reliability(Cmd::Cd, x) > 0.3);
        let stand_rel = kz.early.best(EarlyKind::Stand, false).2;
        let back_rel = kz.early.best(EarlyKind::Back, false).2;
        let crouch_rel = kz.early.best(EarlyKind::Crouch, false).2;
        let dash_rel = kz.early.best(EarlyKind::Dash, false).2;

        let close = c.now.distance_x() < 26.0;

        let proven = |r: f32| r >= 0.6;

        let any_cdc = cd_ok && (proven(stand_rel) || proven(back_rel) || proven(crouch_rel) || proven(dash_rel));

        let rare = if any_cdc { 0.0 } else { 1.0 };

        let tight = c.now.distance_x() < 16.0;
        let w = if forward_ok {
            [if cd_ok && proven(stand_rel) { 0.22 + 0.2 * stand_rel } else { 0.0 }, rare * if close { 0.05 } else { 0.015 }, rare * if behind > 20.0 { 0.07 } else { 0.0 }, rare * if room > 20.0 { 0.03 } else { 0.0 },
             if cd_ok && behind > 35.0 && proven(back_rel) { (0.15 + 0.15 * back_rel) * if tight { 3.0 } else { 1.0 } } else { 0.0 },

             if cd_ok && proven(crouch_rel) { (0.24 + 0.2 * crouch_rel) * if tight { 0.4 } else { 1.0 } } else { 0.0 },

             0.0,
             if cd_ok && room > 42.0 && c.now.distance_x() > 22.0 && proven(dash_rel) { 0.32 + 0.3 * dash_rel } else { 0.0 },

             if c.now.distance_x() > 30.0 && c.now.distance_x() < 60.0 && behind > 25.0 && kz.ctx == Some(ICtx::Stand) { 0.10 } else { 0.0 }]
        } else { [0.0, 0.4, if behind > 20.0 { 0.2 } else { 0.0 }, 0.3, 0.0, 0.0, 0.1, 0.0, 0.0] };

        let mut w = w;
        if zone { for k in [2usize, 4, 6, 7, 8] { w[k] = 0.0; } }
        let total: f32 = w.iter().sum();
        let mut r = rng.f32() * total.max(1e-3);
        let mut kind = 1u8;
        for (i, wi) in w.iter().enumerate() { if r < *wi { kind = i as u8; break; } r -= wi; }
        kz.dance_kind = kind;
        kz.dance_start = frame;

        kz.dance_until = frame + 6 + (rng.f32() * 7.0) as u64;
        if kind == 8 {
            kz.dance_until = frame + 50;

            return react(c, kz, plan, "feinte : double saut nair (temporise)", vec![Step::Hold(plan::FULL_HOLD, BotInput { jump: true, ..n() }), Step::Hold(6, n()),
                         Step::Hold(1, BotInput { jump: true, ..n() }), Step::Hold(2, n()), Step::Hold(2, BotInput { attack: true, ..n() }), Step::Hold(36, n())]);
        }
        if kind == 6 {
            kz.dance_until = frame + 20;

            return react(c, kz, plan, "feinte : grand dash dance", vec![Step::Hold(6, st(1.0, 0.0)), Step::Hold(1, n()), Step::Hold(10, st(-1.0, 0.0)), Step::Hold(2, n())]);
        }
        if matches!(kind, 0 | 4 | 5 | 7) {
            let (k, why) = match kind {
                0 => (EarlyKind::Stand, "feinte : crouch dash cancel"),
                4 => (EarlyKind::Back, "feinte : crouch dash puis backdash"),
                7 => (EarlyKind::Dash, "crouch dash cancel en dash"),
                _ => (EarlyKind::Crouch, "feinte : crouch dash cancel accroupi"),
            };

            if k != EarlyKind::Back || c.now.distance_x() >= BACK_CDC_MIN {
                if let Some(i) = cd_feint(c, kz, plan, k, why) {
                    kz.dance_until = frame + 1;
                    return i;
                }
            }

            kz.dance_kind = 1;
            kz.dance_until = frame + 2;
        }
    }
    match kz.dance_kind {

        0 | 1 | 4 | 5 | 6 | 7 => st(0.0, -1.0),
        2 => {
            if frame == kz.dance_start && behind > 30.0 && forward_ok && kz.ctx == Some(ICtx::Stand) {
                return react(c, kz, plan, "recul : backdash", vec![Step::Hold(1, st(-1.0, 0.0)), Step::Hold(1, n())]);
            }
            if frame < kz.dance_start + 6 { st(-dir * 0.5, 0.0) } else { st(0.0, -1.0) }
        }
        _ => if frame < kz.dance_start + 5 { st(dir * 0.5, 0.0) } else { st(0.0, -1.0) },
    }
}

fn neutral_air(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    let (p, o) = (&c.now.me, &c.now.opponent);
    let dx = o.pos_x - p.pos_x;
    let dy = (o.pos_y + 8.0) - p.pos_y;

    let dodging = o.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR || (o.invuln && !o.in_hitstun());

    let free_ground = o.grounded && o.lag_left == 0 && !o.in_hitstun() && !o.in_shield;

    let under_attack = p.pos_y - o.pos_y > 6.0 && !o.in_hitstun() && (attacking(o.status) || (!o.grounded && o.speed_y > 0.4));
    if dx.abs() < 16.0 && dy.abs() < 18.0 && !dodging {
        let keep = |b: &KCand| b.kills || (!free_ground && !under_attack && !matches!(b.ap, Ap::DoubleJump | Ap::Djc | Ap::Idj));

        if let Some(b) = read_cand(c, kz, &[K::Nair], 6, 2).filter(|b| keep(b)) { return launch(c, kz, plan, &b, "aerial au contact : nair", Some(6)); }
        if let Some(b) = read_cand(c, kz, &[K::Fair, K::Uair], 6, 2).filter(|b| keep(b)) { return launch(c, kz, plan, &b, "aerial au contact", Some(6)); }
        if let Some(b) = read_cand(c, kz, &[K::Bair], 6, 2).filter(|b| b.kills) { return launch(c, kz, plan, &b, "aerial au contact : bair qui tue", Some(6)); }
    }
    let above = p.pos_y - o.pos_y;
    let waiting = o.grounded && o.lag_left == 0 && !o.in_hitstun();
    if waiting && above > 10.0 && dx.abs() < 28.0 && p.speed_y <= 0.5 {
        let s = c.stage;
        let mut away = if dx.abs() < 1.0 { (s.center() - p.pos_x).signum() } else { -dx.signum() };
        let to_edge = if away < 0.0 { p.pos_x - s.edge_left } else { s.edge_right - p.pos_x };
        if to_edge < 15.0 { away = -away; }

        let rel = away * toward(c);

        let frame = c.now.frame_count;
        if frame > kz.juggle_mix.0 + 120 {

            const JNAME: [&str; 4] = ["juggle : airdodge", "juggle : fastfall sans airdodge", "juggle : double saut loin", "juggle : nair en descendant"];
            let opts = [(JNAME[0], if kz.my_airdodge_used { 0.0 } else { 0.40 }), (JNAME[1], 0.22), (JNAME[2], if p.jumps_left > 0 { 0.23 } else { 0.0 }), (JNAME[3], 0.15)];
            let kind = kz.sits.pick(&opts, rng) as u8;
            kz.sits.note(JNAME[kind as usize]);
            let h = match kind { 2 => 18.0 + rng.f32() * 27.0, _ => 6.0 + rng.f32() * 18.0 };
            kz.juggle_mix = (frame, kind, h);
        }
        let (_, kind, h) = kz.juggle_mix;
        if kind == 2 && p.jumps_left > 0 && dx.abs() < 16.0 && above < h + 4.0 && above > h - 4.0 {
            kz.juggle_mix.0 = frame;
            return react(c, kz, plan, "juggle : double saut loin de lui (mixup)", vec![Step::Hold(2, BotInput { jump: true, ..st(rel, 0.0) }), Step::Hold(14, st(rel, 0.0))]);
        }
        if kind == 3 && above < h + 6.0 && dx.abs() < 14.0 && p.speed_y < 0.0 {
            if let Some(i) = try_now(c, kz, plan, &[K::Nair], 6, 2, "juggle : nair en descendant (mixup)") { return i; }
        }
        if kind == 1 && above < 30.0 && p.speed_y < 0.0 {
            return st(rel * toward(c), -1.0);
        }
        if kind != 1 && above < h && dx.abs() < 14.0 && !kz.my_airdodge_used && p.speed_y < 0.0 {
            return react(c, kz, plan, "juggle : airdodge (hauteur tirée)", vec![Step::Hold(2, BotInput { shield: true, ..st(rel * 0.7, -0.4) }), Step::Hold(18, st(rel, 0.0))]);
        }
        if kz.last_reason != Some("juggle : dérive loin de lui") {
            crate::log!("[kazuyabot] f{} juggle : dérive loin de lui (il attend dessous, {:.0} plus bas)", c.now.frame_count, above);
            kz.last_reason = Some("juggle : dérive loin de lui");
        }
        return if dx.abs() > 14.0 { st(away, -1.0) } else { st(away, 0.0) };
    }
    let ff = p.speed_y < -0.2 && !(o.pos_y < p.pos_y && dx.abs() < 14.0);

    let near = dx.abs() < 40.0;
    let s = c.stage;
    let mut side = if dx.abs() < 1.0 { (s.center() - p.pos_x).signum() } else { -dx.signum() };
    let to_edge = if side < 0.0 { p.pos_x - s.edge_left } else { s.edge_right - p.pos_x };
    if to_edge < 15.0 { side = -side; }

    if c.now.frame_count > kz.air_drift_at + 90 || kz.air_drift == 0.0 {
        let r = rng.f32();
        let center = (s.center() - p.pos_x).signum();
        kz.air_drift = if r < 0.55 { side } else if r < 0.85 { center } else if dx.abs() > 20.0 { dx.signum() } else { side };
        kz.air_drift_at = c.now.frame_count;
    }
    let mut dir = kz.air_drift;
    let edge = if dir < 0.0 { p.pos_x - s.edge_left } else { s.edge_right - p.pos_x };
    if edge < 15.0 { dir = -dir; kz.air_drift = dir; }
    let drift = if near { side * 0.7 + dir * 0.3 } else { dir };
    if ff { st(drift.clamp(-1.0, 1.0), -1.0) } else { st(drift.clamp(-1.0, 1.0), 0.0) }
}

fn ledge(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, me_mix: &mut SelfModel, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    let f = c.f;

    {
        let (me, o) = (&f.me, &f.opponent);
        let dx = o.pos_x - me.pos_x;
        let side_out = -(c.stage.center() - me.pos_x).signum();
        if me.at_ledge && f.frame_count <= kz.trump_at + 150 && !o.grounded && !o.at_ledge && dx * side_out > -10.0 && dx.abs() < 35.0
            && o.pos_y - me.pos_y < 25.0 && o.pos_y - me.pos_y > -40.0 {
            kz.trump_at = 0;
            crate::log!("[kazuyabot] f{} ledge trump réussi : drop du rebord > bair sur lui", f.frame_count);
            let to_stage = -side_out;
            *plan = Plan::seq(vec![Step::Hold(2, st(0.0, -1.0)), Step::Hold(1, n()), Step::Hold(2, BotInput { attack: true, ..st(-1.0, 0.0) }),
                                   Step::Hold(18, n())], to_stage, true).allow_offstage();
            return phases::run_plan(plan, c.f).unwrap_or_default();
        }
    }

    let frame = f.frame_count;
    let (me, o) = (&f.me, &f.opponent);
    if frame > kz.my_ledge_last + 3 {
        kz.my_ledge_since = frame;

        let r = rng.f32();
        kz.my_ledge_wait = if r < 0.30 { 1 + (rng.f32() * 6.0) as u32 } else if r < 0.70 { 12 + (rng.f32() * 16.0) as u32 } else { 30 + (rng.f32() * 22.0) as u32 };
    }
    kz.my_ledge_last = frame;
    let hang = frame.saturating_sub(kz.my_ledge_since) as u32;
    let edge_x = if me.pos_x < c.stage.center() { c.stage.edge_left } else { c.stage.edge_right };
    let d_opp = (o.pos_x - edge_x).abs();
    let on_stage = !c.stage.offstage(o.pos_x, o.pos_y);
    let near = on_stage && d_opp < 40.0;

    let covering = near && ((attacking(o.status) && d_opp < 32.0) || (!o.grounded && d_opp < 26.0 && o.pos_y > me.pos_y - 5.0));
    if covering && hang < 60 {
        if kz.last_reason != Some("rebord : il couvre, j'attends") {
            kz.last_reason = Some("rebord : il couvre, j'attends");
            crate::log!("[kazuyabot] f{} rebord : il couvre ({}), je reste pendu jusqu'à la fin de sa couverture", frame, if o.grounded { "coup en cours" } else { "en l'air au-dessus du rebord" });
        }
        return n();
    }
    if near && hang < kz.my_ledge_wait { return n(); }

    if frame < kz.ledge_opt_until { return n(); }
    let to_stage = (c.stage.center() - me.pos_x).signum();
    let opts: Vec<(f32, Vec<Step>)> = vec![
        (0.30, vec![Step::Hold(2, st(0.0, 1.0))]),
        (0.20, vec![Step::Hold(2, BotInput { shield: true, ..n() })]),
        (0.05, vec![Step::Hold(2, BotInput { jump: true, ..n() }), Step::Hold(12, st(to_stage, 0.0))]),
        (0.12, vec![Step::Hold(2, BotInput { attack: true, ..n() })]),

        (0.04, vec![Step::Hold(2, st(-to_stage, -1.0)), Step::Hold(3, n()), Step::Hold(2, BotInput { jump: true, ..st(to_stage, 0.0) }),
                    Step::Hold(16, st(to_stage, 0.0)), Step::Hold(1, BotInput { attack: true, ..n() }), Step::Hold(10, st(to_stage, 0.0))]),
        (0.29, vec![Step::Hold(2, st(0.0, 1.0)), Step::Hold(34, n()), Step::Hold(10, BotInput { shield: true, ..n() })]),
    ];
    let mut weights: Vec<f32> = opts.iter().map(|o| o.0).collect();

    let d_opp = if on_stage && o.grounded {
        let to_ledge = (me.pos_x - o.pos_x).signum() * o.speed_x;
        (d_opp - to_ledge.max(0.0) * (34.0 + kz.latency() as f32)).max(0.0)
    } else { d_opp };
    let he_lags = on_stage && o.grounded && o.lag_left > 10 && attacking(o.status);
    if !on_stage || d_opp >= 45.0 {

        weights[0] *= 2.0; weights[5] *= 0.5; weights[3] *= 0.2;
    } else if d_opp < 14.0 {

        weights[1] *= 2.4; weights[3] *= 1.8; weights[0] *= if o.grounded && o.lag_left == 0 { 0.0 } else { 0.5 }; weights[5] *= 0.5; weights[2] *= 0.3; weights[4] *= 0.3;
    } else if d_opp < 24.0 {

        weights[5] *= 1.6; weights[3] *= 1.3; weights[1] *= 0.9; weights[0] *= 0.7; weights[2] *= 0.2; weights[4] *= 0.2;
    } else {

        weights[1] *= 0.15; weights[0] *= 1.3; weights[5] *= 1.4; weights[3] *= 0.5;
    }

    if he_lags { weights[0] *= 3.0; if d_opp < 16.0 { weights[3] *= 2.5; } weights[5] *= 0.4; }

    if !on_stage || d_opp > 20.0 { weights[3] = 0.0; }

    let cant_block = on_stage && o.grounded && attacking(o.status) && o.lag_left >= 20 && d_opp <= 18.0;
    if !cant_block { weights[3] = 0.0; } else { weights[3] = weights[3].max(0.9); }
    weights.push(0.0);
    let idx = me_mix.ledge.choose(&weights, op.adaptivity(), rng).min(opts.len() - 1);
    let names = ["relevé", "roll", "saut", "attaque", "lâcher + double saut", "relevé puis bouclier"];
    crate::log!("[kazuyabot] f{} rebord -> {} (pendu {} f, lui à {:.0} du bord{})", frame, names[idx], hang, d_opp, if he_lags { ", dans le lag de sa couverture" } else { "" });
    kz.sits.note(match idx { 0 => "rebord : relevé", 1 => "rebord : roll", 2 => "rebord : saut", 3 => "rebord : attaque", 4 => "rebord : lâcher + double saut", _ => "rebord : relevé puis bouclier" });
    kz.commit = None;
    kz.ledge_opt_until = frame + 4 + kz.latency() as u64 + 4;
    *plan = Plan::absolute(opts[idx].1.clone(), false).allow_offstage().replan_on_hit();
    n()
}

fn ledge_trap(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    let f = c.f;
    let s = c.stage;
    let o = &f.opponent;
    let frame = f.frame_count;
    let d = s.nearest_edge_dir(o.pos_x);
    let edge_x = if d < 0.0 { s.edge_left } else { s.edge_right };
    let since = *kz.ledge_since.get_or_insert(frame);
    let hang = frame.saturating_sub(since);
    let p = &f.me;
    kz.last_ledge_seen = frame;

    if frame >= kz.ledge_spot_until {

        let roll = if kz.ledge_roll_d > 5.0 { kz.ledge_roll_d } else { 30.0 };
        let spots = [roll + 2.0, roll + 4.0, roll + 6.0];
        kz.ledge_spot = spots[((rng.f32() * spots.len() as f32) as usize).min(spots.len() - 1)];

        for alt in spots.iter() {
            if !kz.sits.bad_now(&format!("place à {:.0} du bord", kz.ledge_spot)) { break; }
            kz.ledge_spot = *alt;
        }

        let lp = op.ledge.probabilities();
        if op.ledge.samples >= 4 {
            let k = (0..5).max_by(|a, b| lp[*a].total_cmp(&lp[*b])).unwrap_or(1);
            if lp[k] >= 0.35 {
                if save_for_kill(&op.ledge, o.percent, 85.0) {
                    if frame >= kz.ledge_hab_log + 300 { kz.ledge_hab_log = frame; crate::log!("[kazuyabot] f{} ledgetrap : il fait souvent « {} » mais il change dès qu'il est puni : je garde l'info pour quand elle tuera ({:.0} %)", frame, crate::brain::opponent_model::habit_label(crate::brain::opponent_model::Which::Ledge, k).1, o.percent); }
                } else {
                    kz.ledge_spot = match k { 0 => 16.0, 1 => roll + 2.0, 2 => 15.0, 3 => 25.0, _ => 20.0 };
                    if frame >= kz.ledge_hab_log + 300 { kz.ledge_hab_log = frame; crate::log!("[kazuyabot] f{} ledgetrap : il fait surtout « {} » ({:.0} %) : je me place à {:.0} du bord pour le couvrir", frame, crate::brain::opponent_model::habit_label(crate::brain::opponent_model::Which::Ledge, k).1, lp[k] * 100.0, kz.ledge_spot); }
                }
            }
        }

        kz.ledge_spot = kz.ledge_spot.max(24.0);
        let lbl = format!("place à {:.0} du bord", kz.ledge_spot);
        kz.sits.note(&lbl);
        if hang > 90 { kz.ledge_spot = roll + 2.0; }
        kz.ledge_spot_until = frame + 90 + (rng.f32() * 60.0) as u64;
    }
    let target = edge_x - d * kz.ledge_spot;
    let _ = op;

    if o.at_ledge && !o.invuln && c.mu.kazuyamishima.du_ledge_hits == 1 && hang > 2 {
        if let Some(i) = try_now(c, kz, plan, &[K::Du], 30, 4, "ledge trap : dragon uppercut sur lui pendu (intangibilité finie)") { return i; }
    }
    if (target - p.pos_x).abs() > 6.0 { return move_to(c, kz, plan, target, "placement au rebord"); }

    let face = (edge_x - p.pos_x).signum();
    if p.facing * face < 0.0 && p.grounded && busy(p) == 0 { return st(face * 0.3, 0.0); }

    let dist_edge = (edge_x - p.pos_x).abs();

    if hang == 0 { kz.ledge_grabs = kz.ledge_grabs.wrapping_add(1); }
    if o.at_ledge && p.grounded && busy(p) == 0 && dist_edge < 40.0 && frame >= kz.trump_at + 240 && hang <= 3 && kz.ledge_grabs % 2 == 0
        && !kz.sits.bad_now("ledge trump > drop > bair") {
        kz.trump_at = frame;
        kz.sits.note("ledge trump > drop > bair");
        let run = (dist_edge / 1.4) as u32 + 3;
        crate::log!("[kazuyabot] f{} LEDGE TRUMP : je cours au bord, je tombe et je reprends le rebord sous lui (puis drop > bair)", frame);
        kz.commit = None;
        *plan = Plan::seq(vec![Step::Hold(run, st(1.0, 0.0)), Step::Hold(12, st(-1.0, -0.6))], face, false).allow_offstage();
        return phases::run_plan(plan, c.f).unwrap_or_default();
    }

    if frame >= kz.ledge_feint_at && p.grounded && busy(p) == 0 && (o.invuln || hang > 90) {
        const FEINTS: [&str; 5] = ["ledgetrap : pas vers le rebord puis retour", "ledgetrap : accroupi (appâte son attaque de relevé)",
                                   "ledgetrap : recul", "ledgetrap : bouclier bref", "ledgetrap : pause (EWGF prêt)"];
        let r = rng.f32();
        let mut k = (r * 5.0) as usize % 5;
        if k as u8 == kz.ledge_feint_last { k = (k + 1 + (rng.f32() * 3.0) as usize) % 5; }
        if kz.sits.bad_now(FEINTS[k]) { k = (k + 2) % 5; }
        kz.ledge_feint_last = k as u8;
        kz.ledge_feint_at = frame + if hang > 90 { 40 + (rng.f32() * 30.0) as u64 } else { 16 + (rng.f32() * 14.0) as u64 };
        kz.sits.note(FEINTS[k]);
        let steps = match k {
            0 => vec![Step::Hold(3, st(1.0, 0.0)), Step::Hold(4, st(-1.0, 0.0)), Step::Hold(1, n())],
            1 => vec![Step::Hold(7, st(0.0, -1.0)), Step::Hold(1, n())],
            2 => vec![Step::Hold(4, st(-1.0, 0.0)), Step::Hold(1, n()), Step::Hold(3, st(1.0, 0.0))],
            3 => vec![Step::Hold(5, BotInput { shield: true, ..n() }), Step::Hold(1, n())],
            _ => vec![Step::Hold(6, n())],
        };

        kz.commit = None;
        *plan = Plan::seq(steps, face, false).replan_on_hit();
        if kz.last_reason != Some(FEINTS[k]) { crate::log!("[kazuyabot] f{} {}", frame, FEINTS[k]); kz.last_reason = Some(FEINTS[k]); }
        return phases::run_plan(plan, c.f).unwrap_or_default();
    }
    n()
}

fn edgeguard(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    let f = c.f;
    let s = c.stage;
    let o = &f.opponent;
    let p = &f.me;
    let frame = f.frame_count;
    let d = s.nearest_edge_dir(o.pos_x);
    let edge_x = if d < 0.0 { s.edge_left } else { s.edge_right };
    kz.ledge_since = None;
    kz.last_ledge_seen = frame;
    let helpless = o.status == *FIGHTER_STATUS_KIND_FALL_SPECIAL;
    let no_jump = o.jumps_left <= 0;
    let burned = helpless || (no_jump && (kz.opp_used_upb || kz.opp_used_airdodge));
    let low = o.pos_y < -12.0;

    let live = o.lag_left > 0 && !o.in_hitstun()
        && ([*FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_HI, *FIGHTER_STATUS_KIND_SPECIAL_LW].contains(&o.status) || own_special(o.status))
        && crate::brain::movedb::lookup(c.opp_moves, o.motion).map_or(false, |m| o.motion_frame <= m.last as f32 + 1.0);
    if live && p.grounded && !p.in_hitstun() && busy(p) == 0 && kz.commit.is_none() && (o.pos_x - p.pos_x).abs() < 60.0 {
        if kz.last_reason != Some("edgeguard : son spécial est actif, hors de portée") {
            crate::log!("[kazuyabot] f{} edgeguard : son spécial de retour est actif (hitbox{}) : je n'attaque pas dedans, je me tiens à 26 du bord et je punis la suite",
                        frame, if o.speed_y > 1.0 { ", il monte" } else { "" });
            kz.sits.note("edgeguard : attendre la fin de son spécial");
        }
        return move_to(c, kz, plan, edge_x - d * 26.0, "edgeguard : son spécial est actif, hors de portée");
    }

    if o.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR && p.grounded && !p.in_hitstun() && busy(p) == 0 && kz.commit.is_none() {
        let t = if o.speed_y < -0.05 && o.pos_y > 0.0 { (o.pos_y / -o.speed_y).min(40.0) } else { 12.0 };
        let land_x = (o.pos_x + o.speed_x * t).clamp(s.edge_left, s.edge_right);
        let target = (land_x - d * 13.0).clamp(s.edge_left + 8.0, s.edge_right - 8.0);
        if kz.last_reason != Some("edgeguard : son airdodge, je punis l'atterrissage") {
            crate::log!("[kazuyabot] f{} edgeguard : il revient en AIRDODGE (intangible) : aucun coup dedans, je me place à 13 de son atterrissage (x{:.0}) et je punis son lag", frame, land_x);
            kz.sits.note("edgeguard : punir l'atterrissage de son airdodge");
        }
        return move_to(c, kz, plan, target, "edgeguard : son airdodge, je punis l'atterrissage");
    }

    let net_stay = net_rules(kz) && !helpless;
    if p.grounded && kz.wings_ok && (burned || no_jump || low) && !net_stay {
        let why = if helpless { "edgeguard hors scène : il est en chute spéciale" }
            else if burned { "edgeguard hors scène : plus de saut, options grillées" }
            else { "edgeguard hors scène : plus de saut, il doit remonter" };

        let aer: Vec<K> = [K::Nair, K::Bair, K::Fair, K::Uair].iter().copied().filter(|k| !kz.sits.bad_now(data::get(*k).name)).collect();
        let aer = if aer.is_empty() { vec![K::Nair, K::Bair, K::Fair, K::Uair] } else { aer };

        let no_uair: Vec<K> = aer.iter().copied().filter(|k| *k != K::Uair).collect();

        let out_far = (o.pos_x - edge_x).abs() > 35.0 || o.pos_y < -10.0;

        let ok_hit = |cd: &KCand| cd.mv != K::Dair && o.pos_y > -30.0
            && (cd.kills || (cd.mv == K::Fair && (!burned || out_far)) || (out_far && cd.mv == K::Bair));
        let first = read_cand(c, kz, &no_uair, 26, 10).filter(|cd| ok_hit(cd));
        let cand = match first {
            Some(f) => Some(f),
            None => read_cand(c, kz, &aer, 26, 10).filter(|cd| ok_hit(cd)),
        };
        if let Some(cand) = cand {
            return launch(c, kz, plan, &cand, why, Some(26));
        }
        if burned && frame >= kz.last_reason_at_burned + 60 {
            kz.last_reason_at_burned = frame;
            crate::log!("[kazuyabot] f{} edgeguard : il n'a plus d'options de retour : je ne le touche pas (un coup qui ne tue pas lui rendrait son up B), il tombe", frame);
        }
        if burned && o.pos_y < -5.0 { return n(); }

        let target = edge_x - d * if burned { 4.0 } else { 20.0 };
        return move_to(c, kz, plan, target, "edgeguard : au bord, il n'a plus d'options");
    }

    let dxl = (o.pos_x - edge_x).abs();
    if p.grounded && busy(p) == 0 && !o.grounded && !o.invuln && o.pos_y < -2.0 && o.pos_y > -50.0 && o.speed_y > 0.4 && dxl < 18.0
        && (p.pos_x - edge_x).abs() < 22.0 && frame >= kz.two_frame_at + 60 {
        let eta = ((-o.pos_y - 4.0).max(0.0) / o.speed_y) as u32;
        if (15..=18).contains(&eta) {
            kz.two_frame_at = frame;
            crate::log!("[kazuyabot] f{} 2-frame : dsmash sur sa prise du rebord (il y sera dans ~{} f)", frame, eta);
            *plan = Plan::Idle;
            return BotInput { cstick_y: -127, smash: true, ..n() };
        }
    }

    let far_out = (o.pos_x - edge_x) * d > 45.0 && o.pos_y > -20.0;
    if far_out && p.grounded && busy(p) == 0 && (p.pos_x - edge_x).abs() < 30.0 && frame >= kz.blaster_at + 90 {
        kz.blaster_at = frame;
        let dir = (o.pos_x - p.pos_x).signum();
        let mut steps = Vec::new();
        if p.facing * dir < 0.0 { steps.push(Step::Hold(2, BotInput::stick(dir * 0.35, 0.0))); steps.push(Step::Hold(1, n())); }
        steps.push(Step::Hold(1, BotInput { special: true, ..n() }));
        steps.push(Step::Hold(30, n()));
        *plan = Plan::absolute(steps, false);
        crate::log!("[kazuyabot] f{} edgeguard : Devil Blaster sur son retour de loin (à {:.0} du bord, comme un joueur pro)", frame, (o.pos_x - edge_x).abs());
        return phases::run_plan(plan, c.f).unwrap_or_default();
    }

    let rp = op.recovery.probabilities();
    let back = if op.recovery.samples >= 3 && rp[0] >= 0.45 { 32.0 } else if op.recovery.samples >= 3 && rp[1] + rp[2] >= 0.7 { 16.0 } else { 20.0 };
    let target = edge_x - d * back;
    if (target - p.pos_x).abs() > 6.0 {
        return move_to(c, kz, plan, target, if back > 30.0 { "edgeguard : il revient souvent haut : je couvre son atterrissage sur la scène" }
            else if back < 18.0 { "edgeguard : il revient souvent par le rebord / bas : près du bord (2-frame, ledgetrap)" } else { "placement pour l'edgeguard (à distance de ses options)" });
    }

    if kz.ctx == Some(ICtx::Step) { return cd_ride(c, kz, false); }

    if !no_jump && p.grounded && busy(p) == 0 && !o.grounded && (o.pos_x - edge_x).abs() < 70.0 && frame >= kz.scare_at {
        kz.scare_at = frame + 90 + (rng.f32() * 60.0) as u64;
        kz.sits.note("edgeguard : petit saut pour lui faire peur");
        crate::log!("[kazuyabot] f{} edgeguard : il a encore son saut : petit saut au bord pour lui faire peur (qu'il grille son saut / airdodge)", frame);
        return react(c, kz, plan, "edgeguard : faire peur", vec![Step::Hold(1, BotInput { jump: true, ..n() }), Step::Hold(30, n())]);
    }
    space_dance(c, kz, plan, rng, false)
}

fn disadvantage(c: &Ctx, kz: &mut KzBrain, op: &OpponentModel, me_mix: &mut SelfModel, plan: &mut Plan, rng: &mut Rng) -> BotInput {
    let f = c.f;
    let me = &f.me;
    let s = c.stage;
    if me.in_hitstun() {
        if let Some(i) = hitstun_exit(c, kz, op, me_mix, rng) { return i; }
        return st((s.center() - me.pos_x).signum(), 0.0);
    }
    if s.offstage(me.pos_x, me.pos_y) { return recover(c, kz); }

    let o = &f.opponent;
    let base_away = -toward(c);
    let behind_him = { let x = o.pos_x - base_away * 25.0; x > s.edge_left + 10.0 && x < s.edge_right - 10.0 };
    let cross_ok = (o.pos_x - me.pos_x).abs() < 22.0 && me.pos_y - o.pos_y > 14.0 && behind_him;
    let to_edge = if base_away < 0.0 { me.pos_x - s.edge_left } else { s.edge_right - me.pos_x };
    let roll = rng.f32();
    let away = if cross_ok && roll < 0.3 { -base_away } else if roll < 0.45 || to_edge < 20.0 { if to_edge < 20.0 { -base_away * 0.5 } else { 0.0 } } else { base_away };

    let away = if away.abs() < 0.1 { if to_edge < 20.0 { -base_away } else { base_away } } else { away.signum() };
    let zig = away;

    let pre = me_mix.exit_buffered.take();

    if pre.is_none() && (o.pos_x - me.pos_x).abs() > 35.0 && me.speed_y <= 0.0 {
        let home = (s.center() - me.pos_x).signum();
        *plan = Plan::absolute(vec![Step::Hold(1, st(home, 0.0)), Step::Hold(10, st(home, -1.0))], false).replan_on_hit();
        return phases::run_plan(plan, f).unwrap_or_default();
    }
    let i = match pre { Some((i, _)) => i, None => me_mix.landing.choose(&landing_prior(c), op.adaptivity(), rng) };
    let done = pre.is_some() && matches!(i, 2 | 4 | 5);

    let floor = c.world().floor_at(me.pos_x, me.pos_y).unwrap_or(0.0);

    let ad_h = 8.0 + rng.f32() * 16.0;
    let ad_wait = frames_to_y(me.pos_y, me.speed_y, floor + ad_h).min(40).saturating_sub(1);
    let steps = match i {
        0 => vec![Step::Hold(12, st(away, 0.0)), Step::Hold(18, st(zig, 0.0))],
        1 => vec![Step::Hold(6, st(away, 0.0)), Step::Hold(20, st(zig, -1.0))],
        2 if done => vec![Step::Hold(20, st(away, 0.0))],
        2 => vec![Step::Hold(ad_wait.max(1), st(away, 0.0)), Step::Hold(2, BotInput { shield: true, ..st(away, -0.3) }), Step::Hold(20, st(away, 0.0))],
        3 => vec![Step::Hold(ad_wait.max(4), st(away, 0.0)), Step::Hold(2, BotInput { shield: true, ..st(away * 0.7, -0.7) }), Step::Hold(16, st(away, 0.0))],
        4 if done => vec![Step::Hold(10, st(away, -1.0))],
        4 => vec![Step::Hold(1, BotInput { attack: true, ..n() }), Step::Hold(10, st(away, -1.0))],
        _ if done => vec![Step::Hold(12, st(away, 0.0))],
        _ => vec![Step::Hold(2, BotInput { jump: true, ..st(away, 0.0) }), Step::Hold(12, st(away, 0.0))],
    };
    *plan = Plan::absolute(steps, false).replan_on_hit();
    phases::run_plan(plan, f).unwrap_or_default()
}

fn air_threat(c: &Ctx, kz: &KzBrain) -> Option<f32> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if o.in_hitstun() || o.frozen || o.is_held() || o.is_lying() { return None; }
    let dx = (o.pos_x - me.pos_x).abs();
    let dy = (o.pos_y - me.pos_y).abs();
    if let Some((ma, fa)) = kz.took_last {
        if frame <= fa + 60 && dx < 45.0 && dy < 45.0 && (attacking(o.status) || o.lag_left > 0) {
            if let Some(ch) = kz.hit_chains.iter().find(|x| x.0 == kz.opp_name && x.1 == ma) {
                let eta = (fa + ch.2 as u64) as i64 - frame as i64;
                if (0..=30).contains(&eta) { return Some(eta as f32); }
            }
        }
    }
    if !(attacking(o.status) && o.lag_left > 0) { return None; }
    let m = crate::brain::movedb::lookup(c.opp_moves, o.motion)?;
    if o.motion_frame > m.last as f32 + 1.0 { return None; }
    let before = (m.first as f32 - o.motion_frame).max(0.0);
    let toward_me = (me.pos_x - o.pos_x).signum();
    let travel = (o.speed_x * toward_me).max(0.0) * before + (o.speed_y * (me.pos_y - o.pos_y).signum()).max(0.0) * before * 0.5;
    if dx - travel < 22.0 && dy < 26.0 { Some(before) } else { None }
}

#[derive(Clone, Copy)]
pub struct Dunk {

    pub t_dunk: f32,

    pub dir: f32,

    pub x0: f32, pub y0: f32,

    pub rise: Option<(f32, f32, f32, f32)>,
}

const DUNK_RISE: [u64; 4] = [0x1311716a97, 0x1521fc3211, 0xab6928cf2, 0xc701f4d5d];
const DUNK_FALL: [u64; 3] = [0xe46c0e666, 0x11b7bf50dd, 0x13ed66eae2];

fn dunk_travel(k: f32) -> (f32, f32) {
    let seg = |a: f32, b: f32| (k.min(b) - a).max(0.0);
    let (s0, s1, s2, s3) = (seg(0.0, 5.0), seg(5.0, 10.0), seg(10.0, 15.0), seg(15.0, 60.0));
    (2.2 * s0 + 2.1 * s1 + 1.9 * s2 + 0.8 * s3, -3.9 * s0 - 3.0 * s1 - 2.2 * s2 - 1.8 * s3)
}
pub fn power_dunk(c: &Ctx) -> Option<Dunk> {
    if !c.mu.name.eq_ignore_ascii_case("terry") { return None; }
    let o = &c.now.opponent;
    if o.in_hitstun() || o.is_held() { return None; }
    let m = o.motion_frame;
    let dir = if o.speed_x.abs() > 0.3 { o.speed_x.signum() } else if o.facing >= 0.0 { 1.0 } else { -1.0 };
    if DUNK_FALL.contains(&o.motion) && !o.grounded {
        let (tx, ty) = dunk_travel(m.max(0.0));
        return Some(Dunk { t_dunk: -m.max(0.0), dir, x0: o.pos_x - dir * tx, y0: o.pos_y - ty, rise: None });
    }
    if DUNK_RISE.contains(&o.motion) {
        let left = if o.lag_left > 0 { o.lag_left as f32 + 1.0 } else { (28.0 - m).max(1.0) };
        let (rx, ry) = (15.0 * (-(m - 1.0).max(0.0) / 11.0).exp(), 23.5 * (-(m - 1.0).max(0.0) / 4.5).exp());
        let rise = (m <= 8.0).then(|| (0.0, 8.0 - m, o.pos_x, o.pos_y));
        return Some(Dunk { t_dunk: left, dir, x0: o.pos_x + dir * rx, y0: o.pos_y + ry, rise });
    }

    let start = (o.status == *FIGHTER_STATUS_KIND_SPECIAL_LW || o.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_5) && m < 8.0 && o.speed_y < 1.5 && o.lag_left <= 8;
    if start {
        let wait = o.lag_left as f32 + 1.0;
        return Some(Dunk { t_dunk: wait + 27.0, dir, x0: o.pos_x + dir * 18.0, y0: o.pos_y + 30.0, rise: Some((wait, wait + 8.0, o.pos_x + dir * 3.0, o.pos_y + 6.0)) });
    }
    None
}

pub fn dunk_hits(d: &Dunk, kp: &dyn Fn(f32) -> (f32, f32)) -> Option<f32> { dunk_hits_pad(d, kp, 0.0) }

pub fn dunk_hits_pad(d: &Dunk, kp: &dyn Fn(f32) -> (f32, f32), pad: f32) -> Option<f32> {
    for step in 0..=46 {
        let t = step as f32;
        let (kx, ky) = kp(t);
        if let Some((a, b, rx, ry)) = d.rise {
            if t >= a && t <= b {

                let (tx, ty) = (rx + d.dir * 2.0 * (t - a), ry + 4.0 * (t - a));
                let fwd = (kx - tx) * d.dir;
                if (-6.0..=16.0).contains(&fwd) && (-10.0..=14.0).contains(&(ky - ty)) { return Some(t); }
            }
        }
        let k = t - d.t_dunk;
        if (2.0..=30.0).contains(&k) {
            let (ax, ay) = dunk_travel(k);
            let (tx, ty) = (d.x0 + d.dir * ax, d.y0 + ay);
            let fwd = (kx - tx) * d.dir;

            if (-5.0..=20.0 + pad).contains(&fwd) && (ky - ty).abs() <= 14.0 + pad { return Some(t); }
        }
    }
    None
}

pub fn dunk_landing(d: &Dunk, floor: f32) -> Option<(f32, f32)> {
    (0..70).map(|k| k as f32).find_map(|k| { let (ax, ay) = dunk_travel(k); (d.y0 + ay <= floor).then(|| (k, d.x0 + d.dir * ax)) })
}

fn dunk_ground(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    if !me.grounded || me.in_hitstun() || me.is_held() || busy(me) > 0 || me.shield_stun { return None; }
    let d = power_dunk(c)?;
    if (o.pos_x - me.pos_x).abs() > 80.0 { return None; }
    let frame = c.now.frame_count;
    let (kl, xl) = dunk_landing(&d, me.pos_y)?;
    let t_land = d.t_dunk + kl;
    if xl < c.stage.edge_left - 4.0 || xl > c.stage.edge_right + 4.0 { return None; }
    let ahead = d.dir;

    let start = kz.latency() as f32 + 2.0 + if me.in_shield { 11.0 } else { 0.0 };
    let (x0, y0) = (me.pos_x, me.pos_y);
    let run_to = |tx: f32, t: f32| -> (f32, f32) { let dist = tx - x0; (x0 + dist.signum() * ((t - start).max(0.0) * 1.5).min(dist.abs()), y0) };
    let in_stage = |x: f32| x > c.stage.edge_left + 8.0 && x < c.stage.edge_right - 8.0;
    let safe_to = |tx: f32| in_stage(tx) && dunk_hits_pad(&d, &|t| run_to(tx, t), 3.0).is_none();
    let here_safe = dunk_hits_pad(&d, &|_t| (x0, y0), 3.0).is_none();
    let kept = (kz.dunk_side.0 + 3 >= frame && kz.dunk_side.1.is_finite() && kz.dunk_side.1 != 0.0).then_some(kz.dunk_side.1).filter(|x| safe_to(*x));

    let target = kept.or_else(|| [-4.0f32, -7.0, -10.0, -14.0].iter().map(|k| d.x0 + ahead * k).chain([27.0f32, 31.0].iter().map(|k| xl + ahead * k)).find(|x| safe_to(*x)));
    let Some(tx) = target else {

        if !here_safe { return None; }
        kz.dunk_side = (frame, 0.0);
        kz.last_reason = Some("à l'abri de son Power Dunk : j'attends son atterrissage");
        *plan = Plan::Idle;
        kz.commit = None;
        return Some(n());
    };
    if kept.is_none() {
        crate::log!("[kazuyabot] f{} POWER DUNK : il atterrit à x{:.0} dans {:.0} f ({}) : je me place à x{:.0} ({}), pas de bouclier, puis je punis son atterrissage",
                    frame, xl, t_land.max(0.0), if here_safe { "il ne me toucherait pas ici" } else { "il me toucherait ici" }, tx,
                    if (tx - xl) * ahead < 0.0 { "derrière lui" } else { "au-delà de sa portée" });
        kz.sits.note("se placer derrière son Power Dunk");
    }
    kz.dunk_side = (frame, tx);
    kz.last_reason = Some("je me place pour punir son Power Dunk");
    *plan = Plan::Idle;
    kz.commit = None;

    let dx = tx - (me.pos_x + me.speed_x * kz.lat_extra() as f32);
    Some(if dx.abs() < 1.0 { n() } else { st(dx.signum(), 0.0) })
}

fn kz_fall(me: &crate::game_state::FighterSnapshot, t: f32) -> (f32, f32) {
    let (mut y, mut vy) = (me.pos_y, me.speed_y);
    let n = t as u32;
    for _ in 0..n { vy = if vy < -1.7 { vy } else { (vy - 0.108).max(-1.7) }; y += vy; }
    (me.pos_x + me.speed_x * t, y)
}
fn kz_dj(me: &crate::game_state::FighterSnapshot, lat: f32, t: f32) -> (f32, f32) {
    let start = lat + 4.0;
    if t <= start { return kz_fall(me, t); }
    let (x0, y0) = kz_fall(me, start);
    let u = t - start;
    (x0 + me.speed_x * u, y0 + 2.13 * u - 0.054 * u * u)
}

fn dunk_defense(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let me = &c.now.me;
    let frame = c.now.frame_count;
    if me.grounded || me.at_ledge || me.in_hitstun() || me.in_hitlag || me.is_held() { return None; }
    if me.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR || me.status == *FIGHTER_STATUS_KIND_ATTACK_AIR || attacking(me.status)
        || me.status == *FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_RISE { return None; }
    if kz.commit.is_some() || matches!(plan, Plan::Running { is_combo: true, .. }) || frame < kz.air_def_at + 30 { return None; }
    let d = power_dunk(c)?;
    let lat = kz.latency() as f32;
    let eta = dunk_hits(&d, &|t| kz_fall(me, t))?;
    let off = c.stage.offstage(me.pos_x, me.pos_y);
    let to_stage = (c.stage.center() - me.pos_x).signum();

    let low_off = off && me.pos_y < 15.0;
    if !kz.my_airdodge_used && !low_off {

        if eta > lat + 6.0 { return None; }
        kz.air_def_at = frame;
        crate::log!("[kazuyabot] f{} POWER DUNK : il me toucherait dans {:.0} f ({} dans {:.0} f, lui à {:+.0},{:+.0}) : AIRDODGE{}", frame, eta,
                    if d.t_dunk > 0.0 { "sa descente part" } else { "sa descente est partie" }, d.t_dunk.max(0.0), c.now.opponent.pos_x - me.pos_x, c.now.opponent.pos_y - me.pos_y,
                    if off { " (hors de la scène : dérive vers la scène ensuite)" } else { "" });
        kz.sits.note("airdodge sur son Power Dunk");
        kz.last_reason = Some("airdodge sur son Power Dunk");
        *plan = Plan::absolute(vec![Step::Hold(3, BotInput { shield: true, ..n() }), Step::Hold(16, st(if off { to_stage } else { 0.0 }, 0.0))], false).allow_offstage().replan_on_hit();
        return phases::run_plan(plan, c.f);
    }
    if me.jumps_left > 0 && eta <= lat + 12.0 && dunk_hits(&d, &|t| kz_dj(me, lat, t)).is_none() {
        kz.air_def_at = frame;
        crate::log!("[kazuyabot] f{} POWER DUNK : il me toucherait dans {:.0} f, airdodge déjà pris : double saut (sa trajectoire passe au-dessus)", frame, eta);
        kz.sits.note("double saut sur son Power Dunk");
        kz.last_reason = Some("double saut sur son Power Dunk");
        *plan = Plan::absolute(vec![Step::Hold(2, BotInput { jump: true, ..st(if off { to_stage } else { 0.0 }, 0.0) }), Step::Hold(10, st(if off { to_stage } else { 0.0 }, 0.0))], false).allow_offstage().replan_on_hit();
        return phases::run_plan(plan, c.f);
    }
    None
}

fn dunk_guard(c: &Ctx, kz: &mut KzBrain, i: BotInput) -> BotInput {
    if !i.jump { return i; }
    let me = &c.now.me;
    if me.grounded || me.jumps_left == 0 { return i; }
    let Some(d) = power_dunk(c) else { return i };
    let lat = kz.latency() as f32;
    let forced = me.pos_y < -45.0 || (!kz.wings_ok && me.pos_y < -15.0);
    let dj_hit = dunk_hits(&d, &|t| kz_dj(me, lat, t)).is_some();
    let fall_hit = dunk_hits(&d, &|t| kz_fall(me, t)).is_some();

    let hold = (dj_hit && !fall_hit) || (fall_hit && !kz.my_airdodge_used);
    if forced || !hold { return i; }
    if kz.last_recovery != Some("double saut retenu : il monterait dans son Power Dunk") {
        kz.last_recovery = Some("double saut retenu : il monterait dans son Power Dunk");
        crate::log!("[kazuyabot] f{} recovery : double saut retenu : il monterait dans son Power Dunk (hauteur {:.0}) : j'attends qu'il soit passé", c.now.frame_count, me.pos_y);
    }
    BotInput { jump: false, ..i }
}

fn air_defense(c: &Ctx, kz: &mut KzBrain, plan: &mut Plan) -> Option<BotInput> {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let frame = c.now.frame_count;
    if me.grounded || me.at_ledge || me.in_hitstun() || me.in_hitlag || me.is_held() { return None; }
    if kz.commit.is_some() || matches!(plan, Plan::Running { is_combo: true, .. }) || frame < kz.air_def_at + 30 { return None; }

    if matches!(plan, Plan::Running { .. }) && frame <= kz.last_hit_at + 120 { return None; }
    if frame <= kz.btn_sent_at + kz.latency() as u64 + 2 { return None; }

    if me.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR || me.status == *FIGHTER_STATUS_KIND_ATTACK_AIR || attacking(me.status)
        || me.status == *FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_RISE { return None; }
    let eta = air_threat(c, kz)?;
    let lat = kz.latency() as f32;
    let off = c.stage.offstage(me.pos_x, me.pos_y);

    if off && (me.pos_y < 10.0 || me.jumps_left == 0) { return None; }
    let away = if (me.pos_x - o.pos_x).abs() < 1.0 { (c.stage.center() - me.pos_x).signum() } else { (me.pos_x - o.pos_x).signum() };
    let to_edge = if away < 0.0 { me.pos_x - c.stage.edge_left } else { c.stage.edge_right - me.pos_x };

    let floor = { let w = c.world(); w.plats[..w.n_plats.min(4)].iter().filter(|p| p.0 <= me.pos_y + 1.0 && me.pos_x >= p.1 && me.pos_x <= p.2).map(|p| p.0).fold(0.0f32, f32::max) };
    let low = !off && me.pos_y - floor < 18.0;

    if !kz.my_airdodge_used && !low && eta >= 2.0 + lat && eta <= 12.0 + lat {
        kz.air_def_at = frame;
        let (x, y) = if off { (0.0, 0.0) } else if to_edge < 18.0 { (0.0, 0.0) } else { (away * 0.8, 0.0) };
        crate::log!("[kazuyabot] f{} désavantage : son coup arrive dans {:.0} f (lui à {:+.0},{:+.0}) : AIRDODGE {}", frame, eta, o.pos_x - me.pos_x, o.pos_y - me.pos_y,
                    if off { "sur place (hors de la scène, double saut en réserve)" } else if to_edge < 18.0 { "sur place (bord proche)" } else { "loin de lui, à l'horizontale" });
        kz.sits.note("désavantage : airdodge sur son coup");
        kz.last_reason = Some("désavantage : airdodge sur son coup");
        *plan = Plan::absolute(vec![Step::Hold(2, BotInput { shield: true, ..st(x, y) }), Step::Hold(14, st(x, 0.0))], false).allow_offstage().replan_on_hit();
        return phases::run_plan(plan, c.f);
    }
    if kz.my_airdodge_used && me.jumps_left > 0 && eta >= 4.0 + lat && eta <= 14.0 + lat && !off {
        kz.air_def_at = frame;
        let x = if to_edge < 18.0 { -away } else { away };
        crate::log!("[kazuyabot] f{} désavantage : son coup arrive dans {:.0} f, airdodge déjà utilisé : double saut loin de lui", frame, eta);
        kz.sits.note("désavantage : double saut sur son coup");
        kz.last_reason = Some("désavantage : double saut sur son coup");
        *plan = Plan::absolute(vec![Step::Hold(2, BotInput { jump: true, ..st(x, 0.0) }), Step::Hold(14, st(x, 0.0))], false).replan_on_hit();
        return phases::run_plan(plan, c.f);
    }
    None
}

fn landing_prior(c: &Ctx) -> [f32; 6] {
    let (me, o) = (&c.f.me, &c.f.opponent);
    [1.0, if c.mu.strong_juggle { 1.3 } else { 0.9 }, 1.0, 0.6, nair_exit_prior(o.pos_x - me.pos_x, me.pos_y - o.pos_y),
     if me.speed_y < 0.0 && me.jumps_left > 0 { 0.6 } else { 0.0 }]
}

pub(crate) fn nair_exit_prior(dx: f32, above: f32) -> f32 {
    if dx.abs() < 16.0 && above > 6.0 { 0.1 } else { 0.8 }
}

pub(crate) fn approach_prior(terry: bool, cornered: bool, op_mode: u8, threat_range: f32, zoner: bool) -> ([f32; 4], &'static str) {
    if cornered { return ([0.25, 0.0, 0.75, 0.0], "coin"); }
    if op_mode == 2 { return ([0.65, 0.15, 0.20, 0.0], "adversaire défensif"); }
    if terry { return ([0.52, if op_mode != 1 { 0.06 } else { 0.0 }, 0.30, 0.12], "Terry"); }
    if threat_range >= 27.0 { return ([0.30, if op_mode != 1 { 0.04 } else { 0.0 }, 0.42, 0.24], "épée / coups longs"); }
    if zoner { return ([0.45, 0.10, 0.30, 0.15], "zoner"); }
    ([0.60, 0.12, 0.16, 0.12], "corps à corps")
}

pub(crate) fn intent_prior(p: [f32; 4], it: crate::brain::opponent_model::Intent, cornered: bool) -> [f32; 4] {
    use crate::brain::opponent_model::Intent as I;
    if cornered { return p; }

    let f: [f32; 4] = match it {
        I::Comes => [0.4, 0.6, 1.4, 1.8],
        I::JumpsIn => [0.3, 0.0, 1.5, 1.8],
        I::Dances => [0.8, 0.3, 1.4, 1.0],
        I::Waits => [1.0, 0.5, 1.1, 0.8],
        I::ShieldWaits => [1.2, 0.0, 1.0, 0.6],
        I::Retreats => [1.15, 0.4, 1.0, 0.6],
        I::Airborne => [1.2, 0.0, 1.0, 0.6],
    };
    let mut q = [0.0f32; 4];
    for i in 0..4 { q[i] = p[i] * f[i]; }
    let s: f32 = q.iter().sum();
    if s > 0.0 { for x in q.iter_mut() { *x /= s; } q } else { p }
}

pub(crate) fn approach_micro(dist: f32, it: crate::brain::opponent_model::Intent, cpu: bool) -> String {
    let band = if dist < 20.0 { "collé" } else if dist < 50.0 { "mi-distance" } else { "loin" };
    format!("{}décision neutral {} / {}", if cpu { "cpu : " } else { "" }, band, crate::brain::opponent_model::intent_label(it))
}

fn hitstun_exit(c: &Ctx, kz: &KzBrain, op: &OpponentModel, me_mix: &mut SelfModel, rng: &mut Rng) -> Option<BotInput> {
    let me = &c.f.me;
    let left = me.hitstun_left.max(0.0).ceil() as i64;

    if !me.grounded && !me.in_hitlag && me_mix.tech_press.is_none() && !kz.my_airdodge_used
        && !(c.stage.offstage(me.pos_x, me.pos_y) && (me.pos_y < 10.0 || me.jumps_left == 0)) {
        if let Some(eta) = air_threat(c, kz) {
            let first = if me.escape_lock >= 0 { (me.escape_lock as i64).min(left) } else { left };

            if eta as i64 >= first + 3 && eta as i64 <= first + 22 {
                let gap = first - kz.latency() as i64;
                if (1..=2).contains(&gap) {
                    let off = c.stage.offstage(me.pos_x, me.pos_y);
                    let away = -toward(c);
                    return Some(if off { BotInput { shield: true, ..n() } } else { BotInput { shield: true, ..st(away * 0.8, -0.5) } });
                }

                if gap > 2 { return Some(st(-toward(c), 0.0)); }
            }
        }
    }
    if me.grounded || me.in_hitlag || c.stage.offstage(me.pos_x, me.pos_y) || me_mix.tech_press.is_some() { return None; }

    if let Some(ct) = me_mix.flight.contact { if ct.at <= c.now.frame_count + left as u64 + 8 { return None; } }
    let (i, _) = *me_mix.exit_buffered.get_or_insert_with(|| (me_mix.landing.choose(&landing_prior(c), op.adaptivity(), rng), c.now.frame_count));
    let away = -toward(c);
    let (input, first) = match i {

        2 => (BotInput { shield: true, ..st(away, -0.3) }, if me.escape_lock >= 0 { (me.escape_lock as i64).min(left) } else { left }),
        4 => (BotInput { attack: true, ..n() }, left),
        5 if me.jumps_left > 0 => (BotInput { jump: true, ..st(away, 0.0) }, left),
        _ => return None,
    };
    let gap = first - kz.latency() as i64;
    (1..=2).contains(&gap).then_some(input)
}

fn frames_to_y(y: f32, vy: f32, target: f32) -> u32 {
    let (mut y, mut vy) = (y, vy);
    for t in 1..=150u32 {
        vy = (vy - ks::GRAVITY).max(-ks::FALL_SPEED);
        y += vy;
        if vy < 0.0 && y <= target { return t; }
    }
    999
}

fn recover(c: &Ctx, kz: &mut KzBrain) -> BotInput {
    let i = recover_raw(c, kz);
    dunk_guard(c, kz, i)
}
fn recover_raw(c: &Ctx, kz: &mut KzBrain) -> BotInput {
    let now = c.now;
    let me = &now.me;
    let s = c.stage;
    let frame = now.frame_count;
    let side = if me.pos_x < s.center() { -1.0 } else { 1.0 };
    let ledge_x = if side < 0.0 { s.edge_left } else { s.edge_right };
    let out = (me.pos_x - ledge_x) * side;
    let to_stage = -side;
    let y = me.pos_y;
    let lat = kz.latency() as u64;

    let lx = kz.lat_extra() as f32;
    let mut say = |what: &'static str| {
        if kz.last_recovery != Some(what) {
            crate::log!("[kazuyabot] f{} recovery : {} (à {:.0} du bord, hauteur {:.0}, saut {}, wings {})", frame, what, out, y,
                        if me.jumps_left > 0 { "oui" } else { "non" }, if kz.wings_ok { "oui" } else { "non" });
            kz.last_recovery = Some(what);
        }
    };

    if frame > kz.rec_last + 40 {
        kz.rec_count += 1;
        let h = (frame.wrapping_mul(2654435761) ^ (kz.rec_count as u64).wrapping_mul(40503) ^ (me.pos_x.to_bits() as u64)) >> 7;

        let opts = [0u8, 2, 3];
        let mut pick = opts[(h % 3) as usize];
        if pick == kz.rec_mix && kz.rec_count > 1 { pick = opts[((h / 3) % 2 + 1 + (h % 3)) as usize % 3]; }

        let rname = |m: u8| ["rebord bas (double saut tard)", "haut sur la scène", "double saut tout de suite", "up B au plus bas"][m as usize];
        if kz.sits.bad_now(rname(pick)) { if let Some(o) = opts.iter().copied().find(|o| *o != pick && !kz.sits.bad_now(rname(*o))) { pick = o; } }
        kz.rec_mix = pick;

        let (good, bad) = crate::brain::kz::rec_good_bad(&kz.rec_table, out, y);
        let method: u8 = if let Some(m) = kz.rec_force { m }
            else if !good.is_empty() { good[((h / 7) as usize) % good.len()] }
            else { match pick { 2 => 1, 3 => 2, _ => 0 } };
        let method = if kz.rec_force.is_none() && bad.contains(&method) { (0..5u8).find(|m| !bad.contains(m)).unwrap_or(method) } else { method };
        kz.rec_method = method;
        kz.rec_mix = match method { 1 => 2, 2 => 3, _ => 0 };
        kz.wings_x = match method { 3 => 1.0, 4 => 0.15, _ => 0.6 };

        kz.rec_dj_depth = [8.0f32, 14.0, 20.0, 26.0][((h / 11) % 4) as usize];
        kz.wings_at = 0;
        crate::log!("[kazuyabot] f{} recovery : façon « {} »{}", frame, crate::brain::kz::REC_METHODS[method as usize],
                    if kz.rec_force.is_some() { " (labo)" } else if !good.is_empty() { " (tirée parmi celles qui marchent d'ici)" } else { "" });
        kz.sits.note(crate::brain::kz::REC_METHODS[method as usize]);
        crate::log!("[kazuyabot] f{} recovery n°{} : mélange {}", frame, kz.rec_count, ["rebord bas (double saut tard)", "haut sur la scène", "double saut tout de suite", "up B au plus bas"][kz.rec_mix as usize]);

        let cpu = crate::input::OPP_IS_CPU.load(std::sync::atomic::Ordering::Relaxed) == 1;
        let micro = format!("{}décision retour / {}", if cpu { "cpu : " } else { "" }, if out > 50.0 { "loin" } else { "près" });
        let opts = rec_arrive_weights(kz.rec_arrive.1);
        let mut rng = Rng::new(frame.wrapping_mul(2654435761) ^ 0x7ec0);
        let k = kz.sits.pick_at(&micro, &opts, &mut rng) as u8;
        kz.sits.note(opts[k as usize].0);
        kz.sits.decide(&micro, opts[k as usize].0, frame);
        let (ok, n, gok, gn) = kz.sits.seen_at(&micro, opts[k as usize].0);
        crate::log!("[kazuyabot] f{} recovery : {} (la dernière fois : {} ; appris dans « {} » : {}/{}, cette partie {}/{})", frame, opts[k as usize].0,
                    match kz.rec_arrive.1 { 0 => "dès qu'il porte", 1 => "au plus bas", _ => "-" }, micro, ok, n, gok, gn);
        kz.rec_arrive = (k, k);
    }
    let late = kz.rec_arrive.0 == 1;
    kz.rec_last = frame;
    let mix = kz.rec_mix;
    let status = me.status;

    let o0 = &now.opponent;
    let guarded = !c.stage.offstage(o0.pos_x, o0.pos_y) && (o0.pos_x - ledge_x).abs() < 95.0 && mix != 1;
    let hold_out = |out: f32| if out < 6.0 { side * 0.8 } else if out > 10.0 { to_stage * 0.8 } else { 0.0 };

    if status == *FIGHTER_STATUS_KIND_SPECIAL_HI || status == *FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_RISE
        || status == *FIGHTER_STATUS_KIND_SPECIAL_S || (status == *FIGHTER_STATUS_KIND_ESCAPE_AIR && !me.can_act) {

        if guarded && y > -4.0 && status != *FIGHTER_STATUS_KIND_SPECIAL_S { return st(hold_out(out), 0.0); }

        let wings = status == *FIGHTER_STATUS_KIND_SPECIAL_HI || status == *FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_RISE;
        if wings && mix != 1 && out > 0.0 { return st(hold_out(out), 0.0); }
        let under = out < 3.0 && y < -4.0;
        return st(if under { side * 0.5 } else if out < 2.0 { side * 0.3 } else { to_stage }, 0.0);
    }

    if kz.wings_at != 0 && frame >= kz.wings_at && kz.wings_ok && !me.in_hitstun() {
        if frame <= kz.wings_at + lat + 3 { return BotInput { special: true, ..st(to_stage * kz.wings_x, 1.0) }; }
        if frame == kz.wings_at + lat + 4 { return st(to_stage, 0.0); }
    }

    let yq = y + me.speed_y.min(0.0) * lx;

    if ((out < 0.5 && y < -6.0) || (out < 3.0 && y < -24.0)) && kz.wings_ok && yq < -(kz.wings_rise.clamp(15.0, 60.0) * 0.6) {
        say("sous la scène et bas : up B en ressortant le long du mur");
        return BotInput { special: true, ..st(side * 0.5, 1.0) };
    }
    if (out < 0.5 && y < -6.0) || (out < 3.0 && y < -24.0) { say("sous la scène : je ressors par le côté"); return st(side, 0.0); }

    if let Some(at) = kz.dj_at {

        let wait = lat + kz.dj.model().delay as u64 + 2;
        if frame <= at + wait || me.speed_y > 0.0 {
            if guarded && y > -4.0 { return st(hold_out(out), 0.0); }
            return st(if out < 3.0 && y < 0.0 { 0.0 } else { to_stage }, 0.0);
        }
    }
    let fall_t = frames_to_y(y, me.speed_y, 0.0);
    let drift = if fall_t >= 999 { 0.0 } else { ks::AIR_SPEED * fall_t as f32 };

    let o = &now.opponent;

    let rise_low = kz.wings_rise.clamp(15.0, 60.0);
    let low_mode = (o.pos_x - ledge_x).abs() < 95.0 && !c.stage.offstage(o.pos_x, o.pos_y) && (kz.wings_ok || me.jumps_left > 0) && out < 70.0;
    if low_mode { kz.rec_mix = 3; }
    let mix = kz.rec_mix;
    let depth = if kz.wings_ok { rise_low * 0.93 } else { 20.0 };
    if low_mode && yq > -depth && me.speed_y <= 0.4 && out > -2.0 {
        say("retour très bas : je reste dehors et je descends sous le rebord (jamais la zone au-dessus du rebord)");
        let x = if out < 14.0 { side * 0.8 } else if out > 20.0 { to_stage * 0.8 } else { 0.0 };
        return st(x, if me.speed_y < 0.0 && y > 4.0 { -1.0 } else { 0.0 });
    }
    let opp_guards = o.grounded && !c.stage.offstage(o.pos_x, o.pos_y) && (o.pos_x - ledge_x).abs() < 40.0;

    if opp_guards && mix != 1 && y > -3.0 && out < 30.0 && me.speed_y <= 0.4 && y < 60.0 {
        say("vers le rebord (il m'attend au bord : pas d'atterrissage devant lui)");

        let x = if out < 4.0 { side * 0.3 } else if out > 8.0 { to_stage * 0.8 } else { to_stage * 0.3 };
        return st(x, if y > 12.0 && me.speed_y < 0.0 { -1.0 } else { 0.0 });
    }

    let ledge_reach = (-8.0..=2.0).contains(&y) || ((-24.0..=-1.0).contains(&y) && me.jumps_left == 0 && !kz.wings_ok);
    if ledge_reach && out <= 12.0 && me.speed_y <= 0.4 {
        say("j'attrape le rebord");
        return st(to_stage, 0.0);
    }

    let opp_near_edge = (o.pos_x - ledge_x).abs() < 95.0;

    if y > 2.0 && (y > 60.0 || (!opp_near_edge && y > 30.0)) {
        say("haut : je tombe à l'extérieur du rebord pour le prendre (pas sur la scène)");
        return st(hold_out(out), if y > 20.0 && me.speed_y < 0.0 { -1.0 } else { 0.0 });
    }
    if y > 2.0 && out < 30.0 && !opp_near_edge {
        say("vers le rebord (lui loin)");
        let x = if out < 4.0 { side * 0.3 } else if out > 8.0 { to_stage * 0.8 } else { to_stage * 0.3 };
        return st(x, if y > 12.0 && me.speed_y < 0.0 { -1.0 } else { 0.0 });
    }
    if y > 2.0 && opp_near_edge && out < 30.0 {
        say("vers le rebord (pas de zone rouge)");

        let x = if out < 4.0 { side * 0.3 } else if out > 8.0 { to_stage * 0.8 } else { to_stage * 0.3 };
        return st(x, if y > 12.0 && me.speed_y < 0.0 { -1.0 } else { 0.0 });
    }

    if me.speed_y > 0.4 {
        if guarded && y > -4.0 { return st(hold_out(out), 0.0); }
        return st(if out < 3.0 && y < 0.0 { 0.0 } else { to_stage }, 0.0);
    }
    let rise = kz.wings_rise.clamp(15.0, 60.0);
    let has_dj = me.jumps_left > 0;

    if has_dj && me.speed_x * to_stage < -1.0 && y > -(rise * 0.5) {
        say("encore emporté par l'éjection : je dérive vers la scène, double saut gardé");
        return st(to_stage, 0.0);
    }

    if has_dj && yq < -(rise + 2.0) {
        say("double saut (trop bas pour Devil Wings seul)");
        kz.dj_at = Some(frame);
        return BotInput { jump: true, ..st(to_stage, 0.0) };
    }

    if mix == 0 && has_dj && y > -6.0 && out < drift + 20.0 && out < 45.0 {
        say("je descends vers le rebord (retour bas)");
        return st(to_stage * 0.8, if me.speed_y < 0.0 && y > 15.0 { -1.0 } else { 0.0 });
    }

    if mix == 3 && y > 4.0 && out < 22.0 && me.status != *FIGHTER_STATUS_KIND_ESCAPE_AIR {
        say("airdodge vers la scène (mélange)");
        return BotInput { shield: true, ..st(to_stage * 0.8, 0.3) };
    }

    if has_dj && y > 30.0 && out <= drift + 35.0 { say("je dérive vers le rebord en gardant le double saut (pas de retour haut)"); return st(to_stage, 0.0); }

    if has_dj && out > drift && yq > -kz.rec_dj_depth && yq > -(rise * 0.5) {
        say("retour bas : je descends sous le rebord en dérivant, double saut gardé");
        return st(to_stage, 0.0);
    }

    if has_dj && out <= drift && y > -10.0 && !(mix == 2 && y < 0.0) {
        say("le rebord est à portée de dérive : je tombe dessus, double saut gardé");
        return st(if out < 4.0 { side * 0.3 } else { to_stage * 0.8 }, 0.0);
    }

    let dj_rise = { let d = kz.dj.model(); (d.vy * d.vy / (2.0 * ks::GRAVITY)).clamp(25.0, 55.0) };
    if has_dj && out <= 30.0 && out > -1.0 && yq < -10.0 && yq > -(dj_rise * 0.85) && me.speed_y <= 0.4 {
        say("je descends encore : le double saut part plus bas, pour finir au rebord (pas au-dessus)");
        return st(if out < 4.0 { side * 0.3 } else if out > 9.0 { to_stage * 0.7 } else { 0.0 }, 0.0);
    }
    if has_dj && (yq < -10.0 || out > drift) && !(low_mode && kz.wings_ok && out < 34.0 && yq >= -(rise + 2.0)) {
        say("double saut (l'up B reste en réserve)");
        kz.dj_at = Some(frame);
        return BotInput { jump: true, ..st(to_stage, 0.0) };
    }

    let wing_top = if late { -(rise * 0.98) } else if mix == 3 { -(rise * 0.92) } else { -(rise * 0.90) };
    if kz.wings_ok && out < 34.0 && yq < wing_top && y >= -(rise + 2.0) {
        say("devil wings (bas : il finit au rebord)");
        kz.wings_at = frame;
        return BotInput { special: true, ..st(to_stage * kz.wings_x, 1.0) };
    }
    if kz.wings_ok && out < 34.0 && yq >= wing_top && y < 30.0 {
        say("je tombe sous le rebord avant l'up B (pas de retour haut)");
        return st(if out < 4.0 { side * 0.3 } else { to_stage * 0.6 }, 0.0);
    }

    if kz.fist_ok && out > 40.0 && y > 10.0 && !kz.wings_ok {
        say("devil fist (distance)");
        return BotInput { special: true, ..st(to_stage, 0.0) };
    }

    let t_low = frames_to_y(y, me.speed_y, -(rise * 0.9));
    let drift_left = if t_low >= 999 { 0.0 } else { ks::AIR_SPEED * t_low as f32 };
    if kz.wings_ok && out > 34.0 && y > -(rise * 0.9) && out - drift_left < 34.0 {
        say("loin : je dérive vers le rebord avant l'up B (pas d'up B tout de suite)");
        return st(to_stage, 0.0);
    }
    if kz.wings_ok && out > 34.0 && out < 55.0 && far_wings_go(yq, rise, late) {
        say("devil wings (de loin)");
        kz.wings_at = frame;
        return BotInput { special: true, ..st(to_stage, 1.0) };
    }

    if out < 26.0 && y < 8.0 && y > -28.0 && me.status != *FIGHTER_STATUS_KIND_ESCAPE_AIR {
        say("airdodge vers le rebord");
        return BotInput { shield: true, ..st(to_stage * 0.8, 0.6) };
    }

    if kz.wings_ok && far_hold_wings(out, yq, rise) {
        say("trop loin : je dérive en tombant, l'up B part au plus bas (plus de distance)");
        return st(to_stage, 0.0);
    }

    if kz.wings_ok && yq < 0.0 {
        say("devil wings (dernier recours)");
        kz.wings_at = frame;
        return BotInput { special: true, ..st(to_stage * kz.wings_x.max(0.6), 1.0) };
    }
    if y < -6.0 && out < 9.0 { say("je reste à côté du mur"); return st(if out < 5.0 { side * 0.6 } else { 0.0 }, 0.0); }
    say("dérive vers le rebord");
    st(to_stage, 0.0)
}
