
use crate::brain::matchup::Matchup;
use crate::brain::opponent_model::OpponentModel;
use crate::brain::physics::Body;
use crate::brain::planner::{OppState, World};
use crate::brain::rng::Rng;
use crate::brain::selfmix::SelfModel;
use crate::brain::stage::Stage;
use crate::game_state::Frame;
use crate::input::BotInput;
use smash::lib::lua_const::*;
use crate::brain::tech;

#[derive(Clone, Copy, Debug)]
pub enum Step {
    Hold(u32, BotInput),

    Track(u32, BotInput),

    Aim(u32, BotInput, f32),

    Chase(u32, BotInput, [f32; 4], u64),

    Under(u32, BotInput, f32, u64, f32),

    NairWhen(u32, [f32; 4], u64, f32),
}

#[derive(Clone, Debug)]
pub enum Plan {
    Idle,
    Running { steps: Vec<Step>, index: usize, left: u32, facing: f32, is_combo: bool,

              offstage_ok: bool,

              replan_on_hit: bool },
}

impl Plan {

    pub fn absolute(steps: Vec<Step>, is_combo: bool) -> Self { Self::seq(steps, 1.0, is_combo) }

    pub fn seq(steps: Vec<Step>, facing: f32, is_combo: bool) -> Self {
        let left = steps.first().map(step_len).unwrap_or(0);
        Plan::Running { steps, index: 0, left, facing, is_combo, offstage_ok: false, replan_on_hit: false }
    }

    pub fn allow_offstage(mut self) -> Self {
        if let Plan::Running { offstage_ok, .. } = &mut self { *offstage_ok = true; }
        self
    }

    pub fn replan_on_hit(mut self) -> Self {
        if let Plan::Running { replan_on_hit, .. } = &mut self { *replan_on_hit = true; }
        self
    }
    pub fn replans(&self) -> bool { matches!(self, Plan::Running { replan_on_hit: true, .. }) }

    pub fn frames_left(&self) -> u32 {
        match self {
            Plan::Running { steps, index, left, .. } => *left + steps.iter().skip(*index + 1).map(step_len).sum::<u32>(),
            _ => 0,
        }
    }
    pub(crate) fn is_offstage_ok(&self) -> bool { matches!(self, Plan::Running { offstage_ok: true, .. }) }
}

pub(crate) fn step_len(s: &Step) -> u32 { match s { Step::Hold(n, _) | Step::Track(n, _) | Step::Aim(n, _, _) | Step::Chase(n, _, _, _) | Step::Under(n, _, _, _, _) | Step::NairWhen(n, _, _, _) => *n } }

pub(crate) fn set_step_len(s: &mut Step, v: u32) { match s { Step::Hold(n, _) | Step::Track(n, _) | Step::Aim(n, _, _) | Step::Chase(n, _, _, _) | Step::Under(n, _, _, _, _) | Step::NairWhen(n, _, _, _) => *n = v } }

fn orient(mut i: BotInput, facing: f32) -> BotInput {
    if facing < 0.0 { i.stick_x = i.stick_x.saturating_neg(); i.cstick_x = i.cstick_x.saturating_neg(); }
    i
}

pub static DI_NOW: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub static LAT_NOW: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub const CHASE_SLIDE: f32 = 8.8;
pub const CHASE_DASH_MIN: f32 = 10.4;
pub const NAIR_DY_GO: f32 = 6.5;
pub const NAIR_DY_MID: f32 = 4.0;
pub const NAIR_DY_MAX: f32 = 8.5;

static CHASE_SENT: std::sync::Mutex<(u64, [i8; 10])> = std::sync::Mutex::new((0, [0; 10]));

