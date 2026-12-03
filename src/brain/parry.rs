
use crate::brain::rng::Rng;
use crate::game_state::Frame;
use crate::input::BotInput;
use std::collections::HashMap;
use smash::lib::lua_const::*;

pub const PARRY_RATE: f32 = crate::config::PARRY_RATE;

const TARGET: f32 = 2.0;

const MAX_ACTIVE: u16 = 6;

const MELEE_RANGE: f32 = 35.0;

#[derive(Default)]
pub struct Parry {

    timings: HashMap<u64, f32>,

    reach: HashMap<u64, f32>,

    stats: HashMap<u64, (u32, u32)>,

    adjust: HashMap<u64, f32>,

    watch_dx: f32,
    fails_total: u32,

    tried: Option<(u64, u64)>,

    release_left: u32,

    watch: u32,
    watch_motion: u64,

    parried_key: Option<(u64, u64)>,

    held: u32,

    sent_held: u32,
    prev_opp_frame: f32,
    prev_bot_damage: f32,
    prev_bot_status: i32,
    prev_shield_hp: f32,

    parried_for: u32,
    logged: u32,
    pub attempts: u32,
    pub successes: u32,

    pub free_parries: u32,

    stun_cap: u32,

    moves: &'static [crate::brain::movedb::OppMove],
}

#[derive(Default)]
pub struct ShieldBridge { sent: u32, bridged: u32 }

impl ShieldBridge {
    pub fn apply(&mut self, f: &Frame, mut i: BotInput, lat_extra: u32) -> BotInput {
        let me = &f.me;
        let idle = !i.shield && !i.attack && !i.special && !i.jump && !i.grab && i.raw.is_none()
            && i.stick_x.abs() < 20 && i.stick_y.abs() < 20 && i.cstick_x == 0 && i.cstick_y == 0;
        let shown = me.in_shield || me.shield_stun || [*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_OFF, *FIGHTER_STATUS_KIND_GUARD_DAMAGE].contains(&me.status);
        if shown { self.bridged = 0; }
        if lat_extra >= 2 && idle && self.sent > 0 && !shown && me.grounded && !me.in_hitstun() && !me.is_held() && self.bridged < lat_extra + 2 {
            i.shield = true;
            self.bridged += 1;
        } else if !i.shield { self.bridged = 0; }
        self.sent = if i.shield { self.sent + 1 } else { 0 };
        i
    }
}

const INTACT_LOSS: f32 = 0.3;

impl Parry {

    pub fn observe(&mut self, f: &Frame) {
        let o = &f.opponent;
        let me = &f.me;
        let dx = (o.pos_x - me.pos_x).abs();
        let close = dx < MELEE_RANGE && (o.pos_y - me.pos_y).abs() < MELEE_RANGE;

        let shield_hit = me.shield_stun && self.prev_bot_status != *FIGHTER_STATUS_KIND_GUARD_DAMAGE;
        let body_hit = me.percent > self.prev_bot_damage + 0.5;
        if (shield_hit || body_hit) && close && o.motion != 0 {
            let e = self.timings.entry(o.motion).or_insert(o.motion_frame);

            *e = if o.motion_frame < *e { o.motion_frame } else { 0.8 * *e + 0.2 * o.motion_frame };
            let r = self.reach.entry(o.motion).or_insert(dx);
            if dx > *r { *r = dx.min(30.0); }
        }
        if self.watch > 0 {
            self.watch -= 1;

            let frozen = (o.motion_frame - self.prev_opp_frame).abs() < 1e-3 && o.motion != 0;
            let dropping = me.status == *FIGHTER_STATUS_KIND_GUARD_OFF;

            let intact = shield_hit && me.shield_hp >= self.prev_shield_hp - INTACT_LOSS && self.prev_shield_hp > 0.0;
            if !body_hit && close && (intact || ((o.in_hitlag || frozen) && dropping && !me.shield_stun && o.motion == self.watch_motion)) {
                self.successes += 1;
                self.parried_key = Some((o.motion, o.motion_frame.max(0.0) as u64));
                self.parried_for = 20;
                self.watch = 0;
                self.release_left = 0;
                self.stats.entry(self.watch_motion).or_insert((0, 0)).0 += 1;
                crate::log!("[kazuyabot] f{} PARRY RÉUSSI sur son coup 0x{:x} ({} / {} tentatives) : punition", f.frame_count, o.motion, self.successes, self.attempts);
            } else if body_hit || shield_hit || self.watch == 0 {
                let why = if body_hit { "touché pendant le shield drop (son coup est arrivé trop tard)" }
                          else if shield_hit { "bloqué normalement (bouclier lâché trop tard)" } else { "son coup n'est pas arrivé" };

                if body_hit { let a = self.adjust.entry(self.watch_motion).or_insert(0.0); *a = (*a + 2.0).min(6.0); }
                else if shield_hit { let a = self.adjust.entry(self.watch_motion).or_insert(0.0); *a = (*a - 1.0).max(-3.0); }
                else { let r = self.reach.entry(self.watch_motion).or_insert(self.watch_dx); *r = (self.watch_dx - 1.5).max(6.0).min(*r); }
                let st = self.stats.entry(self.watch_motion).or_insert((0, 0));

                if !shield_hit { st.1 += 1; self.fails_total += 1; }
                if self.logged < 60 { self.logged += 1; crate::log!("[kazuyabot] f{} parry raté sur son coup 0x{:x} : {} ({} réussis / {} ratés sur ce coup ; bouclier {:.1} -> {:.1})", f.frame_count, self.watch_motion, why, st.0, st.1, self.prev_shield_hp, me.shield_hp); }
                self.watch = 0;
            }
        }

        else {
            let intact = shield_hit && me.shield_hp >= self.prev_shield_hp - INTACT_LOSS && self.prev_shield_hp > 0.0;
            if intact && !body_hit && close && self.parried_for == 0 && o.motion != 0 {
                self.parried_key = Some((o.motion, o.motion_frame.max(0.0) as u64));
                self.parried_for = 20;
                self.release_left = 0;
                self.free_parries += 1;
                crate::log!("[kazuyabot] f{} PARRY (sans l'avoir cherché) sur son coup 0x{:x} : punition (n°{})", f.frame_count, o.motion, self.free_parries);
            }
        }

        if self.parried_for == 20 { self.stun_cap = 45; }
        self.stun_cap = self.stun_cap.saturating_sub(1);
        let stunned = me.shield_stun || me.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE || me.status == *FIGHTER_STATUS_KIND_GUARD_OFF;
        if self.parried_for > 0 && stunned && self.stun_cap > 0 { self.parried_for = self.parried_for.max(13); }
        self.parried_for = self.parried_for.saturating_sub(1);
        self.prev_opp_frame = o.motion_frame;
        self.prev_bot_damage = me.percent;
        self.prev_bot_status = me.status;
        self.prev_shield_hp = me.shield_hp;
    }

