
use crate::brain::rng::Rng;
use crate::brain::stage::Stage;
use crate::config::*;
use crate::game_state::{FighterSnapshot, Frame};
use smash::lib::lua_const::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LedgeOption { Neutral, Roll, Jump, Attack, Drop }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TechOption { InPlace, RollIn, RollAway, Missed }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GetupOption { Neutral, RollIn, RollAway, Attack }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ApproachReaction { Shield, Jump, Attack, Roll, Spotdodge, Retreat }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OosOption { Grab, Jump, Attack, Roll, Spotdodge, HoldShield }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CornerOption { JumpOut, RollIn, Shield, Attack, Wait }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LandingOption { Airdodge, Aerial, Fastfall, DriftAway, DoubleJump }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecoveryRoute { High, Ledge, Low }

pub fn dist_bucket(d: f32) -> usize { if d < 20.0 { 0 } else if d < 40.0 { 1 } else if d < 70.0 { 2 } else { 3 } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Initiative { AerialApproach, DashAttack, Grab, Projectile, JumpIn, GroundPoke, Camp }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiHabit { In, Out, None }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Intent { Waits, Comes, Retreats, Dances, JumpsIn, Airborne, ShieldWaits }
pub fn intent_label(i: Intent) -> &'static str {
    match i {
        Intent::Waits => "il attend", Intent::Comes => "il vient", Intent::Retreats => "il recule", Intent::Dances => "il danse",
        Intent::JumpsIn => "il saute vers moi", Intent::Airborne => "il saute ailleurs", Intent::ShieldWaits => "il attend au bouclier",
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Escape {
    AirdodgeToward, AirdodgeAway, AirdodgeDown, AirdodgeNeutral,
    JumpToward, JumpAway, Aerial, Drift,
}
pub const ESCAPES: [Escape; 8] = [
    Escape::AirdodgeToward, Escape::AirdodgeAway, Escape::AirdodgeDown, Escape::AirdodgeNeutral,
    Escape::JumpToward, Escape::JumpAway, Escape::Aerial, Escape::Drift,
];

#[derive(Clone, Default)]
pub struct Habit {
    pub long: Vec<f32>,
    pub short: Vec<f32>,
    pub samples: u32,

    pub(crate) punished: Option<(usize, f32, u8)>,
    repeat_ema: f32,
    base_ema: f32,
    adapt_obs: u32,

    pub(crate) last2: [(usize, bool); 2],
}

const LONG_DECAY: f32 = OPPONENT_MEMORY_DECAY;
const SHORT_DECAY: f32 = 0.6;

impl Habit {
    fn new(prior: &[f32]) -> Self {
        Self { long: prior.to_vec(), short: prior.to_vec(), ..Default::default() }
    }

    pub fn rule3(&self) -> Option<usize> {
        let [a, b] = self.last2;
        if self.samples >= 2 && a.0 == b.0 && a.1 && b.1 { Some(a.0) } else { None }
    }
    pub fn record(&mut self, idx: usize) {
        self.last2 = [self.last2[1], (idx, false)];
        for w in self.long.iter_mut() { *w *= LONG_DECAY; }
        for w in self.short.iter_mut() { *w *= SHORT_DECAY; }
        self.long[idx] += 1.0;
        self.short[idx] += 1.0;
        self.samples += 1;

        if let Some((x, base, left)) = self.punished {
            let repeat = (idx == x) as u8 as f32;
            self.repeat_ema = if self.adapt_obs == 0 { repeat } else { 0.7 * self.repeat_ema + 0.3 * repeat };
            self.base_ema = if self.adapt_obs == 0 { base } else { 0.7 * self.base_ema + 0.3 * base };
            self.adapt_obs += 1;
            self.punished = if left > 1 { Some((x, base, left - 1)) } else { None };
        }
    }

    pub fn mark_punished(&mut self, idx: usize) {
        if self.last2[1].0 == idx { self.last2[1].1 = true; }
        let base = norm(&self.long)[idx];
        self.punished = Some((idx, base, 2));
    }

    pub fn adaptivity(&self) -> f32 {
        if self.adapt_obs < 2 || self.base_ema < 1e-3 { return DEFAULT_ADAPTIVITY; }
        (1.0 - self.repeat_ema / self.base_ema).clamp(0.0, 1.0)
    }

    pub fn measured_adapt(&self) -> Option<f32> { if self.adapt_obs >= 2 && self.base_ema >= 1e-3 { Some(self.adaptivity()) } else { None } }

    pub fn exploit(&self) -> f32 { 1.0 - self.adaptivity() }

    pub fn probabilities(&self) -> Vec<f32> {
        let a = self.adaptivity();
        let (l, s) = (norm(&self.long), norm(&self.short));
        let mut v: Vec<f32> = l.iter().zip(s.iter()).map(|(l, s)| (1.0 - a) * l + a * s).collect();

        if let Some(x) = self.rule3() { if x < v.len() { v[x] *= 0.15; let t: f32 = v.iter().sum(); if t > 0.0 { for y in v.iter_mut() { *y /= t; } } } }
        v
    }
    pub fn p(&self, idx: usize) -> f32 { self.probabilities()[idx] }

    pub fn dominant(&self, threshold: f32) -> Option<usize> {
        if self.samples < 4 { return None; }
        let p = self.probabilities();
        let (i, v) = p.iter().enumerate().fold((0, 0.0), |a, (i, v)| if *v > a.1 { (i, *v) } else { a });
        if v >= threshold { Some(i) } else { None }
    }
}

fn norm(w: &[f32]) -> Vec<f32> {
    let s: f32 = w.iter().sum::<f32>().max(1e-6);
    w.iter().map(|x| x / s).collect()
}

pub fn habit_label(w: Which, i: usize) -> (&'static str, &'static str) {
    let pick = |v: &[&'static str]| v.get(i).copied().unwrap_or("?");
    match w {
        Which::Approach => ("quand j'approche", pick(&["bouclier", "saut", "attaque", "roll", "esquive sur place", "recul"])),
        Which::Oos => ("hors bouclier", pick(&["grab", "saut", "attaque", "roll", "esquive sur place", "garde le bouclier"])),
        Which::Corner => ("dans le coin", pick(&["saute par-dessus", "roll vers le centre", "bouclier", "attaque", "attend"])),
        Which::Landing => ("à l'atterrissage", pick(&["airdodge", "aerial", "fastfall", "dérive loin", "double saut"])),
        Which::Escape => ("sortie de combo", pick(&["airdodge vers moi", "airdodge loin", "airdodge vers le bas", "airdodge sur place", "saut vers moi", "saut loin", "aerial", "dérive"])),
        Which::Tech => ("tech", pick(&["sur place", "roll vers moi", "roll loin", "raté"])),
        Which::Getup => ("relevé", pick(&["sur place", "roll vers moi", "roll loin", "attaque de relevé"])),
        Which::Ledge => ("au rebord", pick(&["relevé normal", "roll", "saut", "attaque", "lâche le rebord"])),
        Which::Initiative => ("en neutral", pick(&["aerial", "dash attack", "grab", "Power Wave / Burn Knuckle", "saut", "poke au sol", "attend"])),
        Which::Pressure => ("après avoir tapé mon bouclier", pick(&["il retape (bourrin)", "il reshield (patient)", "il grab", "il recule / saute"])),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which { Approach, Oos, Corner, Landing, Escape, Tech, Getup, Ledge, Initiative, Pressure }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Episode { None, Approach(u32), Oos(u32), Corner(u32), Landing(u32), Escape(u32) }

pub struct OpponentModel {
    pub ledge: Habit,

    pub ledge_wait: f32,
    pub tech: Habit,
    pub getup: Habit,
    pub escape: Habit,
    pub landing: Habit,
    pub vs_approach: Habit,
    pub oos: Habit,
    pub corner: Habit,
    pub recovery: Habit,
    pub di: Habit,

    pub initiative: Habit,

    pub init_d: [Habit; 4],

    pub pressure: Habit,
    press_watch: Option<u32>,

    pub mode_in: f32,
    pub mode_out: f32,
    pub mode_atk: f32,
    pub mode_sh: f32,
    pub mode: u8,
    mode_cand: (u8, u32),

    pub i_in: f32,
    pub i_out: f32,
    pub i_air: f32,
    pub i_sh: f32,
    pub i_rev: f32,
    i_dir: i8,
    pub intent: Intent,
    intent_cand: (Intent, u32),

    pub honesty: Habit,
    bait_watch: Option<u32>,
    pub init_rate: [(f32, f32); 4],

    pub attack_range: f32,

    pub counter_share: f32,
    neutral_idle: u32,
    dom_logged: [Option<usize>; 10],

    episode: Episode,

    last_choice: Option<(Which, usize, u32)>,
    last_status: i32,
    was_in_hitstun: bool,
    ledge_frames: u32,
    went_low: bool,
    was_offstage: bool,
}

impl OpponentModel {

    pub fn to_text(&self) -> String {
        let hs: [(&str, &Habit); 17] = [("ledge", &self.ledge), ("tech", &self.tech), ("getup", &self.getup), ("escape", &self.escape),
            ("landing", &self.landing), ("approach", &self.vs_approach), ("oos", &self.oos), ("corner", &self.corner),
            ("recovery", &self.recovery), ("di", &self.di), ("initiative", &self.initiative),
            ("init_d0", &self.init_d[0]), ("init_d1", &self.init_d[1]), ("init_d2", &self.init_d[2]), ("init_d3", &self.init_d[3]), ("pressure", &self.pressure), ("honesty", &self.honesty)];
        let mut t = format!("range {:.2}\nledge_wait {:.2}\ncounter {:.3}\n", self.attack_range, self.ledge_wait, self.counter_share);
        for (i, r) in self.init_rate.iter().enumerate() { t.push_str(&format!("rate_d{} {:.2} {:.1}\n", i, r.0, r.1)); }
        for (n, h) in hs { t.push_str(&format!("{} {} {}\n", n, h.samples, h.long.iter().map(|x| format!("{:.3}", x)).collect::<Vec<_>>().join(" "))); }
        t
    }

    pub fn load_text(&mut self, txt: &str) -> u32 {
        let mut n = 0;
        for l in txt.lines() {
            let v: Vec<&str> = l.split_whitespace().collect();
            if v.len() < 2 { continue; }
            match v[0] {
                "range" => { if let Ok(x) = v[1].parse() { self.attack_range = x; } }
                "ledge_wait" => { if let Ok(x) = v[1].parse() { self.ledge_wait = x; } }
                "counter" => { if let Ok(x) = v[1].parse() { self.counter_share = x; } }
                r if r.starts_with("rate_d") && v.len() >= 3 => {
                    if let (Ok(i), Ok(a), Ok(b)) = (r[6..].parse::<usize>(), v[1].parse::<f32>(), v[2].parse::<f32>()) {
                        if i < 4 && a.is_finite() && b.is_finite() && b > 0.0 { self.init_rate[i] = (a, b); }
                    }
                }
                name => {
                    let h = match name { "ledge" => &mut self.ledge, "tech" => &mut self.tech, "getup" => &mut self.getup, "escape" => &mut self.escape,
                        "landing" => &mut self.landing, "approach" => &mut self.vs_approach, "oos" => &mut self.oos, "corner" => &mut self.corner,
                        "recovery" => &mut self.recovery, "di" => &mut self.di, "initiative" => &mut self.initiative,
                        "pressure" => &mut self.pressure, "honesty" => &mut self.honesty, "init_d0" => &mut self.init_d[0], "init_d1" => &mut self.init_d[1], "init_d2" => &mut self.init_d[2], "init_d3" => &mut self.init_d[3], _ => continue };
                    let samples: u32 = v[1].parse().unwrap_or(0);
                    let w: Vec<f32> = v[2..].iter().filter_map(|x| x.parse().ok()).collect();
                    if w.len() == h.long.len() && w.iter().all(|x| x.is_finite() && *x >= 0.0) {
                        h.long = w.clone(); h.short = w; h.samples = samples; n += samples;
                    }
                }
            }
        }
        n
    }

    pub fn new() -> Self {

        let top = ASSUME_TOP_OPPONENTS;
        let pick = |t: &[f32], avg: &[f32]| Habit::new(if top { t } else { avg });
        Self {

            ledge: pick(&[1.0, 0.5, 1.2, 0.4, 1.3], &[1.0, 1.0, 1.0, 0.6, 1.0]),
            ledge_wait: 20.0,

            tech: pick(&[1.2, 1.0, 1.2, 0.3], &[1.2, 1.0, 1.5, 0.8]),
            getup: pick(&[1.0, 0.9, 1.1, 0.6], &[1.0, 1.0, 1.2, 0.8]),

            escape: pick(&[0.8, 1.0, 1.2, 0.6, 0.8, 1.4, 1.0, 1.4], &[1.0, 1.5, 1.5, 1.0, 1.0, 1.5, 1.0, 1.0]),
            landing: pick(&[0.9, 1.3, 1.2, 1.5, 1.0], &[1.5, 1.2, 1.0, 1.2, 1.0]),

            vs_approach: pick(&[1.2, 1.0, 1.0, 0.4, 0.5, 1.4], &[1.5, 1.0, 1.2, 0.8, 0.6, 1.0]),
            oos: pick(&[1.3, 1.3, 0.9, 0.4, 0.4, 0.8], &[1.0, 1.2, 0.8, 0.6, 0.5, 1.2]),
            corner: pick(&[1.3, 0.7, 1.0, 1.0, 1.0], &[1.3, 1.0, 1.0, 0.8, 0.8]),
            recovery: pick(&[0.8, 1.5, 1.0], &[1.0, 1.5, 0.8]),

            di: pick(&[0.8, 1.5, 0.2], &[1.0, 1.5, 0.5]),
            initiative: pick(&[1.3, 0.6, 0.9, 0.8, 0.8, 1.0, 1.0], &[1.0, 1.0, 1.0, 0.8, 0.8, 1.0, 0.8]),

            init_d: [Habit::new(&[1.0, 0.5, 1.2, 0.2, 0.5, 1.4, 0.6]), Habit::new(&[1.3, 1.0, 0.8, 0.4, 0.9, 0.9, 0.8]),
                     Habit::new(&[1.0, 1.0, 0.3, 1.0, 1.0, 0.3, 1.2]), Habit::new(&[0.4, 0.4, 0.1, 1.4, 0.8, 0.1, 1.6])],
            init_rate: [(1.0, 60.0); 4],
            pressure: Habit::new(&[1.0, 1.0, 0.6, 0.8]),
            press_watch: None,
            mode_in: 0.0, mode_out: 0.0, mode_atk: 0.0, mode_sh: 0.0, mode: 0, mode_cand: (0, 0),
            i_in: 0.0, i_out: 0.0, i_air: 0.0, i_sh: 0.0, i_rev: 0.0, i_dir: 0, intent: Intent::Waits, intent_cand: (Intent::Waits, 0),
            honesty: Habit::new(&[1.4, 0.6]),
            bait_watch: None,
            attack_range: 22.0,
            counter_share: 0.0,
            neutral_idle: 0,
            dom_logged: [None; 10],
            episode: Episode::None,
            last_choice: None,
            last_status: -1,
            was_in_hitstun: false,
            ledge_frames: 0,
            went_low: false,
            was_offstage: false,
        }
    }

    pub fn observe(&mut self, f: &Frame, stage: &Stage, fall_speed: f32) {
        let o = &f.opponent;
        let me = &f.me;
        let toward = if me.pos_x >= o.pos_x { 1.0 } else { -1.0 };
        let s = o.status;
        let changed = s != self.last_status;
        let prev = self.last_status;
        self.last_status = s;

        let just_hit = o.in_hitstun() && !self.was_in_hitstun;
        let grabbed = s == *FIGHTER_STATUS_KIND_CAPTURE_PULLED || s == *FIGHTER_STATUS_KIND_CAPTURE_WAIT;
        if let Some((w, idx, k)) = self.last_choice {
            if just_hit || grabbed {
                self.habit_mut(w).mark_punished(idx);
                let (sit, opt) = habit_label(w, idx);
                crate::log!("[kazuyabot] HABITUDE PUNIE : {} : « {} » {} juste après (je regarde s'il la refait)", sit, opt, if grabbed { "attrapé" } else { "touché" });
                if self.habit_mut(w).rule3().is_some() {
                    crate::log!("[kazuyabot] RÈGLE DE 3 : {} : « {} » punie deux fois de suite : la 3e fois il fera autre chose, je couvre le reste", sit, opt);
                }
                self.last_choice = None;
            } else if k > 60 { self.last_choice = None; } else { self.last_choice = Some((w, idx, k + 1)); }
        }

        if o.in_hitstun() && !self.was_in_hitstun {
            let sx = o.stick_x * toward;
            let d = if sx.abs() < 0.3 { DiHabit::None } else if sx > 0.0 { DiHabit::In } else { DiHabit::Out };
            self.di.record(d as usize);

        }
        if self.was_in_hitstun && !o.in_hitstun() && !o.grounded { self.episode = Episode::Escape(0); }
        self.was_in_hitstun = o.in_hitstun();

        if !o.in_hitstun() && !o.at_ledge {
            let b = 0.93f32;
            let v = o.speed_x * toward;
            self.i_in = b * self.i_in + (1.0 - b) * if v > 0.5 { 1.0 } else { 0.0 };
            self.i_out = b * self.i_out + (1.0 - b) * if v < -0.5 { 1.0 } else { 0.0 };
            self.i_air = b * self.i_air + (1.0 - b) * if o.grounded { 0.0 } else { 1.0 };
            self.i_sh = b * self.i_sh + (1.0 - b) * if o.in_shield { 1.0 } else { 0.0 };
            self.i_rev *= 0.97;
            if o.grounded && o.speed_x.abs() > 0.5 {
                let d = if o.speed_x > 0.0 { 1i8 } else { -1 };
                if self.i_dir != 0 && d != self.i_dir { self.i_rev += 1.0; }
                self.i_dir = d;
            }
            let cand = self.read_intent();
            if cand == self.intent_cand.0 { self.intent_cand.1 += 1; } else { self.intent_cand = (cand, 0); }
            if self.intent_cand.1 >= 6 { self.intent = cand; }
        }

        if s == *FIGHTER_STATUS_KIND_CLIFF_WAIT { self.ledge_frames += 1; }
        if changed && prev == *FIGHTER_STATUS_KIND_CLIFF_WAIT {
            let opt = if s == *FIGHTER_STATUS_KIND_CLIFF_CLIMB { Some(LedgeOption::Neutral) }
                else if s == *FIGHTER_STATUS_KIND_CLIFF_ESCAPE { Some(LedgeOption::Roll) }
                else if s == *FIGHTER_STATUS_KIND_CLIFF_JUMP1 { Some(LedgeOption::Jump) }
                else if s == *FIGHTER_STATUS_KIND_CLIFF_ATTACK { Some(LedgeOption::Attack) }
                else if s == *FIGHTER_STATUS_KIND_FALL { Some(LedgeOption::Drop) }
                else { None };
            if let Some(op) = opt {
                self.rec(Which::Ledge, op as usize);
                self.ledge_wait += 0.2 * (self.ledge_frames as f32 - self.ledge_wait);
            }
            self.ledge_frames = 0;
        }

        if changed {
            if s == *FIGHTER_STATUS_KIND_PASSIVE { self.rec(Which::Tech, TechOption::InPlace as usize); }
            else if s == *FIGHTER_STATUS_KIND_PASSIVE_FB {
                let t = if o.speed_x * toward >= 0.0 { TechOption::RollIn } else { TechOption::RollAway };
                self.rec(Which::Tech, t as usize);
            }
            else if s == *FIGHTER_STATUS_KIND_DOWN { self.rec(Which::Tech, TechOption::Missed as usize); }
            else if s == *FIGHTER_STATUS_KIND_DOWN_STAND { self.rec(Which::Getup, GetupOption::Neutral as usize); }
            else if s == *FIGHTER_STATUS_KIND_DOWN_STAND_FB {
                let g = if o.speed_x * toward >= 0.0 { GetupOption::RollIn } else { GetupOption::RollAway };
                self.rec(Which::Getup, g as usize);
            }
            else if s == *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK { self.rec(Which::Getup, GetupOption::Attack as usize); }
        }

        let off = stage.offstage(o.pos_x, o.pos_y);
        if off {
            self.was_offstage = true;
            if o.pos_y < -30.0 { self.went_low = true; }
        } else if self.was_offstage && (o.grounded || o.at_ledge) {
            let r = if o.at_ledge { if self.went_low { RecoveryRoute::Low } else { RecoveryRoute::Ledge } } else { RecoveryRoute::High };
            self.recovery.record(r as usize);
            self.was_offstage = false;
            self.went_low = false;
        }
        if o.at_ledge && self.was_offstage {
            let r = if self.went_low { RecoveryRoute::Low } else { RecoveryRoute::Ledge };
            self.recovery.record(r as usize);
            self.was_offstage = false;
            self.went_low = false;
        }

        if me.status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE && self.press_watch.is_none() && (o.pos_x - me.pos_x).abs() < 35.0 { self.press_watch = Some(0); }
        if let Some(k) = self.press_watch {
            let k = k + 1;
            let mine_done = me.status != *FIGHTER_STATUS_KIND_GUARD_DAMAGE;
            let r = if !mine_done { None }
                else if changed && is_attack_status(s) { Some(0) }
                else if changed && (s == *FIGHTER_STATUS_KIND_GUARD_ON || s == *FIGHTER_STATUS_KIND_GUARD) { Some(1) }
                else if changed && (s == *FIGHTER_STATUS_KIND_CATCH || s == *FIGHTER_STATUS_KIND_CATCH_DASH) { Some(2) }
                else if (changed && [*FIGHTER_STATUS_KIND_JUMP_SQUAT, *FIGHTER_STATUS_KIND_ESCAPE_B, *FIGHTER_STATUS_KIND_ESCAPE_F].contains(&s)) || o.speed_x * toward < -0.8 { Some(3) }
                else if k > 40 { Some(1) }
                else { None };
            if let Some(r) = r { self.press_watch = None; self.rec(Which::Pressure, r); }
            else if k > 80 || me.in_hitstun() { self.press_watch = None; }
            else { self.press_watch = Some(k); }
        }

        let neutral_now = !o.in_hitstun() && !me.in_hitstun() && o.lag_left == 0
            && !stage.offstage(o.pos_x, o.pos_y) && !o.at_ledge && self.episode == Episode::None;
        if neutral_now {
            let dist = (o.pos_x - me.pos_x).abs();
            let coming = o.speed_x * toward > 0.3;
            let init = if !changed { None }
                else if s == *FIGHTER_STATUS_KIND_ATTACK_AIR && (coming || dist < 25.0) { Some(Initiative::AerialApproach) }
                else if s == *FIGHTER_STATUS_KIND_ATTACK_DASH { Some(Initiative::DashAttack) }
                else if (s == *FIGHTER_STATUS_KIND_CATCH_DASH || s == *FIGHTER_STATUS_KIND_CATCH) && prev != *FIGHTER_STATUS_KIND_GUARD { Some(Initiative::Grab) }
                else if (s == *FIGHTER_STATUS_KIND_SPECIAL_N || s == *FIGHTER_STATUS_KIND_SPECIAL_S) && dist > 30.0 { Some(Initiative::Projectile) }
                else if s == *FIGHTER_STATUS_KIND_JUMP_SQUAT && coming && dist > 15.0 { Some(Initiative::JumpIn) }
                else if [*FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_STATUS_KIND_ATTACK_S3, *FIGHTER_STATUS_KIND_ATTACK_HI3,
                         *FIGHTER_STATUS_KIND_ATTACK_LW3, *FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_HI4,
                         *FIGHTER_STATUS_KIND_ATTACK_LW4].contains(&s) { Some(Initiative::GroundPoke) }
                else { None };
            let b = dist_bucket(dist);

            self.init_rate[b].1 = self.init_rate[b].1 * 0.9995 + 1.0;
            self.init_rate[b].0 *= 0.9995;
            if let Some(i) = init { if i != Initiative::Camp { self.init_rate[b].0 += 1.0; } self.init_d[b].record(i as usize); }
            match init {
                Some(i) => {
                    self.neutral_idle = 0;
                    if i != Initiative::Projectile && i != Initiative::JumpIn {
                        self.attack_range += 0.15 * (dist - self.attack_range);
                    }
                    self.rec(Which::Initiative, i as usize);
                }
                None => {
                    self.neutral_idle += 1;

                    if self.neutral_idle > 90 && dist > 25.0 { self.neutral_idle = 0; self.rec(Which::Initiative, Initiative::Camp as usize); self.init_d[dist_bucket(dist)].record(Initiative::Camp as usize); }
                }
            }

            let a = 0.99f32;
            let in_now = if o.speed_x * toward > 0.6 { 1.0 } else { 0.0 };
            let out_now = if o.speed_x * toward < -0.6 { 1.0 } else { 0.0 };
            let atk_now = if init.map_or(false, |i| i != Initiative::Camp && i != Initiative::Projectile) { 30.0 } else { 0.0 };
            self.mode_in = a * self.mode_in + (1.0 - a) * in_now;
            self.mode_out = a * self.mode_out + (1.0 - a) * out_now;
            self.mode_atk = a * self.mode_atk + (1.0 - a) * atk_now;
            self.mode_sh = a * self.mode_sh + (1.0 - a) * if o.in_shield { 1.0 } else { 0.0 };

            if let Some(k) = self.bait_watch {
                let k = k + 1;
                if init.map_or(false, |i| i != Initiative::Camp) || o.in_shield || s == *FIGHTER_STATUS_KIND_GUARD_ON {
                    self.bait_watch = None; self.honesty.record(0);
                } else if o.speed_x * toward < -0.6 {
                    self.bait_watch = None; self.honesty.record(1);
                    crate::log!("[kazuyabot] lecture : il a fait semblant de venir puis il recule (bait) : menteur {:.0} % ({} fois)", self.liar() * 100.0, self.honesty.samples);
                } else if k > 40 { self.bait_watch = None; } else { self.bait_watch = Some(k); }
            } else if o.grounded && o.speed_x * toward > 0.9 && dist > self.attack_range && dist < self.attack_range + 30.0 {
                self.bait_watch = Some(0);
            }
            let liar = self.liar();
            let m = if self.honesty.samples >= 4 && liar > 0.5 && self.mode_in > 0.2 && self.mode_atk < 0.25 { 3u8 }
                    else if self.mode_atk > 0.25 || (self.mode_in > 0.3 && self.mode_in > 1.5 * self.mode_out) { 1 }
                    else if self.mode_out + self.mode_sh > 0.3 && self.mode_in < 0.2 && self.mode_atk < 0.12 { 2 } else { 0 };
            if m == self.mode_cand.0 { self.mode_cand.1 += 1; } else { self.mode_cand = (m, 0); }
            if self.mode_cand.1 == 30 && m != self.mode {
                self.mode = m;
                crate::log!("[kazuyabot] MODE de Terry : {} (avance {:.0} %, recule {:.0} %, attaques {:.1} / s, bouclier {:.0} %, menteur {:.0} %)",
                            ["neutre", "OFFENSIF", "DÉFENSIF", "BAIT (il fait semblant de venir)"][m as usize],
                            self.mode_in * 100.0, self.mode_out * 100.0, self.mode_atk * 2.0, self.mode_sh * 100.0, liar * 100.0);
            }
        } else { self.neutral_idle = 0; }

        if self.episode == Episode::None && !o.in_hitstun() {
            let dist = (o.pos_x - me.pos_x).abs();
            let bot_approaching = (me.status == *FIGHTER_STATUS_KIND_DASH || me.status == *FIGHTER_STATUS_KIND_RUN)
                && me.speed_x * -toward > 0.5 && dist < 40.0;
            let op_cornered = stage.dist_to_edge(o.pos_x) < 30.0
                && (me.pos_x - o.pos_x).signum() == (stage.center() - o.pos_x).signum();
            let juggled = !o.grounded && o.pos_y > me.pos_y + 10.0 && dist < 40.0;
            self.episode = if s == *FIGHTER_STATUS_KIND_GUARD_DAMAGE { Episode::Oos(0) }
                else if juggled { Episode::Landing(0) }
                else if bot_approaching && o.grounded { Episode::Approach(0) }
                else if op_cornered && o.grounded && dist < 35.0 { Episode::Corner(0) }
                else { Episode::None };
        }

        let away = |o: &FighterSnapshot| o.speed_x * toward < -0.5;
        let is_attack = |s: i32| is_attack_status(s);
        match &mut self.episode {
            Episode::None => {}
            Episode::Approach(k) => {
                *k += 1;
                let r = if !changed && *k < 25 && !away(o) { None }
                    else if s == *FIGHTER_STATUS_KIND_GUARD_ON || s == *FIGHTER_STATUS_KIND_GUARD { Some(ApproachReaction::Shield) }
                    else if s == *FIGHTER_STATUS_KIND_JUMP_SQUAT { Some(ApproachReaction::Jump) }
                    else if is_attack(s) {
                        let c = (s == *FIGHTER_STATUS_KIND_SPECIAL_LW || s == *FIGHTER_STATUS_KIND_SPECIAL_N) as u8 as f32;
                        self.counter_share = 0.8 * self.counter_share + 0.2 * c;
                        Some(ApproachReaction::Attack)
                    }
                    else if s == *FIGHTER_STATUS_KIND_ESCAPE_F || s == *FIGHTER_STATUS_KIND_ESCAPE_B { Some(ApproachReaction::Roll) }
                    else if s == *FIGHTER_STATUS_KIND_ESCAPE { Some(ApproachReaction::Spotdodge) }
                    else if away(o) { Some(ApproachReaction::Retreat) }
                    else if *k >= 25 { Some(ApproachReaction::Shield) }
                    else { None };
                if let Some(r) = r { self.episode = Episode::None; self.rec(Which::Approach, r as usize); }
            }
            Episode::Oos(k) => {
                *k += 1;
                let r = if s == *FIGHTER_STATUS_KIND_GUARD_DAMAGE { None }
                    else if s == *FIGHTER_STATUS_KIND_CATCH { Some(OosOption::Grab) }
                    else if s == *FIGHTER_STATUS_KIND_JUMP_SQUAT { Some(OosOption::Jump) }
                    else if is_attack(s) { Some(OosOption::Attack) }
                    else if s == *FIGHTER_STATUS_KIND_ESCAPE_F || s == *FIGHTER_STATUS_KIND_ESCAPE_B { Some(OosOption::Roll) }
                    else if s == *FIGHTER_STATUS_KIND_ESCAPE { Some(OosOption::Spotdodge) }
                    else if *k > 15 { Some(OosOption::HoldShield) }
                    else { None };
                if let Some(r) = r { self.episode = Episode::None; self.rec(Which::Oos, r as usize); }
            }
            Episode::Corner(k) => {
                *k += 1;
                let toward_center = (stage.center() - o.pos_x).signum();
                let r = if s == *FIGHTER_STATUS_KIND_JUMP_SQUAT || (!o.grounded && o.speed_x * toward_center > 0.3) { Some(CornerOption::JumpOut) }
                    else if (s == *FIGHTER_STATUS_KIND_ESCAPE_F || s == *FIGHTER_STATUS_KIND_ESCAPE_B) && o.speed_x * toward_center > 0.0 { Some(CornerOption::RollIn) }
                    else if s == *FIGHTER_STATUS_KIND_GUARD_ON || s == *FIGHTER_STATUS_KIND_GUARD { Some(CornerOption::Shield) }
                    else if is_attack(s) { Some(CornerOption::Attack) }
                    else if *k > 40 { Some(CornerOption::Wait) }
                    else { None };
                if let Some(r) = r { self.episode = Episode::None; self.rec(Which::Corner, r as usize); }
            }
            Episode::Landing(k) => {
                *k += 1;
                let r = if o.in_hitstun() { self.episode = Episode::None; None }
                    else if s == *FIGHTER_STATUS_KIND_ESCAPE_AIR { Some(LandingOption::Airdodge) }
                    else if s == *FIGHTER_STATUS_KIND_ATTACK_AIR { Some(LandingOption::Aerial) }
                    else if s == *FIGHTER_STATUS_KIND_JUMP_AERIAL { Some(LandingOption::DoubleJump) }
                    else if o.speed_y < -fall_speed * 1.3 { Some(LandingOption::Fastfall) }
                    else if away(o) { Some(LandingOption::DriftAway) }
                    else if o.grounded || *k > 40 { Some(LandingOption::DriftAway) }
                    else { None };
                if let Some(r) = r { self.episode = Episode::None; self.rec(Which::Landing, r as usize); }
            }
            Episode::Escape(k) => {
                *k += 1;
                let e = if s == *FIGHTER_STATUS_KIND_ESCAPE_AIR {
                    let (vx, vy) = (o.speed_x, o.speed_y);
                    Some(if vx.abs() < 0.3 && vy.abs() < 0.3 { Escape::AirdodgeNeutral }
                         else if vy < -0.5 && vx.abs() < vy.abs() { Escape::AirdodgeDown }
                         else if vx * toward > 0.0 { Escape::AirdodgeToward } else { Escape::AirdodgeAway })
                } else if s == *FIGHTER_STATUS_KIND_JUMP_AERIAL {
                    Some(if o.speed_x * toward > 0.0 { Escape::JumpToward } else { Escape::JumpAway })
                } else if s == *FIGHTER_STATUS_KIND_ATTACK_AIR { Some(Escape::Aerial) }
                else if o.grounded || *k > 20 { Some(Escape::Drift) }
                else { None };
                if let Some(e) = e {
                    self.episode = Episode::None;
                    self.rec(Which::Escape, ESCAPES.iter().position(|x| *x == e).unwrap());
                }
            }
        }
    }

    fn habit_mut(&mut self, w: Which) -> &mut Habit {
        match w {
            Which::Approach => &mut self.vs_approach, Which::Oos => &mut self.oos, Which::Corner => &mut self.corner,
            Which::Landing => &mut self.landing, Which::Escape => &mut self.escape, Which::Tech => &mut self.tech,
            Which::Getup => &mut self.getup, Which::Ledge => &mut self.ledge,
            Which::Initiative => &mut self.initiative,
            Which::Pressure => &mut self.pressure,
        }
    }

    fn rec(&mut self, w: Which, idx: usize) {

        let was_punished = self.habit_mut(w).punished.map(|p| p.0);
        self.habit_mut(w).record(idx);
        self.last_choice = Some((w, idx, 0));
        let (sit, opt) = habit_label(w, idx);
        if let Some(px) = was_punished {
            let (_, popt) = habit_label(w, px);
            if px == idx { crate::log!("[kazuyabot] HABITUDE : {} : après la punition de « {} », il la REFAIT (il ne s'adapte pas : j'insiste)", sit, popt); }
            else { crate::log!("[kazuyabot] HABITUDE : {} : après la punition de « {} », il change pour « {} » (il s'adapte : je mélange)", sit, popt, opt); }
        }
        let (dom, probs, n) = { let h = self.habit_mut(w); (h.dominant(0.42), h.probabilities(), h.samples) };
        let k = w as usize;
        if dom != self.dom_logged[k] {
            self.dom_logged[k] = dom;
            if let Some(d) = dom {
                let p = probs[d];
                let (_, dopt) = habit_label(w, d);
                crate::log!("[kazuyabot] HABITUDE VUE : {} : il fait surtout « {} » ({:.0} %, sur {} fois) : je la couvre", sit, dopt, p * 100.0, n);
            }
        }
    }

    pub fn adaptivity(&self) -> f32 {
        let hs = [&self.vs_approach, &self.oos, &self.corner, &self.landing, &self.escape, &self.tech, &self.getup, &self.ledge, &self.initiative];
        let known: Vec<f32> = hs.iter().filter(|h| h.adapt_obs >= 2).map(|h| h.adaptivity()).collect();
        if known.is_empty() { DEFAULT_ADAPTIVITY } else { known.iter().sum::<f32>() / known.len() as f32 }
    }

    pub fn read_intent(&self) -> Intent {
        if self.i_sh > 0.5 { Intent::ShieldWaits }
        else if self.i_air > 0.5 { if self.i_in > 0.3 { Intent::JumpsIn } else { Intent::Airborne } }
        else if self.i_rev >= 1.5 { Intent::Dances }
        else if self.i_in > 0.45 { Intent::Comes }
        else if self.i_out > 0.45 { Intent::Retreats }
        else { Intent::Waits }
    }

    pub fn liar(&self) -> f32 { if self.honesty.samples >= 4 { self.honesty.probabilities()[1] } else { 0.3 } }

    pub fn init_probs(&self, dist: f32) -> Vec<f32> {
        let h = &self.init_d[dist_bucket(dist)];
        let w = h.samples as f32 / (h.samples as f32 + 6.0);
        let (a, g) = (h.probabilities(), self.initiative.probabilities());
        a.iter().zip(g.iter()).map(|(a, g)| w * a + (1.0 - w) * g).collect()
    }

    pub fn init_soon(&self, dist: f32, t: f32) -> f32 {
        let (n, f) = self.init_rate[dist_bucket(dist)];
        let rate = (n / f.max(1.0)).clamp(0.0, 0.2);
        1.0 - (-rate * t).exp()
    }
    pub fn predict_ledge(&self, rng: &mut Rng) -> LedgeOption {
        const ALL: [LedgeOption; 5] = [LedgeOption::Neutral, LedgeOption::Roll, LedgeOption::Jump, LedgeOption::Attack, LedgeOption::Drop];

        if rng.chance(MIXUP_RANDOMNESS * (0.3 + self.ledge.adaptivity())) { return ALL[(rng.f32() * 5.0) as usize % 5]; }
        ALL[rng.weighted(&self.ledge.probabilities())]
    }

    pub fn di_bias(&self) -> Option<DiHabit> {
        match self.di.dominant(0.7)? { 0 => Some(DiHabit::In), 1 => Some(DiHabit::Out), _ => None }
    }

    pub fn landing_as_escape(&self) -> Vec<f32> {
        let l = self.landing.probabilities();
        let e = self.escape.probabilities();
        let ad: f32 = e[..4].iter().sum::<f32>().max(1e-3);
        let jumps = (e[4] + e[5]).max(1e-3);
        vec![
            l[0] * e[0] / ad, l[0] * e[1] / ad, l[0] * e[2] / ad, l[0] * e[3] / ad,
            l[4] * e[4] / jumps, l[4] * e[5] / jumps,
            l[1],
            l[2] + l[3],
        ]
    }
}

fn is_attack_status(s: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_STATUS_KIND_ATTACK_S3, *FIGHTER_STATUS_KIND_ATTACK_HI3,
        *FIGHTER_STATUS_KIND_ATTACK_LW3, *FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_HI4,
        *FIGHTER_STATUS_KIND_ATTACK_LW4, *FIGHTER_STATUS_KIND_ATTACK_DASH, *FIGHTER_STATUS_KIND_ATTACK_AIR,
        *FIGHTER_STATUS_KIND_SPECIAL_N, *FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_HI,
        *FIGHTER_STATUS_KIND_SPECIAL_LW,
    ].contains(&s)
}