fn chase_pending(now: u64, lat: usize) -> f32 {
    let Ok(h) = CHASE_SENT.lock() else { return 0.0 };
    if lat == 0 || h.0 + 1 != now { return 0.0; }
    h.1[..lat.min(10)].iter().map(|&x| { let a = (x as f32).abs(); (x as f32).signum() * if a > 100.0 { 1.55 } else if a > 40.0 { 0.25 } else { 0.0 } }).sum()
}
fn chase_note(now: u64, x: i8) {
    if let Ok(mut h) = CHASE_SENT.lock() {
        if h.0 + 1 != now { h.1 = [0; 10]; }
        h.1.rotate_right(1);
        h.1[0] = x;
        h.0 = now;
    }
}

pub(crate) fn nair_floor(lat_f: f32) -> f32 { 9.0 + lat_f }

pub(crate) fn nair_ahead(me0: &crate::game_state::FighterSnapshot, o0: &crate::game_state::FighterSnapshot, lat_f: f32) -> (crate::game_state::FighterSnapshot, crate::game_state::FighterSnapshot) {
    let (mut me_s, mut o_s) = (*me0, *o0);
    if lat_f > 0.0 {
        let g = crate::brain::kz::data::stats::GRAVITY;
        let mut k = 0.0;
        while k < lat_f {
            if !me_s.grounded { me_s.speed_y = (me_s.speed_y - g).max(-crate::brain::kz::data::stats::FALL_SPEED); me_s.pos_y += me_s.speed_y; }
            o_s.speed_y -= 0.05; o_s.pos_y += o_s.speed_y;
            k += 1.0;
        }
        o_s.hitstun_left = (o0.hitstun_left - lat_f).max(if o0.hitstun_left > 0.0 { 0.5 } else { 0.0 });
    }
    (me_s, o_s)
}

