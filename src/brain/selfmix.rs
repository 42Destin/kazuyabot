
use crate::brain::rng::Rng;

#[derive(Clone)]
pub struct Mixer {
    recent: Vec<f32>,
    punished: Vec<f32>,

    last: Option<(usize, u32)>,
}

const RECENT_DECAY: f32 = 0.7;

const PUNISH_WINDOW: u32 = 60;

impl Mixer {
    pub fn new(n: usize) -> Self { Self { recent: vec![0.0; n], punished: vec![0.0; n], last: None } }

    pub fn choose(&mut self, prior: &[f32], adapt: f32, rng: &mut Rng) -> usize {
        let rep = 0.6 + 1.4 * adapt;
        let w: Vec<f32> = prior.iter().enumerate().map(|(i, p)| {
            if *p <= 0.0 { 0.0 } else { p * (-rep * self.recent[i]).exp() * (-2.0 * self.punished[i]).exp() }
        }).collect();
        let i = rng.weighted(&w);
        for r in self.recent.iter_mut() { *r *= RECENT_DECAY; }
        self.recent[i] += 1.0;
        self.last = Some((i, 0));
        i
    }

    pub fn tick(&mut self, hit: bool) {
        if let Some((i, k)) = self.last {
            if hit {
                self.punished[i] = 0.6 * self.punished[i] + 0.4;
                self.last = None;
            } else if k >= PUNISH_WINDOW {
                self.punished[i] *= 0.7;
                self.last = None;
            } else {
                self.last = Some((i, k + 1));
            }
        }
    }

    pub fn punished_rate(&self, i: usize) -> f32 { self.punished[i] }
}

pub struct SelfModel {

    pub landing: Mixer,

    pub tech: Mixer,

    pub ledge: Mixer,

    pub recovery: Mixer,

    pub current_recovery: Option<usize>,

    pub current_tech: Option<usize>,

    pub getup: Mixer,

    pub current_getup: Option<(usize, u32)>,

    pub down_frames: u32,

    pub rebirth: Option<(u32, u32)>,
    was_hit: bool,

    pub prev_opp_pct: f32,
    pub prev_bot_pct: f32,

    pub replan_pending: bool,

    pub di: Option<(f32, f32)>,

    pub hits_in_row: u32,

    pub last_hit: (u64, u64),

    pub flight: crate::brain::contact::Tracker,

    pub tech_press: Option<crate::brain::tech::Press>,

    pub tech_locked_logged: u64,

    pub exit_buffered: Option<(usize, u64)>,

    pub tech_attempt: Option<u64>,

    pub last_recovery: Option<&'static str>,

    pub recovery_airdodged: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Hits { pub landed: bool, pub taken: bool }

impl SelfModel {
    pub fn new() -> Self {
        Self {
            landing: Mixer::new(6), tech: Mixer::new(4), ledge: Mixer::new(7), recovery: Mixer::new(3),
            current_recovery: None, current_tech: None,
            getup: Mixer::new(4), current_getup: None, down_frames: 0, rebirth: None,
            was_hit: false,
            prev_opp_pct: 0.0, prev_bot_pct: 0.0, replan_pending: false, di: None, hits_in_row: 0, last_hit: (0, 0),
            flight: Default::default(), tech_press: None, tech_locked_logged: 0, exit_buffered: None, tech_attempt: None, last_recovery: None, recovery_airdodged: false,
        }
    }

    pub fn track_hits(&mut self, now: &crate::game_state::Frame) -> Hits {
        let (o, p) = (&now.opponent, &now.me);
        let landed = o.percent > self.prev_opp_pct + 0.4;
        let taken = p.percent > self.prev_bot_pct + 0.4;
        self.prev_opp_pct = o.percent;
        self.prev_bot_pct = p.percent;
        if taken {
            let same = o.motion == self.last_hit.1 && now.frame_count.saturating_sub(self.last_hit.0) < 20;
            self.hits_in_row = if same { self.hits_in_row + 1 } else { 1 };
            self.last_hit = (now.frame_count, o.motion);
            self.di = None;
        }
        if !p.in_hitstun() && !p.in_hitlag { self.di = None; }
        Hits { landed, taken }
    }

    pub fn tick(&mut self, in_hitstun: bool, offstage: bool, grounded: bool) {
        let hit = in_hitstun && !self.was_hit;
        self.was_hit = in_hitstun;
        for m in [&mut self.landing, &mut self.tech, &mut self.ledge, &mut self.recovery, &mut self.getup] { m.tick(hit); }
        if !offstage { self.current_recovery = None; self.last_recovery = None; }
        if grounded { self.recovery_airdodged = false; }
        if grounded && !in_hitstun { self.current_tech = None; }
    }

    pub fn tick_states(&mut self, lying: bool, on_rebirth: bool) {
        if lying { self.down_frames += 1; } else { self.down_frames = 0; self.current_getup = None; }
        match (&mut self.rebirth, on_rebirth) {
            (Some((_, k)), true) => *k += 1,
            (None, true) => {}
            (_, false) => self.rebirth = None,
        }
    }
}
