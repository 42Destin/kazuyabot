
use crate::game_state::FighterSnapshot;
use crate::input::BotInput;
use serde::{Deserialize, Serialize};
use smash::lib::lua_const::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Intent { Grab, GroundSmash, Aerial, Shield }

const INTENTS: [Intent; 4] = [Intent::Grab, Intent::GroundSmash, Intent::Aerial, Intent::Shield];
fn idx(i: Intent) -> usize { INTENTS.iter().position(|x| *x == i).unwrap() }
fn name(i: Intent) -> &'static str {
    match i { Intent::Grab => "grab", Intent::GroundSmash => "smash au sol", Intent::Aerial => "aerial", Intent::Shield => "bouclier" }
}

fn n_modes(i: Intent) -> u32 {
    match i {
        Intent::Grab => crate::input::GRAB_MODES.len() as u32,
        Intent::GroundSmash => crate::input::SMASH_MODES.len() as u32,
        Intent::Aerial => crate::input::AERIAL_MODES.len() as u32,
        Intent::Shield => 1,
    }
}
fn mode_name(i: Intent, m: u32) -> &'static str {
    match i {
        Intent::Grab => crate::input::GRAB_MODES[m as usize],
        Intent::GroundSmash => crate::input::SMASH_MODES[m as usize],
        Intent::Aerial => crate::input::AERIAL_MODES[m as usize],
        Intent::Shield => "bouclier + maintien",
    }
}

const WINDOW: u64 = 6;

const SWITCH_AFTER: u32 = 3;

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct Counts { pub ok: u32, pub fail: u32 }

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct InputsFile {
    pub grab_mode: u32,
    pub smash_mode: u32,
    pub aerial_mode: u32,

    pub counts: Vec<Vec<Counts>>,

    #[serde(default)]
    pub v: u32,
}

#[derive(Clone, Copy, Debug)]
struct Pending { intent: Intent, at: u64, mode: u32, status: i32,

    dir: (i8, i8) }

pub struct InputCheck {
    pub modes: [u32; 4],
    counts: Vec<Vec<Counts>>,
    fails_in_row: [u32; 4],
    prev: BotInput,
    pending: Option<Pending>,

    pub changed: bool,
}

fn ground_free(s: i32) -> bool {
    [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_WALK, *FIGHTER_STATUS_KIND_WALK_BRAKE, *FIGHTER_STATUS_KIND_DASH,
     *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_RUN_BRAKE, *FIGHTER_STATUS_KIND_TURN, *FIGHTER_STATUS_KIND_TURN_DASH,
     *FIGHTER_STATUS_KIND_TURN_RUN, *FIGHTER_STATUS_KIND_TURN_RUN_BRAKE, *FIGHTER_STATUS_KIND_SQUAT,
     *FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_STATUS_KIND_SQUAT_RV].contains(&s)
}
fn air_free(s: i32) -> bool {
    [*FIGHTER_STATUS_KIND_JUMP, *FIGHTER_STATUS_KIND_JUMP_AERIAL, *FIGHTER_STATUS_KIND_FALL, *FIGHTER_STATUS_KIND_FALL_AERIAL].contains(&s)
}

fn smash_dir(s: i32) -> Option<i8> {
    if [*FIGHTER_STATUS_KIND_ATTACK_HI4_START, *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_HI4].contains(&s) { Some(1) }
    else if [*FIGHTER_STATUS_KIND_ATTACK_LW4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_LW4].contains(&s) { Some(-1) }
    else if [*FIGHTER_STATUS_KIND_ATTACK_S4_START, *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_S4].contains(&s) { Some(0) }
    else { None }
}
fn smash_name(d: i8) -> &'static str { match d { 1 => "usmash", -1 => "dsmash", _ => "fsmash" } }

fn reached(i: Intent, s: i32) -> bool {
    match i {
        Intent::Grab => [*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN,
                         *FIGHTER_STATUS_KIND_CATCH_PULL, *FIGHTER_STATUS_KIND_CATCH_DASH_PULL, *FIGHTER_STATUS_KIND_CATCH_WAIT].contains(&s)

            || (crate::brain::kz::is_kazuya() && [*FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE, *FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_CATCH,
                    *FIGHTER_DEMON_STATUS_KIND_CATCH_COMMAND].contains(&s)),
        Intent::GroundSmash => [*FIGHTER_STATUS_KIND_ATTACK_S4_START, *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_S4,
                                *FIGHTER_STATUS_KIND_ATTACK_HI4_START, *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_HI4,
                                *FIGHTER_STATUS_KIND_ATTACK_LW4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_LW4].contains(&s),
        Intent::Aerial => s == *FIGHTER_STATUS_KIND_ATTACK_AIR,
        Intent::Shield => [*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_DAMAGE,
                           *FIGHTER_STATUS_KIND_ESCAPE, *FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B].contains(&s),
    }
}

