
use crate::game_state::Frame;
use smash::lib::lua_const::*;

const RESPAWN_INVINCIBLE: u32 = 120;

pub const SHIELD_MAX: f32 = 50.0;

const BOT_DANGER_PCT: f32 = 110.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Stance {

    pub aggression: f32,

    pub kill_mode: bool,

    pub survive: bool,

    pub low_shield: bool,

    pub opp_low_shield: bool,

    pub opp_invincible: bool,

    pub bot_invincible: bool,

    pub stock_lead: i32,
}

#[derive(Default)]
pub struct MatchState {
    pub bot_deaths: i32,
    pub opp_deaths: i32,
    opp_since_respawn: u32,
    bot_since_respawn: u32,
    opp_was_rebirth: bool,
    bot_was_rebirth: bool,
}

impl MatchState {
    pub fn new() -> Self { Self { opp_since_respawn: RESPAWN_INVINCIBLE, bot_since_respawn: RESPAWN_INVINCIBLE, ..Default::default() } }

    pub fn tick(&mut self, f: &Frame, bot_died: bool, opp_died: bool) {
        if bot_died { self.bot_deaths += 1; }
        if opp_died { self.opp_deaths += 1; }
        let opp_rebirth = f.opponent.status == *FIGHTER_STATUS_KIND_REBIRTH;
        let bot_rebirth = f.me.status == *FIGHTER_STATUS_KIND_REBIRTH;

        if self.opp_was_rebirth && !opp_rebirth { self.opp_since_respawn = 0; }
        if self.bot_was_rebirth && !bot_rebirth { self.bot_since_respawn = 0; }
        self.opp_was_rebirth = opp_rebirth;
        self.bot_was_rebirth = bot_rebirth;
        self.opp_since_respawn = self.opp_since_respawn.saturating_add(1);
        self.bot_since_respawn = self.bot_since_respawn.saturating_add(1);
    }

    pub fn stance(&self, f: &Frame, kill_pct: f32, danger_pct: f32) -> Stance {
        let lead = self.opp_deaths - self.bot_deaths;
        let kill_mode = f.opponent.percent >= kill_pct * 0.95;

        let survive = f.me.percent >= (danger_pct - 15.0).min(BOT_DANGER_PCT + 30.0);
        let low_shield = f.me.shield_hp < SHIELD_MAX * 0.35;
        let opp_low_shield = f.opponent.shield_hp < SHIELD_MAX * 0.35;
        let opp_invincible = self.opp_since_respawn < RESPAWN_INVINCIBLE || f.opponent.status == *FIGHTER_STATUS_KIND_REBIRTH;
        let bot_invincible = self.bot_since_respawn < RESPAWN_INVINCIBLE;
        let mut a = 0.0;
        if kill_mode { a += 0.3; }
        if survive { a -= 0.4; }
        a -= 0.2 * lead.clamp(-2, 2) as f32;
        if bot_invincible { a += 0.6; }
        if opp_invincible { a -= 0.6; }
        Stance { aggression: a.clamp(-1.0, 1.0), kill_mode, survive, low_shield, opp_low_shield,
                 opp_invincible, bot_invincible, stock_lead: lead }
    }
}