pub(crate) fn run_plan(plan: &mut Plan, f: &Frame) -> Option<BotInput> {
    let Plan::Running { steps, index, left, facing, .. } = plan else { return None };
    while *left == 0 {
        *index += 1;
        if *index >= steps.len() { return None; }
        *left = step_len(&steps[*index]);
    }
    *left -= 1;
    let facing = *facing;
    if let Step::NairWhen(_, offs, contact, thr) = &mut steps[*index] {

            let now = f.frame_count;
            if *thr < 0.0 {
                let late = *thr < -1.5 && *thr > -2.5;
                let early = *thr < -2.5;
                let k = (if late { 9 } else { 5 }) - *left as i32;
                let (a, b) = if late { (7, 9) } else if early { (1, 3) } else { (3, 5) };
                return Some(orient(if k >= a && k <= b { BotInput::stick(0.0, -1.0) } else { BotInput::NEUTRAL }, facing));
            }
            let face = if f.me.facing >= 0.0 { 1.0 } else { -1.0 };

            let lat_f = LAT_NOW.load(std::sync::atomic::Ordering::Relaxed) as f32;
            let (me0, o0) = (&f.me, &f.opponent);
            let (me_s, o_s) = nair_ahead(me0, o0, lat_f);
            let (me, o) = (&me_s, &o_s);
            let lat_f = 0.0f32;
            let dy = o.pos_y - me.pos_y;

            let fall_o = 7.0 * o.speed_y - 1.4;
            let c_late = dy + fall_o - (4.0 + 6.0 * me.speed_y - 2.25);
            let c_demo = dy + fall_o - (4.0 + 3.0 * me.speed_y - 0.64 - 3.0 * crate::brain::kz::data::stats::FAST_FALL);
            let apex = !me.grounded && me.speed_y <= 0.45;

            let urgent = o.hitstun_left > 0.0 && o.hitstun_left <= nair_floor(lat_f);
            let in_zone = c_late <= NAIR_DY_GO;

            let demo_gap = c_demo - (NAIR_DY_MAX - 0.5);
            let wait_demo = demo_gap > 0.0 && !urgent && *left > 0 && o.hitstun_left > nair_floor(lat_f) + (demo_gap / 1.3).ceil() + 1.0;

            let c_early = dy + fall_o - (4.0 + me.speed_y - 0.1 - 5.0 * crate::brain::kz::data::stats::FAST_FALL);
            let wait_low = apex && in_zone && !urgent && *left > 0 && o.hitstun_left >= 12.0 + lat_f && c_demo <= NAIR_DY_MAX - 2.5;
            if (apex && (in_zone || urgent) && !wait_demo && !wait_low) || *left == 0 {

                let late = !(c_demo <= NAIR_DY_MAX && (c_demo - NAIR_DY_MID).abs() <= (c_late - NAIR_DY_MID).abs());
                let early = !late && !urgent && me.speed_y <= 0.25 && c_early <= NAIR_DY_MAX - 0.5 && me.pos_y - 9.5 > 2.0;
                if early {
                    *thr = -3.0;
                    crate::log!("[kazuyabot] f{} nair de combo appuyé : il est à {:+.1} au-dessus, prévu au contact {:+.1} (fastfall 1 f après : nair retardé pour son hitstun), son hitstun {:.0} f", now, dy, c_early, o.hitstun_left);
                    *left = 5;
                    return Some(BotInput { attack: true, ..BotInput::NEUTRAL });
                }
                *thr = if late { -2.0 } else { -1.0 };
                crate::log!("[kazuyabot] f{} nair de combo appuyé : il est à {:+.1} au-dessus, prévu au contact {:+.1} ({}), son hitstun {:.0} f{}", now, dy,
                            if late { c_late } else { c_demo }, if late { "fastfall APRÈS le coup" } else { "fastfall de tes démos, 3 f après" }, o.hitstun_left,
                            if !in_zone { if urgent { " | encore haut, mais son hitstun finit" } else { " | fin de la fenêtre" } } else { "" });
                *left = if late { 9 } else { 5 };
                return Some(BotInput { attack: true, ..BotInput::NEUTRAL });
            }
            let away = f.opponent.speed_x * face;
            let k = match DI_NOW.load(std::sync::atomic::Ordering::Relaxed) { 1 => 0, 2 => 1, 3 => 2, 4 => 3,
                _ => if away > 1.2 { 3 } else if away > 0.3 { 2 } else if away < -0.2 { 1 } else { 0 } };
            let look = (contact.saturating_sub(f.frame_count) as f32).min(20.0);
            let antic = if k >= 2 { 0.85 } else { 0.5 };
            let target = f.opponent.pos_x + f.opponent.speed_x * look * antic - face * offs[k];
            let dx = target - f.me.pos_x;
            let x = if dx.abs() < 1.5 { 0.0 } else { (dx / 6.0).clamp(-1.0, 1.0) };
            return Some(BotInput { stick_x: (x * 127.0) as i8, ..BotInput::NEUTRAL });
    }
    Some(match &steps[*index] {
        Step::Hold(_, i) => orient(*i, facing),
        Step::Aim(_, i, off) => {

            let face = if f.me.facing >= 0.0 { 1.0 } else { -1.0 };

            let target = f.opponent.pos_x + f.opponent.speed_x * 3.0 - face * *off;
            let dx = target - f.me.pos_x;

            let x = if dx.abs() < 1.5 || dx * face < 0.0 { 0.0 } else { (dx / 8.0).clamp(-1.0, 1.0) };
            BotInput { stick_x: (x * 127.0) as i8, ..*i }
        }
        Step::Chase(_, i, offs, contact) => {
            let face = if f.me.facing >= 0.0 { 1.0 } else { -1.0 };

            let away = f.opponent.speed_x * face;

            let k = match DI_NOW.load(std::sync::atomic::Ordering::Relaxed) { 1 => 0, 2 => 1, 3 => 2, 4 => 3,
                _ => if away > 1.2 { 3 } else if away > 0.3 { 2 } else if away < -0.2 { 1 } else { 0 } };

            let look = (contact.saturating_sub(f.frame_count) as f32).min(20.0);
            let antic = if k >= 2 { 0.85 } else { 0.5 };
            let target = f.opponent.pos_x + f.opponent.speed_x * look * antic - face * offs[k];

            let lat = LAT_NOW.load(std::sync::atomic::Ordering::Relaxed) as usize;
            let ahead = if lat < 2 { 0.0 } else if f.me.grounded { chase_pending(f.frame_count, lat) } else { f.me.speed_x * lat as f32 };
            let dx = target - (f.me.pos_x + ahead);

            let before_jump = !i.jump && matches!(steps.get(*index + 1), Some(Step::Chase(_, j, _, _)) if j.jump);
            let x = if dx.abs() < 1.5 { 0.0 }
                    else if f.me.grounded {
                        if dx * face < 0.0 { 0.0 }
                        else if before_jump {
                            let t = (*left as f32 + 1.0).min(7.0);
                            let dashing = f.me.status == *smash::lib::lua_const::FIGHTER_STATUS_KIND_DASH;
                            if dashing { if dx.abs() > CHASE_DASH_MIN + 8.0 { dx.signum() } else { 0.0 } }
                            else if dx.abs() >= CHASE_DASH_MIN && dx.abs() >= 1.58 * t + CHASE_SLIDE - 1.0 { dx.signum() }
                            else if dx.abs() >= CHASE_DASH_MIN { 0.0 }
                            else if dx.abs() > 4.0 { dx.signum() * 0.6 } else { dx.signum() * 0.45 }
                        }
                        else if dx.abs() > 5.0 { dx.signum() } else { dx.signum() * 0.45 }
                    }
                    else { (dx / 6.0).clamp(-1.0, 1.0) };
            let sx = (x * 127.0) as i8;
            if lat >= 2 { chase_note(f.frame_count, if f.me.grounded { sx } else { 0 }); }
            BotInput { stick_x: sx, ..*i }
        }
        Step::NairWhen(..) => BotInput::NEUTRAL,
        Step::Under(_, i, off, contact, pred_x) => {

            let look = contact.saturating_sub(f.frame_count) as f32;
            let real = f.opponent.pos_x + f.opponent.speed_x * look.min(12.0) * 0.35;
            let wr = (1.0 - look / 20.0).clamp(0.0, 1.0);
            let px = *pred_x * (1.0 - wr) + real * wr;
            let side = if px >= f.me.pos_x { 1.0 } else { -1.0 };
            let dx = px - side * *off - f.me.pos_x;

            let vx = f.me.speed_x;
            let brake = vx * vx / 0.24;
            let x = if dx.abs() < 1.2 || (dx * vx > 0.0 && dx.abs() < brake + 0.5) { 0.0 }
                    else if dx.abs() > 4.0 { dx.signum() } else { dx.signum() * 0.45 };
            BotInput { stick_x: (x * 127.0) as i8, ..*i }
        }
        Step::Track(_, i) => {
            let target = f.opponent.pos_x + f.opponent.speed_x * 8.0;
            let dx = target - f.me.pos_x;
            let x = if dx.abs() < 3.0 { 0.0 } else { (dx / 15.0).clamp(-1.0, 1.0) };
            BotInput { stick_x: (x * 127.0) as i8, ..*i }
        }
    })
}