    pub fn just_parried(&self) -> bool { self.parried_for > 0 }

    pub fn to_text(&self) -> String {
        let mut keys: Vec<u64> = self.timings.keys().chain(self.reach.keys()).chain(self.adjust.keys()).chain(self.stats.keys()).copied().collect();
        keys.sort(); keys.dedup();
        let mut t = String::new();
        for k in keys {
            let (ok, ko) = self.stats.get(&k).copied().unwrap_or((0, 0));
            t.push_str(&format!("{:x} {:.2} {:.2} {:.1} {} {}\n", k, self.timings.get(&k).copied().unwrap_or(-1.0), self.reach.get(&k).copied().unwrap_or(-1.0),
                                self.adjust.get(&k).copied().unwrap_or(0.0), ok, ko));
        }
        t
    }

    pub fn load_text(&mut self, t: &str) -> usize {
        let mut n = 0;
        for l in t.lines() {
            let v: Vec<&str> = l.split_whitespace().collect();
            if v.len() != 6 { continue; }
            let Ok(k) = u64::from_str_radix(v[0], 16) else { continue };
            let f = |i: usize| v[i].parse::<f32>().unwrap_or(-1.0);
            if f(1) >= 0.0 { self.timings.insert(k, f(1)); }
            if f(2) >= 0.0 { self.reach.insert(k, f(2)); }
            if f(3).abs() > 0.05 { self.adjust.insert(k, f(3).clamp(-3.0, 6.0)); }
            let (ok, ko) = (v[4].parse::<u32>().unwrap_or(0), v[5].parse::<u32>().unwrap_or(0));
            if ok + ko > 0 { self.stats.insert(k, (ok.min(40), ko / 2)); }
            n += 1;
        }
        n
    }
    pub fn has_data(&self) -> bool { !(self.timings.is_empty() && self.stats.is_empty() && self.adjust.is_empty()) }

    pub fn set_moves(&mut self, moves: &'static [crate::brain::movedb::OppMove]) -> bool {
        if std::ptr::eq(self.moves.as_ptr(), moves.as_ptr()) && self.moves.len() == moves.len() && !moves.is_empty() { return false; }
        self.set_moves_inner(moves);
        true
    }
    fn set_moves_inner(&mut self, moves: &'static [crate::brain::movedb::OppMove]) {
        self.moves = moves;
        self.timings.clear();
        self.reach.clear();
        self.stats.clear();
        self.adjust.clear();
        self.fails_total = 0;
    }