impl InputCheck {
    pub fn new() -> Self {
        Self { modes: [0; 4], counts: INTENTS.iter().map(|i| vec![Counts::default(); n_modes(*i) as usize]).collect(),
               fails_in_row: [0; 4], prev: BotInput::default(), pending: None, changed: true }
    }

    fn path() -> &'static str { "sd:/ultimate/kazuyabot/learned/inputs.toml" }

    pub fn load() -> Self {
        let mut s = Self::new();
        if let Some(f) = std::fs::read_to_string(Self::path()).ok().and_then(|t| toml::from_str::<InputsFile>(&t).ok()) {
            s.modes[idx(Intent::Grab)] = f.grab_mode.min(n_modes(Intent::Grab) - 1);
            s.modes[idx(Intent::GroundSmash)] = f.smash_mode.min(n_modes(Intent::GroundSmash) - 1);
            s.modes[idx(Intent::Aerial)] = f.aerial_mode.min(n_modes(Intent::Aerial) - 1);
            for (i, row) in f.counts.iter().enumerate().take(4) {
                for (m, c) in row.iter().enumerate() { if m < s.counts[i].len() { s.counts[i][m] = *c; } }
            }
            if f.v < 51 {
                let i = idx(Intent::GroundSmash);
                s.modes[i] = 0;
                for c in s.counts[i].iter_mut() { *c = Counts::default(); }
            }
        }
        s
    }

    pub fn save(&self) {
        let f = InputsFile { grab_mode: self.modes[0], smash_mode: self.modes[1], aerial_mode: self.modes[2], counts: self.counts.clone(), v: 51 };
        if let Ok(t) = toml::to_string(&f) { crate::log::write_async(Self::path().to_string(), t); }
    }

    pub fn apply(&mut self) {
        use std::sync::atomic::Ordering::Relaxed;
        crate::input::GRAB_MODE.store(self.modes[0], Relaxed);
        crate::input::SMASH_MODE.store(self.modes[1], Relaxed);
        crate::input::AERIAL_MODE.store(self.modes[2], Relaxed);
        self.changed = false;
    }

    pub fn tick(&mut self, sent: &BotInput, p: &FighterSnapshot, frame: u64) {
        if let Some(pd) = self.pending {
            if reached(pd.intent, p.status) {

                let want = if pd.dir.1 > 40 { 1 } else if pd.dir.1 < -40 { -1 } else { 0 };
                let ok = pd.intent != Intent::GroundSmash || smash_dir(p.status) == Some(want);
                if !ok {
                    crate::log!("[kazuyabot] f{} smash demandé : {}, sorti : {} (méthode « {} »)", frame, smash_name(want),
                                smash_dir(p.status).map_or("?", smash_name), mode_name(pd.intent, pd.mode));
                }
                self.record(pd, ok);
                self.pending = None;
            } else if p.in_hitstun() || p.is_held() || (pd.intent == Intent::Aerial) == p.grounded {

                self.pending = None;
            } else if frame >= pd.at + WINDOW {
                crate::log!("[kazuyabot] f{} input sans effet : {} (méthode « {} », statut avant {}, après {})",
                            frame, name(pd.intent), mode_name(pd.intent, pd.mode), pd.status, p.status);
                self.record(pd, false);
                self.pending = None;
            }
        }

        if sent.raw.is_some() { self.prev = *sent; return; }
        if self.pending.is_none() && p.can_act && !p.in_hitstun() {
            let cst = sent.cstick_x != 0 || sent.cstick_y != 0;
            let prev_cst = self.prev.cstick_x != 0 || self.prev.cstick_y != 0;

            let air_attack = !p.grounded && air_free(p.status) && cst && !prev_cst;
            let intent = if sent.grab && !self.prev.grab && p.grounded && ground_free(p.status) { Some(Intent::Grab) }
                else if cst && !prev_cst && p.grounded && ground_free(p.status) && p.status != *FIGHTER_STATUS_KIND_DASH
                        && p.status != *FIGHTER_STATUS_KIND_RUN { Some(Intent::GroundSmash) }
                else if air_attack { Some(Intent::Aerial) }

                else if sent.shield && !self.prev.shield && !sent.attack && p.grounded && ground_free(p.status)
                        && ![*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_TURN_DASH, *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_TURN_RUN].contains(&p.status) { Some(Intent::Shield) }
                else { None };
            if let Some(i) = intent {
                self.pending = Some(Pending { intent: i, at: frame, mode: self.modes[idx(i)], status: p.status, dir: (sent.cstick_x, sent.cstick_y) });
            }
        }
        self.prev = *sent;
    }

