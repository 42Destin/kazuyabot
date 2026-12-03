
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Matchup {
    pub name: String,

    pub weight: f32,
    pub fall_speed: f32,
    pub gravity: f32,
    pub fastfaller: bool,

    pub threat_range: f32,

    pub fastest_oos_frame: u32,

    pub has_projectile: bool,

    pub zoner: bool,

    pub recovery: Recovery,

    pub recovery_has_hitbox: bool,

    pub strong_juggle: bool,

    pub fastest_oos_move: String,

    pub counter: bool,

    pub counter_on_neutral_b: bool,

    pub reflects_projectiles: bool,

    pub command_grab: bool,

    pub weak_hit_armor: bool,

    pub can_tech_footstool: bool,

    pub notes: String,

    pub airdodge_frame: u32,

    pub escape_frame: u32,
    pub escape_option: String,

    pub combo_food: i32,

    pub kazuyamishima: KzSheet,

    pub plan: GamePlan,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct KzSheet {

    pub dthrow_ewgf: i32,

    pub nair_ewgf: i32,
    pub nair_utilt: i32,
    pub nair_cjab: i32,

    pub trip_ewgf: i32,
    pub trip_utilt: i32,

    pub cjab_ewgf: i32,

    pub tsunami_ewgf: i32,

    pub dgf_fsmash: i32,
    pub dgf_tipper: i32,

    pub ewgf_nair_dgf: [f32; 4],

    pub ewgf_nair_dgf_fh_low: bool,

    pub ewgf_block_adv: i32,
    pub ewgf_block_trip: i32,

    pub du_ledge_hits: i32,
    pub du_ledge_2frame: i32,

    pub rapid_jab: bool,
    pub rapid_jab_armor_until: f32,

    pub notes: Vec<String>,
}

impl Default for KzSheet {
    fn default() -> Self {
        Self { dthrow_ewgf: -1, nair_ewgf: -1, nair_utilt: -1, nair_cjab: -1, trip_ewgf: -1, trip_utilt: -1, cjab_ewgf: -1,
               tsunami_ewgf: -1, dgf_fsmash: -1, dgf_tipper: -1, ewgf_nair_dgf: [-1.0; 4], ewgf_nair_dgf_fh_low: false,
               ewgf_block_adv: 2, ewgf_block_trip: 0, du_ledge_hits: -1, du_ledge_2frame: -1, rapid_jab: false,
               rapid_jab_armor_until: -1.0, notes: Vec::new() }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct GamePlan {

    pub danger: Vec<String>,

    pub neutral: Vec<String>,

    pub punish: Vec<String>,

    pub combos: Vec<String>,

    pub edgeguard: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct ComboFacts {
    pub dthrow_ewgf: i32, pub nair_ewgf: i32, pub nair_utilt: i32, pub nair_cjab: i32,
    pub trip_ewgf: i32, pub trip_utilt: i32, pub cjab_ewgf: i32, pub tsunami_ewgf: i32, pub dgf_fsmash: i32,
    pub ewgf_nair_dgf: [f32; 4],
}

impl ComboFacts {

    pub const UNKNOWN: ComboFacts = ComboFacts { dthrow_ewgf: -1, nair_ewgf: -1, nair_utilt: -1, nair_cjab: -1, trip_ewgf: -1,
        trip_utilt: -1, cjab_ewgf: -1, tsunami_ewgf: -1, dgf_fsmash: -1, ewgf_nair_dgf: [-1.0; 4] };

    pub fn link(&self, prev: crate::brain::kz::data::K, next: crate::brain::kz::data::K) -> f32 {
        use crate::brain::kz::data::K::*;
        let v = match (prev, next) {
            (Nair, Ewgf) => self.nair_ewgf,
            (Nair, Utilt1 | Utilt12) => self.nair_utilt,
            (Nair, CrouchJab) => self.nair_cjab,
            (DBtilt, Ewgf) => self.trip_ewgf,
            (DBtilt, Utilt1 | Utilt12) => self.trip_utilt,
            (CrouchJab, Ewgf) => self.cjab_ewgf,
            (DFtilt1, Ewgf) => self.tsunami_ewgf,
            (Dgf, Fsmash) => self.dgf_fsmash,
            (Grab, Ewgf) => self.dthrow_ewgf,
            _ => -1,
        };
        match v { 0 => 0.0, 2 => 0.6, _ => 1.0 }
    }

    pub fn ewgf_nair_window(&self, pct: f32) -> u32 {
        let [low, reg, fh, sh] = self.ewgf_nair_dgf;
        if low < 0.0 || sh < 0.0 { return 0; }
        let max = fh.max(sh);
        if pct >= reg && pct <= max { 2 } else if pct >= low && pct <= max { 1 } else { 0 }
    }
}

impl KzSheet {
    pub fn facts(&self) -> ComboFacts {
        ComboFacts { dthrow_ewgf: self.dthrow_ewgf, nair_ewgf: self.nair_ewgf, nair_utilt: self.nair_utilt, nair_cjab: self.nair_cjab,
                     trip_ewgf: self.trip_ewgf, trip_utilt: self.trip_utilt, cjab_ewgf: self.cjab_ewgf, tsunami_ewgf: self.tsunami_ewgf,
                     dgf_fsmash: self.dgf_fsmash, ewgf_nair_dgf: self.ewgf_nair_dgf }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Default)]
pub enum Recovery {
    #[default]
    Linear,
    Tether,
    Flexible,
    Teleport,
}

impl Default for Matchup {
    fn default() -> Self {

        Self {
            name: "inconnu".into(),
            weight: 100.0,
            fall_speed: 1.6,
            gravity: 0.1,
            fastfaller: false,
            threat_range: 25.0,
            fastest_oos_frame: 8,
            has_projectile: false,
            zoner: false,
            recovery: Recovery::Linear,
            recovery_has_hitbox: false,
            strong_juggle: false,
            can_tech_footstool: true,
            fastest_oos_move: String::new(),
            counter: false,
            counter_on_neutral_b: false,
            reflects_projectiles: false,
            command_grab: false,
            weak_hit_armor: false,
            notes: String::new(),
            airdodge_frame: 3,
            escape_frame: 3,
            escape_option: "airdodge".into(),
            combo_food: -1,
            kazuyamishima: KzSheet::default(),
            plan: GamePlan::default(),
        }
    }
}

impl Matchup {
    pub fn load(fighter_kind: i32) -> Option<Self> {
        let name = crate::brain::roster::file_name(fighter_kind)?;
        let path = format!("sd:/ultimate/kazuyabot/matchups/{}.toml", name);

        let txt = std::fs::read_to_string(&path).ok()
            .or_else(|| crate::brain::fiches::embedded(name).map(|s| s.to_string()))?;
        match toml::from_str::<Matchup>(&txt) {
            Ok(m) => Some(m),
            Err(e) => { crate::log!("[kazuyabot] fiche {} invalide : {}", path, e); None }
        }
    }

}