    fn hit_frame(&self, motion: u64) -> Option<f32> {
        let db = crate::brain::movedb::lookup(self.moves, motion).map(|m| m.first as f32 - 1.0);
        match (self.timings.get(&motion).copied(), db) {
            (Some(t), Some(d)) => Some(t.min(d)),
            (t, d) => t.or(d),
        }
    }

    pub fn decide(&mut self, f: &Frame, planned: &BotInput, _rng: &mut Rng) -> Option<BotInput> {
        let o = &f.opponent;
        let me = &f.me;
        self.held = if me.in_shield { self.held + 1 } else { 0 };
        let prev_sent = self.sent_held;
        self.sent_held = if planned.shield { self.sent_held + 1 } else { 0 };

        if self.parried_for > 0 {

            let same = self.parried_key.map_or(true, |(mo, mf)| mo == o.motion && (o.motion_frame.max(0.0) as u64) + 1 >= mf);
            let coming = o.lag_left > 0 && !o.in_hitstun()
                && crate::brain::movedb::lookup(self.moves, o.motion).map_or(false, |m| o.motion_frame < m.first as f32 - 0.5);
            if same || !coming { self.release_left = 0; return None; }
            self.parried_for = 0;
        }
        if self.release_left > 0 {
            self.release_left -= 1;
            return Some(BotInput::neutral());
        }
        let attacking = o.lag_left > 0 && !o.in_hitstun();
        if !attacking { return None; }

        let blocking = (me.in_shield || prev_sent >= 2) && !me.shield_stun && planned.shield && me.grounded;
        if !blocking { return None; }
        let m = crate::brain::movedb::lookup(self.moves, o.motion)?;
        if m.charged || m.last.saturating_sub(m.first) > MAX_ACTIVE { return None; }
        let rising = [*FIGHTER_STATUS_KIND_CLIFF_ATTACK, *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK].contains(&o.status);
        if !o.grounded && !rising { return None; }

        let start = f.frame_count.saturating_sub(o.motion_frame.max(0.0) as u64);
        if self.tried.map_or(false, |(mo, s)| mo == o.motion && s.abs_diff(start) <= 3) { return None; }

        if let Some(&(ok, ko)) = self.stats.get(&o.motion) { if ko >= 3 && ok * 2 < ko { return None; } }

        if (self.fails_total >= 6 && self.successes == 0) || (self.fails_total >= 10 && self.successes * 3 < self.fails_total) {
            if self.logged < 61 { self.logged = 61; crate::log!("[kazuyabot] parry COUPÉ pour cette session ({} réussis, {} ratés) : blocage normal", self.successes, self.fails_total); }
            return None;
        }

        let dx = (o.pos_x - me.pos_x).abs();
        let reach = self.reach.get(&o.motion).copied().unwrap_or(if rising { 26.0 } else if m.first <= 6 { 12.0 } else { 16.0 });
        let closing = ((me.pos_x - o.pos_x).signum() * o.speed_x).max(0.0) * 3.0;
        if dx - closing > reach + 1.5 || (o.pos_y - me.pos_y).abs() > 12.0 { return None; }
        let lat = crate::input::LAT_NOW.load(std::sync::atomic::Ordering::Relaxed).max(1) as f32;
        let h = self.hit_frame(o.motion)? + self.adjust.get(&o.motion).copied().unwrap_or(0.0);

        let g = h - o.motion_frame - lat + 1.0;
        let late = (4.0 - (self.held as f32 + lat).max(prev_sent as f32)).max(0.0);
        if g <= TARGET + 0.5 && g - late >= 0.5 {
            self.attempts += 1;
            self.tried = Some((o.motion, start));
            self.release_left = 5;
            self.sent_held = 0;
            self.watch = 9 + lat as u32 - 1;
            self.watch_motion = o.motion;
            self.watch_dx = dx;
            if self.logged < 60 {
                crate::log!("[kazuyabot] f{} PARRY : bouclier lâché sur son coup 0x{:x} (frame {:.0} de son animation, contact prévu frame {:.0} : frame {:.0} du shield drop ; lui à {:.0})",
                            f.frame_count, o.motion, o.motion_frame, h, g - late, dx);
            }
            return Some(BotInput::neutral());
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::FighterSnapshot;
    fn frame(k: u64, opp_motion: u64, opp_motion_frame: f32, shield: bool) -> Frame {
        let mut f = Frame::default();
        f.frame_count = 100 + k;
        f.me = FighterSnapshot { valid: true, grounded: true, in_shield: shield, status: if shield { *FIGHTER_STATUS_KIND_GUARD } else { *FIGHTER_STATUS_KIND_GUARD_OFF }, ..Default::default() };
        f.opponent = FighterSnapshot { valid: true, grounded: true, pos_x: 10.0, motion: opp_motion, motion_frame: opp_motion_frame, lag_left: 20, ..Default::default() };
        f
    }

    #[test]
    fn releases_the_shield_so_the_hit_lands_in_the_window() {
        let mut p = Parry::default();
        p.set_moves(crate::brain::movedb::moves_of("terry"));
        let mut rng = Rng::new(7);
        let shield = BotInput { shield: true, ..BotInput::neutral() };
        for (motion, first, name) in [(0x9055b74c4u64, 3.0f32, "jab 2"), (0xa18b4d5e5, 6.0, "coup bas"), (0x9725c4452, 7.0, "jab 3")] {

            for k in 0..5u64 { let f = frame(k, 0, 0.0, true); p.observe(&f); let mut f2 = f; f2.opponent.lag_left = 0; assert!(p.decide(&f2, &shield, &mut rng).is_none()); }
            let mut released_at: Option<f32> = None;
            for mf in 0..(first as u64 + 2) {
                let f = frame(10 + mf, motion, mf as f32, released_at.is_none());
                p.observe(&f);
                if let Some(i) = p.decide(&f, &shield, &mut rng) {
                    assert!(!i.shield);
                    if released_at.is_none() { released_at = Some(mf as f32); }
                }
            }
            let r = released_at.unwrap_or_else(|| panic!("{name} : bouclier jamais lâché"));

            let drop_frame = (first - 1.0) - (r + 1.0) + 1.0;
            println!("{name} : bouclier lâché à la frame {r} de son animation -> contact à la frame {drop_frame} du shield drop");
            assert!((1.0..=5.0).contains(&drop_frame), "{name} : contact hors de la fenêtre ({drop_frame})");
            p.tried = None; p.release_left = 0; p.watch = 0; p.held = 0;
        }
        assert_eq!(p.attempts, 3);
    }

    #[test]
    fn no_parry_on_unpredictable_hits() {
        let mut p = Parry::default();
        p.set_moves(crate::brain::movedb::moves_of("terry"));
        let mut rng = Rng::new(3);
        let shield = BotInput { shield: true, ..BotInput::neutral() };

        for motion in [0xc3a4e2597u64, 0xb6c751ced] {
            for k in 0..5u64 { let f = frame(k, 0, 0.0, true); p.observe(&f); }
            for mf in 0..24u64 { let f = frame(10 + mf, motion, mf as f32, true); p.observe(&f); assert!(p.decide(&f, &shield, &mut rng).is_none(), "0x{motion:x} frame {mf}"); }
        }

        for mf in 0..8u64 { let mut f = frame(40 + mf, 0x99c52257e, mf as f32, true); f.opponent.pos_x = 25.0; p.observe(&f); assert!(p.decide(&f, &shield, &mut rng).is_none()); }
        assert_eq!(p.attempts, 0);
    }

    #[test]
    fn a_shield_not_yet_on_screen_is_not_dropped_by_idle_frames() {
        let sh = BotInput { shield: true, ..BotInput::neutral() };
        let free = |k: u64| { let mut f = frame(k, 0, 0.0, false); f.me.status = *FIGHTER_STATUS_KIND_LANDING; f };
        let mut b = ShieldBridge::default();
        let mut out = vec![];
        for k in 0..2u64 { out.push(b.apply(&free(k), sh, 5).shield); }
        for k in 2..6u64 { out.push(b.apply(&free(k), BotInput::neutral(), 5).shield); }
        assert_eq!(out, vec![true; 6], "bouclier lâché avant d'être affiché");

        assert!(!b.apply(&frame(6, 0, 0.0, true), BotInput::neutral(), 5).shield);

        let mut b = ShieldBridge::default();
        b.apply(&free(0), sh, 5);
        let held = (1..20u64).filter(|k| b.apply(&free(*k), BotInput::neutral(), 5).shield).count();
        assert_eq!(held, 7);

        let mut b = ShieldBridge::default();
        b.apply(&free(0), sh, 5);
        assert!(!b.apply(&free(1), BotInput::stick(1.0, 0.0), 5).shield);
        let mut b = ShieldBridge::default();
        b.apply(&free(0), sh, 0);
        assert!(!b.apply(&free(1), BotInput::neutral(), 0).shield);
    }

    #[test]
    fn a_parry_right_after_a_held_shield_frame_is_seen() {
        for (loss, parried) in [(0.0f32, true), (0.15, true), (1.2, false)] {
            let mut p = Parry::default();
            p.set_moves(crate::brain::movedb::moves_of("terry"));
            let mut f = frame(0, 0x99c52257e, 2.0, true);
            f.me.shield_hp = 47.7;
            p.observe(&f);
            let mut g = frame(1, 0x99c52257e, 3.0, true);
            g.me.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; g.me.shield_stun = true; g.me.shield_hp = 47.7 - loss;
            p.observe(&g);
            assert_eq!(p.just_parried(), parried, "perte {loss}");
        }
    }
}