    fn record(&mut self, pd: Pending, ok: bool) {
        let i = idx(pd.intent);
        if pd.mode != self.modes[i] { return; }
        let c = &mut self.counts[i][pd.mode as usize];
        if ok { c.ok += 1; self.fails_in_row[i] = 0; } else { c.fail += 1; self.fails_in_row[i] += 1; }
        let never_worked = self.counts[i][pd.mode as usize].ok == 0;
        if !ok && never_worked && self.fails_in_row[i] >= SWITCH_AFTER && n_modes(pd.intent) > 1 {
            let next = self.next_mode(pd.intent);
            crate::log!("[kazuyabot] {} : la méthode « {} » ne marche pas ({} ratés de suite) -> essai de « {} »",
                        name(pd.intent), mode_name(pd.intent, pd.mode), self.fails_in_row[i], mode_name(pd.intent, next));
            self.modes[i] = next;
            self.fails_in_row[i] = 0;
            self.changed = true;
        }
        if ok && self.counts[i][pd.mode as usize].ok == 1 {
            crate::log!("[kazuyabot] {} : la méthode « {} » marche", name(pd.intent), mode_name(pd.intent, pd.mode));
        }
    }

    fn next_mode(&self, intent: Intent) -> u32 {
        let i = idx(intent);
        let n = n_modes(intent);
        let cur = self.modes[i];
        for k in 1..n {
            let m = (cur + k) % n;
            let c = self.counts[i][m as usize];
            if c.fail < SWITCH_AFTER || c.ok > 0 { return m; }
        }

        (cur + 1) % n
    }

    pub fn summary(&self) -> String {
        INTENTS.iter().enumerate().map(|(i, it)| {
            let m = self.modes[i];
            let c = self.counts[i][m as usize];
            format!("{} {}/{} (« {} »)", name(*it), c.ok, c.ok + c.fail, mode_name(*it, m))
        }).collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn me_in(status: i32, grounded: bool) -> FighterSnapshot {
        FighterSnapshot { status, grounded, can_act: true, valid: true, ..Default::default() }
    }
    #[test]
    fn switches_grab_method_when_nothing_happens() {
        let mut c = InputCheck::new();
        let grab = BotInput { grab: true, ..Default::default() };
        let mut f = 0u64;
        for _ in 0..3 {

            c.tick(&grab, &me_in(*FIGHTER_STATUS_KIND_WAIT, true), f); f += 1;
            for _ in 0..WINDOW { c.tick(&BotInput::default(), &me_in(*FIGHTER_STATUS_KIND_WAIT, true), f); f += 1; }
        }
        assert_eq!(c.modes[0], 1, "3 grabs sans effet -> méthode suivante");

        c.tick(&grab, &me_in(*FIGHTER_STATUS_KIND_WAIT, true), f); f += 1;
        c.tick(&BotInput::default(), &me_in(*FIGHTER_STATUS_KIND_CATCH, true), f);
        assert_eq!(c.modes[0], 1);
        assert_eq!(c.counts[0][1].ok, 1);
    }
    #[test]
    fn working_method_is_kept_despite_a_miss() {
        let mut c = InputCheck::new();
        let fair = BotInput { cstick_x: 127, ..Default::default() };
        let mut f = 0u64;
        c.tick(&fair, &me_in(*FIGHTER_STATUS_KIND_FALL, false), f); f += 1;
        c.tick(&BotInput::default(), &me_in(*FIGHTER_STATUS_KIND_ATTACK_AIR, false), f); f += 1;
        for _ in 0..5 {
            c.tick(&fair, &me_in(*FIGHTER_STATUS_KIND_FALL, false), f); f += 1;
            for _ in 0..WINDOW { c.tick(&BotInput::default(), &me_in(*FIGHTER_STATUS_KIND_FALL, false), f); f += 1; }
        }
        assert_eq!(c.modes[2], 0, "une méthode qui a marché n'est pas abandonnée");
    }
    #[test]
    fn busy_or_hit_is_not_a_failure() {
        let mut c = InputCheck::new();
        let grab = BotInput { grab: true, ..Default::default() };
        let mut busy = me_in(*FIGHTER_STATUS_KIND_LANDING, true); busy.can_act = false;
        let none = BotInput::default();
        for f in 0..40 { c.tick(if f % 7 == 0 { &grab } else { &none }, &busy, f); }
        assert_eq!(c.counts[0][0].fail, 0, "pas de verdict quand Kazuya ne pouvait pas agir");
    }
}