pub struct Ctx<'a> {

    pub stance: crate::brain::situation::Stance,

    pub f: &'a Frame,

    pub now: &'a Frame,
    pub mu: &'a Matchup,
    pub stage: &'a Stage,

    pub body: Body,

    pub opp_airdodge_used: bool,

    pub parried: bool,

    pub opp_moves: &'static [crate::brain::movedb::OppMove],
}

impl<'a> Ctx<'a> {
    pub(crate) fn world(&self) -> World {
        let bz = self.stage.blast_zones();

        let mut plats = [(0.0f32, 0.0f32, 0.0f32); 4];
        let mut n_plats = 0;

        for p in self.stage.platforms[..self.stage.n_platforms.min(6)].iter() {
            let (dx, dy) = (p.vx * 40.0, p.vy * 40.0);
            let (x0, x1) = (p.x0 + dx.max(0.0), p.x1 + dx.min(0.0));

            let y = (if dy < 0.0 { p.y + dy } else { p.y }) - self.stage.plat_dy;
            if y > 3.0 && x1 - x0 > 6.0 && n_plats < 4 { plats[n_plats] = (y, x0, x1); n_plats += 1; }
        }
        let mut w = World { edges: (self.stage.edge_left, self.stage.edge_right), bz, plats, n_plats };

        for f in [&self.now.me, &self.now.opponent] {
            if f.valid && f.grounded && !f.at_ledge { w.stand(f.pos_x, f.pos_y); }
        }
        w
    }
    pub fn opp_state(&self) -> OppState {
        let o = &self.now.opponent;
        let in_move = o.lag_left > 0 && !o.in_hitstun();

        let free_air = !o.grounded && !o.in_hitstun() && !in_move && !o.frozen && !o.is_shield_broken();
        let (vy, grav) = if free_air { (0.0, if o.speed_y == 0.0 { 1e-6 } else { -o.speed_y }) } else { (o.speed_y, 1e-6) };
        OppState {
            x: o.pos_x, y: o.pos_y, vx: o.speed_x, vy, grounded: o.grounded,
            percent: o.percent,

            actionable_in: if o.frozen { 40 } else if o.is_shield_broken() { 90 } else { (o.hitstun_left.max(0.0) as u32).max(o.lag_left) },
            body: self.body,

            lands_untechable: o.frozen || o.is_shield_broken(),
            in_move,
            lying: o.is_lying(),
            rate: 1.0, rate_t: 0,
            frozen: 0,

            no_para: o.invalid_para.max(0) as u32,

            grav, cap: 0.0,
        }
    }
}

