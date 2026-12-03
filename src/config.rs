
pub const BOT_CONTROLLER_INDEX: i32 = 0;

pub const BOT_ENTRY_ID: Option<i32> = None;

pub const REACTION_FRAMES_MEAN: u32 = 0;
pub const REACTION_FRAMES_JITTER: u32 = 0;

pub const EXECUTION_ERROR_RATE: f32 = 0.0;

pub const STICK_WOBBLE: bool = false;

pub const OPPONENT_MEMORY_DECAY: f32 = 0.95;

pub const ASSUME_TOP_OPPONENTS: bool = true;

pub const DEFAULT_ADAPTIVITY: f32 = if ASSUME_TOP_OPPONENTS { 0.7 } else { 0.5 };

pub const MIXUP_RANDOMNESS: f32 = 0.20;

pub fn effective_reaction_frames() -> u32 { REACTION_FRAMES_MEAN }

pub const PARRY_RATE: f32 = 1.0;

pub const AUTO_MODE_DEFAULT: bool = false;

pub const POPUP_ON_TOGGLE: bool = true;

pub const COLOR_FEEDBACK: bool = false;

pub const REFLECT_ON: bool = false;

pub const ONLINE_PLAY: bool = false;
