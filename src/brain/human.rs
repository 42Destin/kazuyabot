
use crate::brain::rng::Rng;
use crate::config::*;
use crate::game_state::Frame;
use crate::input::BotInput;
use std::collections::VecDeque;

pub struct Perception {
    history: VecDeque<Frame>,
}

impl Perception {
    pub fn new() -> Self { Self { history: VecDeque::with_capacity(64) } }

    pub fn push(&mut self, f: Frame) {
        if self.history.len() >= 60 { self.history.pop_front(); }
        self.history.push_back(f);
    }

    pub fn perceived(&self, rng: &mut Rng) -> Option<Frame> {
        let base = effective_reaction_frames();
        let jitter = (rng.f32() * (2 * REACTION_FRAMES_JITTER + 1) as f32) as u32;
        let delay = (base + jitter).saturating_sub(REACTION_FRAMES_JITTER) as usize;
        let len = self.history.len();
        if len <= delay { return None; }
        self.history.get(len - 1 - delay).copied()
    }
}

pub fn apply_execution_noise(mut input: BotInput, rng: &mut Rng) -> BotInput {
    if EXECUTION_ERROR_RATE > 0.0 && rng.chance(EXECUTION_ERROR_RATE) {
        input.attack = false;
        input.special = false;
    }
    if !STICK_WOBBLE { return input; }
    let wobble = |v: i8, rng: &mut Rng| (v as f32 + (rng.f32() - 0.5) * 12.0).clamp(-128.0, 127.0) as i8;
    input.stick_x = wobble(input.stick_x, rng);
    input.stick_y = wobble(input.stick_y, rng);
    input
}