pub fn survival(c: &Ctx, op: &OpponentModel, me_mix: &mut SelfModel, plan: &mut Plan, rng: &mut Rng, lat: u32) -> Option<BotInput> {
    let me = &c.now.me;

    let hits = me_mix.track_hits(c.now);
    note_tech_outcome(c, me_mix);
    if me.at_ledge { me_mix.recovery_airdodged = false; }

    if hits.landed && plan.replans() { me_mix.replan_pending = true; }

    if hits.taken || me.grounded { me_mix.exit_buffered = None; }
    if hits.taken { me_mix.tech_press = None; }
    if me_mix.replan_pending && !c.now.opponent.in_hitlag {
        me_mix.replan_pending = false;
        if plan.replans() { *plan = Plan::Idle; }
    }

    if me.in_hitstun() { *plan = Plan::Idle; }

    if me.status == *FIGHTER_STATUS_KIND_THROWN && c.mu.name.to_lowercase().contains("terry") {
        if let Some((x, y)) = crate::brain::di::terry_throw_di(c.now.opponent.motion, c.now.opponent.facing) {
            *plan = Plan::Idle;
            return Some(st(x, y));
        }
    }
    let captured = me.is_held() && !me.frozen;
    if me.in_hitstun() && me.in_hitlag && !captured {
        let mut i = hit_reaction(c, me_mix);

        if let Some(tech::Act::Press(t)) = stage_tech(c, op, me_mix, rng, lat) { i.shield = t.shield; i.jump = t.jump; }
        return Some(i);
    }

    if let Some(i) = respawn_platform(c, me_mix, rng) { *plan = Plan::Idle; return Some(i); }
    if me.is_held() { *plan = Plan::Idle; return Some(mash(c)); }
    if let Some(i) = getup_from_lying(c, op, me_mix, rng) { *plan = Plan::Idle; return Some(i); }

    match stage_tech(c, op, me_mix, rng, lat) {
        Some(tech::Act::Press(i)) | Some(tech::Act::Hold(i)) => { *plan = Plan::Idle; return Some(i); }
        _ => {}
    }
    None
}

fn st(x: f32, y: f32) -> BotInput { BotInput::stick(x, y) }
fn n() -> BotInput { BotInput::neutral() }

