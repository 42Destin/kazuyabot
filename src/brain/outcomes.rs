
use crate::game_state::{FighterSnapshot, Frame};
use smash::lib::lua_const::*;

pub fn move_name(p: &FighterSnapshot) -> Option<&'static str> {
    if let Some(n) = crate::brain::kz::move_name(p) { return Some(n); }
    let s = p.status;
    Some(if s == *FIGHTER_STATUS_KIND_ATTACK { "jab" }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_S3 { "ftilt" }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_HI3 { "utilt" }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_LW3 { "dtilt" }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_DASH { "dash attack" }
        else if [*FIGHTER_STATUS_KIND_ATTACK_S4_START, *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_S4].contains(&s) { "fsmash" }
        else if [*FIGHTER_STATUS_KIND_ATTACK_HI4_START, *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_HI4].contains(&s) { "usmash" }
        else if [*FIGHTER_STATUS_KIND_ATTACK_LW4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_LW4].contains(&s) { "dsmash" }
        else if s == *FIGHTER_STATUS_KIND_ATTACK_AIR {
            let k = p.air_kind;
            if k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_F { "fair" } else if k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_B { "bair" }
            else if k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_HI { "uair" } else if k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_LW { "dair" } else { "nair" }
        }
        else if s == *FIGHTER_STATUS_KIND_THROW { "lancer" }
        else if s == *FIGHTER_STATUS_KIND_CATCH_ATTACK { "pummel" }
        else if s == *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR { "aerial (atterrissage)" }
        else { return None })
}

#[derive(Default, Clone)]
struct Combo { moves: Vec<&'static str>, damage: f32, last_key: (i32, i32, u64), last_start: u64 }

#[derive(Default)]
pub struct Outcomes {
    prev_opp_pct: f32,
    combo: Option<Combo>,

    hits: Vec<(&'static str, u32)>,
    pub hits_total: u32,
    pub combos2: u32,
    pub combos3: u32,
    best: Option<(usize, f32, String)>,

    prev_status: i32,
    pub grab_tries: u32,
    pub grab_ok: u32,
    pub throws: u32,
    pub throw_followups: u32,
    after_throw: Option<u64>,

    tech_watch: Option<(u64, u32)>,
    pub tech_ok: u32,
    pub tech_missed: u32,
}

fn opp_stuck(o: &FighterSnapshot) -> bool { o.in_hitstun() || o.in_hitlag || o.frozen || o.is_held() }

impl Outcomes {
    pub fn new() -> Self { Self::default() }

    pub fn tech_pressed(&mut self, frame: u64) { if self.tech_watch.is_none() { self.tech_watch = Some((frame, 0)); } }

    pub fn tick(&mut self, now: &Frame) {
        let (p, o) = (&now.me, &now.opponent);
        let gain = o.percent - self.prev_opp_pct;
        let landed = gain > 0.3;
        if o.percent < self.prev_opp_pct - 1.0 { self.combo = None; }
        self.prev_opp_pct = o.percent;

        if landed {
            let name = move_name(p).unwrap_or("autre");
            self.hits_total += 1;
            match self.hits.iter_mut().find(|(n, _)| *n == name) { Some(h) => h.1 += 1, None => self.hits.push((name, 1)) }
            let key = (p.status, p.air_kind, p.motion);
            let c = self.combo.get_or_insert_with(Combo::default);

            let start = now.frame_count.saturating_sub(p.motion_frame.max(0.0) as u64);
            let new_instance = c.last_key != key || start > c.last_start + 2;
            if new_instance || c.moves.is_empty() { c.moves.push(name); c.last_key = key; c.last_start = start; }
            c.damage += gain;
            if let Some(t) = self.after_throw { if now.frame_count <= t + 70 && name != "lancer" { self.throw_followups += 1; self.after_throw = None; } }
        } else if self.combo.is_some() && !opp_stuck(o) {
            let c = self.combo.take().unwrap();
            if c.moves.len() >= 2 {
                self.combos2 += 1;
                if c.moves.len() >= 3 { self.combos3 += 1; }
                let desc = c.moves.join(" > ");
                crate::log!("[kazuyabot] f{} COMBO RÉEL : {} coups, {:.0} % ({})", now.frame_count, c.moves.len(), c.damage, desc);
                if self.best.as_ref().map_or(true, |b| c.moves.len() > b.0 || (c.moves.len() == b.0 && c.damage > b.1)) {
                    self.best = Some((c.moves.len(), c.damage, desc));
                }
            }
        }

        let s = p.status;
        let catching = |x: i32| [*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN].contains(&x);
        if catching(s) && !catching(self.prev_status) { self.grab_tries += 1; }
        if (s == *FIGHTER_STATUS_KIND_CATCH_PULL || s == *FIGHTER_STATUS_KIND_CATCH_DASH_PULL) && s != self.prev_status { self.grab_ok += 1; }
        if s == *FIGHTER_STATUS_KIND_THROW && self.prev_status != s { self.throws += 1; self.after_throw = Some(now.frame_count); }
        self.prev_status = s;

        if let Some((t0, settled)) = self.tech_watch {
            let teched = [*FIGHTER_STATUS_KIND_PASSIVE, *FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_PASSIVE_WALL,
                          *FIGHTER_STATUS_KIND_PASSIVE_WALL_JUMP, *FIGHTER_STATUS_KIND_PASSIVE_CEIL].contains(&p.status);
            let bounced = [*FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR, *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
                           *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D].contains(&p.status);
            if teched {
                self.tech_ok += 1;
                let kind = if p.status == *FIGHTER_STATUS_KIND_PASSIVE_WALL_JUMP { "wall jump tech" }
                    else if p.status == *FIGHTER_STATUS_KIND_PASSIVE_WALL { "au mur" }
                    else if p.status == *FIGHTER_STATUS_KIND_PASSIVE_CEIL { "au plafond" } else { "au sol" };
                crate::log!("[kazuyabot] f{} TECH RÉUSSI {} ({} frames après le bouclier)", now.frame_count, kind, now.frame_count - t0);
                self.tech_watch = None;
            } else if bounced {
                self.tech_missed += 1;
                crate::log!("[kazuyabot] f{} tech RATÉ : rebond contre le stage ({} frames après le bouclier)", now.frame_count, now.frame_count - t0);
                self.tech_watch = None;
            } else if p.is_lying() {
                self.tech_missed += 1;
                crate::log!("[kazuyabot] f{} tech RATÉ : à terre ({} frames après le bouclier)", now.frame_count, now.frame_count - t0);
                self.tech_watch = None;
            } else if p.grounded {

                if settled >= 4 {
                    crate::log!("[kazuyabot] f{} pas de tech nécessaire : atterri debout (statut {})", now.frame_count, p.status);
                    self.tech_watch = None;
                } else { self.tech_watch = Some((t0, settled + 1)); }
            } else if now.frame_count > t0 + 90 {
                self.tech_watch = None;
            }
        }
    }