fn hit_reaction(c: &Ctx, me_mix: &mut SelfModel) -> BotInput {
    use crate::brain::di;
    let (me, o) = (&c.now.me, &c.now.opponent);
    let away = if me.pos_x >= o.pos_x { 1.0 } else { -1.0 };
    let frame = c.now.frame_count;

    let dx = me.pos_x - o.pos_x;
    let launch_dir = if dx.abs() > 2.0 { dx.signum() } else { o.facing };
    let known = crate::brain::movedb::lookup(c.opp_moves, o.motion).map(|m| m.hit);
    let r = di::Received {
        hit: known.as_ref(), me: (me.pos_x, me.pos_y), percent_now: me.percent, grounded: me.grounded,
        attacker: (o.pos_x, o.pos_y), attacker_facing: launch_dir, attacker_percent: o.percent,
        edges: (c.stage.edge_left, c.stage.edge_right), center: c.stage.center(), bz: c.stage.blast_zones(),
    };

    let terry_ans = if c.mu.name.to_lowercase().contains("terry") {
        let to_edge = if away > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
        di::terry_answer(o.motion, away, me.grounded, o.percent >= 100.0, to_edge)
    } else { None };
    let (x, y) = *me_mix.di.get_or_insert_with(|| {
        let d0 = di::choose(&r);
        let d = terry_ans.and_then(|a| a.0).unwrap_or(d0);
        match terry_ans {
            Some(a) => crate::log!("[kazuyabot] f{} touché à {:.0}% par Terry : {} -> DI ({:.2}, {:.2}){}", frame, me.percent, a.3, d.0, d.1,
                                   a.1.map_or(String::new(), |s| format!(", SDI ({:.1}, {:.1})", s.0, s.1))),
            None => crate::log!("[kazuyabot] f{} touché à {:.0}% ({}) -> DI ({:.2}, {:.2})", frame, me.percent,
                                if known.is_some() { "coup reconnu, simulé" } else { "coup inconnu" }, d.0, d.1),
        }
        d
    });

    let end = frame + me.hitlag_left as u64;
    me_mix.flight.hitlag_path = di::launch_path(&r, (x, y), crate::brain::contact::HORIZON as u32)
        .map(|pts| crate::brain::contact::Path { at0: end, pts, from_ground: me.grounded });

    if let Some((_, Some((sx, sy)), all, _)) = terry_ans {

        if me.hitlag_left >= 1 && (all || me.hitlag_left > 3) { return sdi_wiggle(frame, sx, sy); }
        return st(x, y);
    }
    if me.hitlag_left >= 1 && me.grounded && c.mu.name.to_lowercase().contains("terry")
        && (known.as_ref().map_or(false, |h| h.damage <= 6.0) || (me_mix.hits_in_row >= 1 && known.is_some())) {
        return sdi_wiggle(frame, -away, 0.0);
    }
    if me.hitlag_left > 3 {

        let terry = c.mu.name.to_lowercase().contains("terry");
        let to_edge = if away > 0.0 { c.stage.edge_right - me.pos_x } else { me.pos_x - c.stage.edge_left };
        let jab_like = (known.as_ref().map_or(false, |h| h.damage <= 6.0) || (me_mix.hits_in_row >= 1 && known.is_some())) && me.grounded;
        if terry && jab_like {
            return sdi_wiggle(frame, -away, 0.0);
        }

        if terry && known.as_ref().map_or(true, |h| h.damage >= 9.0) {
            let (sx, sy) = if to_edge < 25.0 { (-away * 0.7, 0.7) } else { (away * 0.85, 0.5) };
            return sdi_wiggle(frame, sx, sy);
        }

        if !me.grounded && me_mix.hits_in_row >= 1 {
            let off = c.stage.offstage(me.pos_x, me.pos_y);
            let (sx, sy) = if off { ((c.stage.center() - me.pos_x).signum() * 0.8, 0.6) } else if to_edge < 25.0 { (-away * 0.7, -0.7) } else { (away * 0.7, -0.7) };
            return sdi_wiggle(frame, sx, sy);
        }
        if me_mix.hits_in_row >= 2 {
            let (sx, sy) = if frame % 2 == 1 { di::sdi_partner((x, y), away) } else { (x, y) };
            return st(sx, sy);
        }

        let (sx, sy) = if to_edge < 20.0 { (-away * 0.7, 0.7) } else { (away, if me.grounded { 0.0 } else { 0.3 }) };
        return sdi_wiggle(frame, sx, sy);
    }
    st(x, y)
}

fn sdi_wiggle(frame: u64, x: f32, y: f32) -> BotInput {
    let a = y.atan2(x) + if frame % 2 == 0 { 0.7854 } else { -0.7854 };
    st(a.cos(), a.sin())
}

fn note_tech_outcome(c: &Ctx, me_mix: &mut SelfModel) {
    let me = &c.now.me;
    let Some(t0) = me_mix.tech_attempt else { return };
    if me.grounded || me.is_lying() || c.now.frame_count > t0 + 60 { me_mix.tech_attempt = None; }
}

fn respawn_platform(c: &Ctx, me_mix: &mut SelfModel, rng: &mut Rng) -> Option<BotInput> {
    let me = &c.now.me;
    if !me.on_rebirth() { return None; }
    let (wait, k) = *me_mix.rebirth.get_or_insert_with(|| (15 + (rng.f32() * 30.0) as u32, 0));
    let o = &c.now.opponent;
    let camping_below = (o.pos_x - me.pos_x).abs() < 18.0 && o.pos_y < me.pos_y && !o.in_hitstun();
    if k < wait || (camping_below && k < 200) { return Some(n()); }

    let side = if (o.pos_x - me.pos_x).abs() < 25.0 { -(o.pos_x - me.pos_x).signum() * 0.5 } else { 0.0 };
    Some(st(side, -1.0))
}

fn mash(c: &Ctx) -> BotInput {
    const GAPS: [u64; 10] = [6, 7, 5, 8, 6, 9, 7, 5, 11, 7];
    let period: u64 = GAPS.iter().sum();
    let k = c.now.frame_count % period;
    let (mut acc, mut idx) = (0u64, 0usize);
    for (i, g) in GAPS.iter().enumerate() {
        if k < acc + g { idx = i; break; }
        acc += g;
    }

    let pushed = k < acc + 2;
    let side: i8 = if idx % 2 == 0 { 127 } else { -127 };
    BotInput { stick_x: if pushed { side } else { 0 }, stick_y: if pushed && idx % 4 == 1 { 70 } else { 0 }, jump: k == acc && idx % 3 == 2, ..n() }
}

fn getup_from_lying(c: &Ctx, op: &OpponentModel, me_mix: &mut SelfModel, rng: &mut Rng) -> Option<BotInput> {
    let me = &c.now.me;
    if !me.is_lying() { return None; }
    let adapt = op.adaptivity();
    let (opt, delay) = *me_mix.current_getup.get_or_insert_with(|| {

        let close = c.now.distance_x() < 20.0;

        if close && c.mu.name.to_lowercase().contains("terry") {
            let away = (me.pos_x - c.now.opponent.pos_x).signum();
            let to_c = (c.stage.center() - me.pos_x).signum();
            return (if away == to_c { 1 } else { 2 }, 0);
        }
        let prior = if close { [0.6, 1.0, 1.0, 0.9] } else { [1.2, 0.8, 0.5, 0.3] };
        (me_mix.getup.choose(&prior, adapt, rng), (rng.f32() * 8.0) as u32)
    });
    if me.status != *FIGHTER_STATUS_KIND_DOWN_WAIT && me.status != *FIGHTER_STATUS_KIND_DOWN_WAIT_CONTINUE { return Some(n()); }
    if me_mix.down_frames < delay { return Some(n()); }
    let to_center = (c.stage.center() - me.pos_x).signum();
    Some(match opt {
        0 => st(0.0, 1.0),
        1 => st(to_center, 0.0),
        2 => st(-to_center, 0.0),
        _ => BotInput { attack: true, ..n() },
    })
}