    pub fn hits_of(&self, name: &str) -> u32 { self.hits.iter().filter(|h| h.0 == name).map(|h| h.1).sum() }
    pub fn summary(&self) -> String {
        let mut hits: Vec<_> = self.hits.clone();
        hits.sort_by(|a, b| b.1.cmp(&a.1));
        let hits_txt: Vec<String> = hits.iter().take(8).map(|(n, k)| format!("{n} {k}")).collect();
        let best = self.best.as_ref().map(|(n, d, desc)| format!("{n} coups / {d:.0} % ({desc})")).unwrap_or_else(|| "aucun".into());
        format!("touches {} [{}] | combos réels : {} de 2+ coups, {} de 3+, record {} | grabs {}/{} essais, lancers {}, suite qui touche après un lancer {} | techs réussis {}, ratés {}",
            self.hits_total, hits_txt.join(", "), self.combos2, self.combos3, best, self.grab_ok, self.grab_tries,
            self.throws, self.throw_followups, self.tech_ok, self.tech_missed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snap(status: i32) -> FighterSnapshot { FighterSnapshot { status, valid: true, can_act: true, ..Default::default() } }
    #[test]
    fn counts_a_real_combo_and_ignores_single_hits() {
        let mut o = Outcomes::new();
        let mut f = Frame { me: snap(*FIGHTER_STATUS_KIND_ATTACK_HI3), opponent: snap(0), frame_count: 1 };

        for _ in 0..4 { f.frame_count += 1; f.opponent.percent += 1.0; f.opponent.hitstun_left = 10.0; o.tick(&f); }

        f.me.status = *FIGHTER_STATUS_KIND_ATTACK_AIR; f.me.air_kind = *FIGHTER_COMMAND_ATTACK_AIR_KIND_HI;
        f.frame_count += 1; f.opponent.percent += 9.0; o.tick(&f);

        f.frame_count += 1; f.opponent.hitstun_left = 0.0; o.tick(&f);
        assert_eq!(o.combos2, 1);
        assert_eq!(o.best.as_ref().unwrap().0, 2, "utilt > uair = 2 coups");

        f.frame_count += 1; f.opponent.percent += 5.0; f.opponent.hitstun_left = 10.0; o.tick(&f);
        f.frame_count += 1; f.opponent.hitstun_left = 0.0; o.tick(&f);
        assert_eq!(o.combos2, 1);
    }
    #[test]
    fn tech_is_classified_after_landing() {
        let mut o = Outcomes::new();
        let mut f = Frame { me: snap(*FIGHTER_STATUS_KIND_DAMAGE_FALL), opponent: snap(0), frame_count: 10 };
        o.tech_pressed(10);
        f.me.grounded = true; f.me.status = *FIGHTER_STATUS_KIND_ESCAPE_AIR; f.frame_count = 12; o.tick(&f);
        assert!(o.tech_watch.is_some(), "pas de verdict sur la première frame au sol");
        f.me.status = *FIGHTER_STATUS_KIND_PASSIVE; f.frame_count = 13; o.tick(&f);
        assert_eq!(o.tech_ok, 1);
    }
}