fn stage_tech(c: &Ctx, op: &OpponentModel, me_mix: &mut SelfModel, rng: &mut Rng, lat: u32) -> Option<tech::Act> {
    let me = &c.now.me;
    let frame = c.now.frame_count;
    if !tech::alive(me, &me_mix.tech_press) {

        if let Some(p) = me_mix.tech_press.take() {
            crate::log!("[kazuyabot] f{} contact avec le {} (prévu f{}, écart {:+}) : statut {:#x}", frame, p.kind.name(), p.contact_at,
                        frame as i64 - p.contact_at as i64, me.status);
        }
        return None;
    }
    let ct = me_mix.flight.contact;
    let to_center = (c.stage.center() - me.pos_x).signum();
    let offstage = c.stage.offstage(me.pos_x, me.pos_y) || me.pos_y < -3.0;

    let o = &c.now.opponent;
    let away = (me.pos_x - o.pos_x).signum();
    let dunked = c.mu.name.to_lowercase().contains("terry") && (o.pos_x - me.pos_x).abs() < 30.0 && me.speed_y < 0.0;
    let option = match ct {
        Some(k) if k.kind == crate::brain::contact::Surface::Floor && dunked => if away == to_center { 1 } else { 2 },
        Some(k) if k.kind == crate::brain::contact::Surface::Floor =>
            *me_mix.current_tech.get_or_insert_with(|| me_mix.tech.choose(&[1.0, 1.0, 1.0, 0.25], op.adaptivity(), rng)),
        _ => 0,
    };
    let had = me_mix.tech_press.is_some();
    let act = tech::decide(me, ct, frame, lat, tech::mech(), &mut me_mix.tech_press, option, to_center, offstage);
    match act {
        Some(tech::Act::Press(_)) if !had => {
            let p = me_mix.tech_press.unwrap();
            if p.kind == crate::brain::contact::Surface::Floor && me_mix.tech_attempt.is_none() { me_mix.tech_attempt = Some(frame); }
            crate::log!("[kazuyabot] f{} tech au {} : bouclier lu {} frames avant le contact prévu (f{}){}{}{}", frame, p.kind.name(),
                p.contact_at.saturating_sub(frame + lat as u64), p.contact_at,
                if p.air { ", par airdodge (plus de hitstun)" } else { "" },
                if p.jump { ", wall jump tech (saut)" } else { "" },
                match option { 1 if p.kind == crate::brain::contact::Surface::Floor => ", roll vers le centre",
                               2 if p.kind == crate::brain::contact::Surface::Floor => ", roll vers l'extérieur", _ => "" });
        }
        Some(tech::Act::Locked(since)) => {
            if let Some(k) = ct { if me_mix.tech_locked_logged != k.at {
                me_mix.tech_locked_logged = k.at;
                crate::log!("[kazuyabot] f{} tech au {} impossible : bouclier pressé il y a {} frames (anti-mash du jeu : {} frames)", frame, k.kind.name(), since, tech::mech().no_rapid);
            } }
        }
        _ => {}
    }
    act
}

pub(crate) fn wait_out_respawn(c: &Ctx) -> BotInput {
    let (me, o) = (&c.now.me, &c.now.opponent);
    let d2 = ((o.pos_x - me.pos_x).powi(2) + (o.pos_y - me.pos_y).powi(2)).sqrt();
    if d2 < 16.0 && !o.on_rebirth() && o.speed_y <= 0.5 { return BotInput { shield: true, ..n() }; }
    let side = if me.pos_x >= o.pos_x { 1.0 } else { -1.0 };
    let target = (o.pos_x + side * 28.0).clamp(c.stage.edge_left + 15.0, c.stage.edge_right - 15.0);
    let dx = target - me.pos_x;
    if dx.abs() > 4.0 { st(dx.signum() * 0.6, 0.0) } else { n() }
}
