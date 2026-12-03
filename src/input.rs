
use crate::config::BOT_CONTROLLER_INDEX;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct BotInput {
    pub stick_x: i8,
    pub stick_y: i8,
    pub cstick_x: i8,
    pub cstick_y: i8,
    pub attack: bool,
    pub special: bool,
    pub jump: bool,
    pub shield: bool,
    pub grab: bool,

    pub raw: Option<u32>,

    pub smash: bool,
}

impl BotInput {
    pub const NEUTRAL: BotInput = BotInput { stick_x: 0, stick_y: 0, cstick_x: 0, cstick_y: 0, attack: false, special: false, jump: false, shield: false, grab: false, raw: None, smash: false };
    pub fn neutral() -> Self { Self::default() }
    pub fn stick(x: f32, y: f32) -> Self {
        Self { stick_x: (x.clamp(-1.0, 1.0) * 127.0) as i8, stick_y: (y.clamp(-1.0, 1.0) * 127.0) as i8, ..Default::default() }
    }

    pub fn tilt(x: f32, y: f32) -> Self {
        let len = (x * x + y * y).sqrt().max(1e-3);
        let t = crate::brain::moves::TILT as f32;
        Self { stick_x: (x / len * t) as i8, stick_y: (y / len * t) as i8, ..Default::default() }
    }
}

pub static CURRENT_INPUT: Mutex<BotInput> = Mutex::new(BotInput::NEUTRAL);

pub static BRAIN_TICKS: AtomicU64 = AtomicU64::new(0);

pub static HOOK_FRAMES: AtomicU64 = AtomicU64::new(0);
static LAST_SEEN_TICK: AtomicU64 = AtomicU64::new(0);
static STALE_FRAMES: AtomicU64 = AtomicU64::new(0);

pub static CONTROL_ENABLED: AtomicBool = AtomicBool::new(true);

pub static BOT_PLAYING: AtomicBool = AtomicBool::new(false);

pub static BOT_ACTIVE: AtomicBool = AtomicBool::new(false);

pub static ONLINE_LOCK: AtomicBool = AtomicBool::new(false);

pub fn online_locked(allowed: bool, training: bool, opp_is_cpu: u32, lat_extra: u32) -> bool {
    !allowed && !training && opp_is_cpu != 1 && lat_extra >= 2
}

static RESET_REQUEST: AtomicBool = AtomicBool::new(false);
pub fn take_reset_request() -> bool { RESET_REQUEST.swap(false, Ordering::Relaxed) }
const ZERO32: AtomicU32 = AtomicU32::new(0);
const ZERO64: AtomicU64 = AtomicU64::new(0);

static PREV_RAW: [AtomicU32; 8] = [ZERO32; 8];

static ZR_TAP: AtomicU32 = AtomicU32::new(0);

pub static BOT_INDEX: AtomicI32 = AtomicI32::new(-1);

static BOT_INDEX_BY_HOTKEY: AtomicBool = AtomicBool::new(false);

static POLLS: AtomicU64 = AtomicU64::new(0);
static SEEN_POLL: [AtomicU64; 8] = [ZERO64; 8];

fn active_indices() -> Vec<i32> {
    let now = POLLS.load(Ordering::Relaxed);
    (0..8).filter(|i| { let s = SEEN_POLL[*i as usize].load(Ordering::Relaxed); s != 0 && now.saturating_sub(s) < 64 }).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Notice { BotOn, BotOff, AutoOn, AutoOff, NewOpponent, LabOn, LabOff, BenchDone }

static BENCH_SUMMARY: Mutex<String> = Mutex::new(String::new());

pub fn bench_flash() { PULSE.store((Notice::BenchDone as u32 + 1) << 8 | PULSE_FRAMES, Ordering::Relaxed); }
#[allow(dead_code)]
pub fn bench_done(summary: String) {
    if let Ok(mut g) = BENCH_SUMMARY.lock() { *g = summary; }
    notify(Notice::BenchDone, true);
}

pub static LAB_ON: AtomicBool = AtomicBool::new(false);

pub static LAT_NOW: AtomicU32 = AtomicU32::new(1);

static BOT_TOGGLE_HOLD: AtomicU32 = AtomicU32::new(0);

static AUTO_TOGGLE_HOLD: AtomicU32 = AtomicU32::new(0);

pub static LAB_MODE: AtomicU32 = AtomicU32::new(0);
pub fn lab_mode_name(m: u32) -> &'static str {
    match m {
        1 => "INFINI (crouch jab > CDC > crouch jab)",
        2 => "NAIR (toutes les routes du nair à tous les %, visée du spike apprise)",
        5 => "WIND GOD STEP (sur une plateforme : sature > crouch dash hors de la plateforme > nair en descendant ; de 30 à 70 %, en boucle ; map à plateformes)",
        4 => "ROUTES DU NAIR par % et par DI (EWGF > nair > EWGF à bas %, > side B > confirm aux % de side B ; geste du match, tableau par DI)",
        3 => "NUIT (TOUT : routes du nair, toutes les routes, celles de la session, les enchaînements ratés en match, l'infini, la Ferps ; en boucle)",
        _ => "COMBOS (toutes les routes, à plusieurs %)",
    }
}

pub const LAB_MODES: u32 = 6;

pub static RAW_INPUT: Mutex<[MappedInputs; 8]> = Mutex::new([MappedInputs { buttons: 0, lstick_x: 0, lstick_y: 0, rstick_x: 0, rstick_y: 0 }; 8]);

pub fn raw_input_of_bot_controller() -> MappedInputs {
    let idx = BOT_INDEX.load(Ordering::Relaxed);
    if !(0..8).contains(&idx) { return MappedInputs::default(); }
    RAW_INPUT.lock().map(|r| r[idx as usize]).unwrap_or_default()
}

static NOTICE_PENDING: Mutex<Option<Notice>> = Mutex::new(None);

static PULSE: AtomicU32 = AtomicU32::new(0);
const PULSE_FRAMES: u32 = 40;

pub static OPP_IS_CPU: AtomicU32 = AtomicU32::new(0);

fn handle_hotkeys(idx: usize, raw: u32, in_match: bool) { handle_hotkeys_stick(idx, raw, in_match, 0, 0) }

static CUT_WATCH: AtomicU32 = AtomicU32::new(0);
static CUT_RAW: AtomicU32 = AtomicU32::new(0);

const CUT_IDLE_READS: u32 = 90;

pub fn cut_step(watch: u32, activity: bool) -> (u32, bool) {
    if watch == 0 { return (0, false); }
    if activity { return (0, false); }
    if watch == 1 { return (0, true); }
    (watch - 1, false)
}

pub fn toggle_gesture(raw: u32, lx: i8, ly: i8) -> bool {
    use buttons::*;
    let shield = raw & GUARD != 0 || raw & GUARD_HOLD != 0;
    let dpad = raw & (APPEAL_LW | APPEAL_HI | APPEAL_SL | APPEAL_SR) != 0;
    let other = raw & (ATTACK | SPECIAL | CATCH | SMASH | ATTACK_RAW | SPECIAL_RAW | SPECIAL_RAW2) != 0;
    let still = (lx as i32).abs() <= 40 && (ly as i32).abs() <= 40;
    shield && raw & (JUMP | JUMP_MINI) != 0 && !dpad && !other && still
}

fn handle_hotkeys_stick(idx: usize, raw: u32, in_match: bool, lx: i8, ly: i8) {
    use buttons::*;
    let prev = PREV_RAW[idx.min(7)].swap(raw, Ordering::Relaxed);

    let w = CUT_WATCH.load(Ordering::Relaxed);
    if w > 0 && idx as i32 == BOT_INDEX.load(Ordering::Relaxed) {
        let held0 = CUT_RAW.load(Ordering::Relaxed);
        let moved = (lx as i32).abs() > 50 || (ly as i32).abs() > 50;

        let fresh = raw & !prev & !held0 != 0 || (raw & !prev != 0 && prev & held0 == 0);
        let (w2, resume) = cut_step(w, moved || fresh || !in_match || !AUTO_MODE.load(Ordering::Relaxed) || BOT_ACTIVE.load(Ordering::Relaxed));
        CUT_WATCH.store(w2, Ordering::Relaxed);
        if resume {
            BOT_ACTIVE.store(true, Ordering::Relaxed);
            crate::log!("[kazuyabot] le bot REPREND la main : coupé par ZR + X mais aucun input pendant 1,5 s (personne ne joue). Pour jouer toi-même : ZR + X puis bouge tout de suite ; pour l'arrêter pour de bon : mode automatique coupé (bouclier + croix gauche)");
        } else if w2 == 0 && (moved || fresh) {
            crate::log!("[kazuyabot] tu joues (input vu après la coupure) : le bot reste coupé jusqu'à la fin de la partie");
        }
    }
    let pressed = |b: u32| raw & b != 0 && prev & b == 0;
    let shield = raw & GUARD != 0 || raw & GUARD_HOLD != 0;

    let was_shield = prev & GUARD != 0 || prev & GUARD_HOLD != 0;
    if shield && !was_shield { ZR_TAP.store(1, Ordering::Relaxed); }
    else if shield {
        let t = ZR_TAP.load(Ordering::Relaxed);
        let dpad = raw & (APPEAL_LW | APPEAL_SR | APPEAL_SL | APPEAL_HI | JUMP | JUMP_MINI | ATTACK | SPECIAL | CATCH) != 0;
        if t > 0 { ZR_TAP.store(if dpad || t > 30 { 0 } else { t + 1 }, Ordering::Relaxed); }
    } else if was_shield {
        let t = ZR_TAP.swap(0, Ordering::Relaxed);

        let training = !cfg!(test) && unsafe { smash::app::smashball::is_training_mode() };
        if t > 0 && in_match && BOT_ACTIVE.load(Ordering::Relaxed) && training {
            let on = !LAB_ON.fetch_xor(true, Ordering::Relaxed);

            let kept = LAB_MODE.load(Ordering::Relaxed);
            let keep4 = kept == 4 || kept == 5;
            if on && !keep4 {
                LAB_MODE.store(3, Ordering::Relaxed);
                if !cfg!(test) { crate::log::write_async(LAB_MODE_FILE.to_string(), "3".to_string()); }
            }
            crate::log!("[kazuyabot] ZR : LABO {}", if !on { "coupé" } else if kept == 5 { "ACTIVÉ, banc WIND GOD STEP (plateforme)" } else if keep4 { "ACTIVÉ, banc ROUTES DU NAIR par % et par DI" } else { "ACTIVÉ, banc NUIT (tout, en boucle)" });
            notify(if on { Notice::LabOn } else { Notice::LabOff }, in_match);
        }
    }

    let lw_held = toggle_gesture(raw, lx, ly);
    let held_n = if lw_held { BOT_TOGGLE_HOLD.fetch_add(1, Ordering::Relaxed) + 1 } else { BOT_TOGGLE_HOLD.store(0, Ordering::Relaxed); 0 };
    let sl_held = shield && raw & APPEAL_SL != 0 && raw & (JUMP | JUMP_MINI) == 0;
    let sl_n = if sl_held { AUTO_TOGGLE_HOLD.fetch_add(1, Ordering::Relaxed) + 1 } else { AUTO_TOGGLE_HOLD.store(0, Ordering::Relaxed); 0 };
    if sl_n == 30 {
        let on = !AUTO_MODE.fetch_xor(true, Ordering::Relaxed);
        crate::log::write_async(AUTO_FILE.to_string(), (if on { "1" } else { "0" }).to_string());
        crate::log!("[kazuyabot] mode automatique {}", if on { "ACTIVÉ (le bot joue dès le début de chaque match)" } else { "coupé" });
        notify(if on { Notice::AutoOn } else { Notice::AutoOff }, in_match);
        return;
    }
    if !shield { return; }
    if held_n == 30 {
        let on = !BOT_ACTIVE.fetch_xor(true, Ordering::Relaxed);

        if on && BOT_INDEX.swap(idx as i32, Ordering::Relaxed) != idx as i32 {
            crate::log!("[kazuyabot] manette du bot : index {} (celle du raccourci)", idx);
        }
        if on { BOT_INDEX_BY_HOTKEY.store(true, Ordering::Relaxed); }
        crate::log!("[kazuyabot] bot {}", if on { "ACTIVÉ (ZR + X tenus 0,5 s)" } else { "coupé (ZR + X tenus 0,5 s sur ta manette, stick au repos)" });

        let piloting = in_match && BOT_PLAYING.load(Ordering::Relaxed) && AUTO_MODE.load(Ordering::Relaxed);
        CUT_RAW.store(raw, Ordering::Relaxed);
        CUT_WATCH.store(if !on && piloting { CUT_IDLE_READS } else { 0 }, Ordering::Relaxed);
        notify(if on { Notice::BotOn } else { Notice::BotOff }, in_match);
    } else if pressed(APPEAL_SR) {

        if raw & (JUMP | JUMP_MINI) == 0 { return; }
        let on = !LAB_ON.fetch_xor(true, Ordering::Relaxed);
        crate::log!("[kazuyabot] LABO {}", if on { "ACTIVÉ (enregistrement frame par frame ; si le bot joue : ses tests d'inputs)" } else { "coupé" });
        notify(if on { Notice::LabOn } else { Notice::LabOff }, in_match);
    } else if pressed(APPEAL_SL) {

        if raw & (JUMP | JUMP_MINI) != 0 {
            let on = crate::rematch::toggle();
            notify(if on { Notice::AutoOn } else { Notice::AutoOff }, in_match);
            if on && !AUTO_MODE.swap(true, Ordering::Relaxed) {
                crate::log::write_async(AUTO_FILE.to_string(), "1".to_string());
                crate::log!("[kazuyabot] mode automatique ACTIVÉ aussi (le bot joue dès le début de chaque match)");
            }
            return;
        }

        return;
    } else if pressed(APPEAL_HI) && false {
        let on = !AUTO_MODE.fetch_xor(true, Ordering::Relaxed);
        crate::log::write_async(AUTO_FILE.to_string(), (if on { "1" } else { "0" }).to_string());
        crate::log!("[kazuyabot] mode automatique {}", if on { "ACTIVÉ (le bot joue dès le début de chaque match)" } else { "coupé" });
        notify(if on { Notice::AutoOn } else { Notice::AutoOff }, in_match);
    } else if pressed(APPEAL_HI) {
        if LAB_ON.load(Ordering::Relaxed) {

            if raw & (JUMP | JUMP_MINI) == 0 { return; }
            let m = (LAB_MODE.load(Ordering::Relaxed) + 1) % LAB_MODES;
            LAB_MODE.store(m, Ordering::Relaxed);

            if !cfg!(test) { crate::log::write_async(LAB_MODE_FILE.to_string(), m.to_string()); }
            crate::log!("[kazuyabot] labo : le banc travaille maintenant {}", lab_mode_name(m));
            notify(Notice::LabOn, in_match);
            return;
        }
        RESET_REQUEST.store(true, Ordering::Relaxed);
        crate::log!("[kazuyabot] nouvel adversaire signalé");
        notify(Notice::NewOpponent, in_match);
    }
}

fn notify(n: Notice, in_match: bool) {
    if !in_match { return; }
    PULSE.store((n as u32 + 1) << 8 | PULSE_FRAMES, Ordering::Relaxed);
    if let Ok(mut p) = NOTICE_PENDING.lock() { *p = Some(n); }
}

pub fn pulse_color(advance: bool) -> Option<(f32, f32, f32)> {
    let p = PULSE.load(Ordering::Relaxed);
    if p & 0xFF == 0 { return None; }
    if advance { PULSE.store(p - 1, Ordering::Relaxed); }
    Some(match p >> 8 {
        1 | 3 | 8 => (0.1, 1.0, 0.1),
        2 | 4 | 7 => (1.0, 0.1, 0.1),
        6 => (1.0, 0.9, 0.1),
        _ => (0.2, 0.5, 1.0),
    })
}

pub fn show_pending_notice() {
    let Some(n) = NOTICE_PENDING.lock().ok().and_then(|mut p| p.take()) else { return };
    if !crate::config::POPUP_ON_TOGGLE { return; }

    let local = LAT_NOW.load(Ordering::Relaxed) <= 2;
    if OPP_IS_CPU.load(Ordering::Relaxed) != 1 && !local {
        crate::log!("[kazuyabot] pas de fenêtre de confirmation : partie en ligne (délai {} f : la pause casserait la partie)", LAT_NOW.load(Ordering::Relaxed));
        return;
    }
    let onoff = |b: bool| if b { "ON" } else { "OFF" };
    let title = match n {
        Notice::BotOn => "KAZUYABOT : ON. Le bot joue Kazuya. (ZR + X pour reprendre la main)",
        Notice::BotOff => "KAZUYABOT : OFF. Tu as la main.",
        Notice::AutoOn => "KAZUYABOT : mode auto ON. Le bot jouera dès le début de chaque match.",
        Notice::AutoOff => "KAZUYABOT : mode auto OFF.",
        Notice::NewOpponent => "KAZUYABOT : nouvel adversaire, habitudes oubliées.",
        Notice::LabOn => "KAZUYABOT : LABO ON. Tes frames (ou les tests du bot) sont enregistrées.",
        Notice::LabOff => "KAZUYABOT : LABO OFF. Enregistrement fini (dossier kazuyabot/labo).",
        Notice::BenchDone => "KAZUYABOT : banc d'essai TERMINÉ. Ce qui marche est sauvegardé et servira en match.",
    };
    if n == Notice::BenchDone {
        let mut sum = BENCH_SUMMARY.lock().map(|g| g.clone()).unwrap_or_default();
        if sum.len() > 900 { let mut k = 900; while !sum.is_char_boundary(k) { k -= 1; } sum.truncate(k); sum.push_str(" ..."); }
        let details = format!("{}\n\nCoupe le labo : bouclier + saut + croix droite.\0", sum);
        skyline::error::show_error(42, &format!("{title}\n\0"), &details);
        return;
    }
    let details = format!(
        "Bot : {}   |   Mode auto : {}   |   Labo : {}\n\nRaccourcis :\n- ZR + X tenus 0,5 s : bot ON / OFF\n- ZR seul (appui court, entraînement) : labo NUIT\n- bouclier + croix gauche tenus : mode auto ON / OFF\n- bouclier + saut + croix droite : LABO ON / OFF\n- bouclier + saut + croix haut (labo allumé) : travail du banc\n\nCette fenêtre ne s'affiche jamais en ligne.\0",
        onoff(BOT_ACTIVE.load(Ordering::Relaxed)), onoff(AUTO_MODE.load(Ordering::Relaxed)), onoff(LAB_ON.load(Ordering::Relaxed)));
    skyline::error::show_error(42, &format!("{title}\n\0"), &details);
}

pub static AUTO_MODE: AtomicBool = AtomicBool::new(crate::config::AUTO_MODE_DEFAULT);
const AUTO_FILE: &str = "sd:/ultimate/kazuyabot/auto.txt";

const LAB_MODE_FILE: &str = "sd:/ultimate/kazuyabot/labo_mode.txt";

pub fn load_auto_mode() {
    if let Ok(s) = std::fs::read_to_string(AUTO_FILE) { AUTO_MODE.store(s.trim() == "1", Ordering::Relaxed); }
    if let Ok(m) = std::fs::read_to_string(LAB_MODE_FILE).map(|s| s.trim().parse::<u32>().unwrap_or(0)) {
        LAB_MODE.store(m % LAB_MODES, Ordering::Relaxed);
        crate::log!("[kazuyabot] labo : le banc travaillera {}", lab_mode_name(m % LAB_MODES));
    }
    crate::log!("[kazuyabot] mode automatique : {}", if AUTO_MODE.load(Ordering::Relaxed) { "activé" } else { "coupé" });
}

pub static SIM_DELAY: AtomicU32 = AtomicU32::new(0);
const SIM_DELAY_FILE: &str = "sd:/ultimate/kazuyabot/delai_test.txt";
pub fn load_sim_delay() {
    let d = std::fs::read_to_string(SIM_DELAY_FILE).ok().and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(0).min(8);
    if d != SIM_DELAY.swap(d, Ordering::Relaxed) || d != 0 {
        crate::log!("[kazuyabot] délai d'inputs simulé : {} frame(s) en plus (delai_test.txt ; contre le CPU et au labo seulement){}", d, if d == 0 { " : coupé" } else { "" });
    }
}

pub fn sim_delay_now() -> usize {
    let d = SIM_DELAY.load(Ordering::Relaxed) as usize;
    if d == 0 { return 0; }
    if OPP_IS_CPU.load(Ordering::Relaxed) == 1 || LAB_ON.load(Ordering::Relaxed) { d } else { 0 }
}

pub fn on_match_start() {
    OVERRIDE_FRAMES.store(0, Ordering::Relaxed);
    load_sim_delay();
    if AUTO_MODE.load(Ordering::Relaxed) {
        BOT_ACTIVE.store(true, Ordering::Relaxed);
        crate::log!("[kazuyabot] mode automatique : bot activé pour ce match");
    }
}

pub fn set(input: BotInput) {
    if let Ok(mut c) = CURRENT_INPUT.lock() { *c = input; }
    let t = BRAIN_TICKS.fetch_add(1, Ordering::Relaxed) + 1;
    if let Ok(mut p) = PIPE.lock() { p.push(t, input); }
}

pub struct Pipe {

    line: std::collections::VecDeque<BotInput>,
    q: std::collections::VecDeque<(u64, BotInput)>,
    last_tick: u64,
    last: BotInput,

    pub polls: u64, pub repeats: u64, pub behind: u64, pub caught_up: u64, pub dropped: u64,
}

impl Pipe {
    const fn new() -> Self {
        Self { line: std::collections::VecDeque::new(), q: std::collections::VecDeque::new(), last_tick: 0, last: BotInput::NEUTRAL, polls: 0, repeats: 0, behind: 0, caught_up: 0, dropped: 0 }
    }
    fn push(&mut self, t: u64, i: BotInput) {
        self.q.push_back((t, i));
        while self.q.len() > 32 { self.q.pop_front(); }
    }

    pub fn take_delayed(&mut self, delay: usize) -> BotInput {
        let i = self.take();
        if delay == 0 { self.line.clear(); return i; }
        self.line.push_back(i);
        while self.line.len() > delay + 1 { self.line.pop_front(); }
        if self.line.len() == delay + 1 { self.line.pop_front().unwrap_or(BotInput::NEUTRAL) } else { BotInput::NEUTRAL }
    }

    pub fn take(&mut self) -> BotInput {
        self.polls += 1;
        while self.q.front().map_or(false, |e| e.0 <= self.last_tick) { self.q.pop_front(); }
        if self.q.is_empty() { self.repeats += 1; return self.last; }
        if self.q.len() >= 2 { self.behind += 1; }

        while self.q.len() >= 2 && self.q[0].1 == self.q[1].1 { self.q.pop_front(); self.caught_up += 1; }

        let mut i = 1;
        while self.q.len() > 3 && i < self.q.len() {
            if self.q[i].1 == self.q[i - 1].1 { self.q.remove(i); self.caught_up += 1; } else { i += 1; }
        }

        while self.q.len() > 4 { self.q.pop_front(); self.dropped += 1; }
        let (t, i) = self.q.pop_front().unwrap_or((self.last_tick, self.last));
        self.last_tick = t;
        self.last = i;
        i
    }

    pub fn skip_all(&mut self) {
        if let Some(&(t, i)) = self.q.back() { self.last_tick = t; self.last = i; }
        self.q.clear();
        self.line.clear();
    }

    pub fn report(&mut self) -> String {
        let s = format!("{} lectures, {} répétées (cerveau en retard), {} en retard d'une frame, {} rattrapées sur un stick tenu, {} perdues",
                        self.polls, self.repeats, self.behind, self.caught_up, self.dropped);
        self.polls = 0; self.repeats = 0; self.behind = 0; self.caught_up = 0; self.dropped = 0;
        s
    }
}

pub static PIPE: Mutex<Pipe> = Mutex::new(Pipe::new());

pub static SYNC_TICK: AtomicBool = AtomicBool::new(true);

pub fn bot_polls() -> u64 { HOOK_FRAMES.load(Ordering::Relaxed) }

pub fn sync_ok() -> bool { SYNC_TICK.load(Ordering::Relaxed) && HOOK_OK.load(Ordering::Relaxed) }

pub fn bot_in_control() -> bool {
    let last = LAST_OVERRIDE.load(Ordering::Relaxed);
    last != 0 && BRAIN_TICKS.load(Ordering::Relaxed) <= last + 2
}

pub mod buttons {
    pub const ATTACK: u32 = 0x1;
    pub const SPECIAL: u32 = 0x2;
    pub const JUMP: u32 = 0x4;
    pub const GUARD: u32 = 0x8;
    pub const CATCH: u32 = 0x10;
    pub const SMASH: u32 = 0x20;
    pub const JUMP_MINI: u32 = 0x40;
    pub const CSTICK_ON: u32 = 0x80;

    pub const ATTACK_RAW: u32 = 0x200;
    pub const SPECIAL_RAW: u32 = 0x800;
    pub const SPECIAL_RAW2: u32 = 0x20000;
    pub const GUARD_HOLD: u32 = 0x10000;
    pub const APPEAL_HI: u32 = 0x400;
    pub const APPEAL_LW: u32 = 0x1000;
    pub const APPEAL_SL: u32 = 0x2000;
    pub const APPEAL_SR: u32 = 0x4000;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct MappedInputs {
    pub buttons: u32,
    pub lstick_x: i8,
    pub lstick_y: i8,
    pub rstick_x: i8,
    pub rstick_y: i8,
}

pub static SMASH_MODE: AtomicU32 = AtomicU32::new(0);
pub static AERIAL_MODE: AtomicU32 = AtomicU32::new(0);
pub static GRAB_MODE: AtomicU32 = AtomicU32::new(0);
pub const SMASH_MODES: [&str; 4] = ["attaque + smash + stick à fond", "stick à fond + attaque", "C-stick", "C-stick + smash"];
pub const AERIAL_MODES: [&str; 3] = ["attaque + stick", "C-stick", "C-stick + smash"];
pub const GRAB_MODES: [&str; 3] = ["grab + bouclier + attaque", "bouclier + attaque", "grab seul"];

pub static BOT_GROUNDED: AtomicBool = AtomicBool::new(true);

fn axis(x: i8, y: i8) -> (i8, i8) {
    if (x as i32).abs() >= (y as i32).abs() { (x.signum(), 0) } else { (0, y.signum()) }
}

const DIR: i8 = 60;

pub fn to_mapped(i: &BotInput) -> MappedInputs {
    use buttons::*;

    if let Some(raw) = i.raw { return MappedInputs { buttons: raw, lstick_x: i.stick_x, lstick_y: i.stick_y, rstick_x: i.cstick_x, rstick_y: i.cstick_y }; }
    let mut b = 0u32;
    let (mut lx, mut ly, mut rx, mut ry) = (i.stick_x, i.stick_y, 0i8, 0i8);
    if i.attack { b |= ATTACK | ATTACK_RAW; }
    if i.special { b |= SPECIAL | SPECIAL_RAW | SPECIAL_RAW2; }
    if i.jump { b |= JUMP; }
    if i.shield {
        b |= GUARD;

        let dir = i.stick_x.unsigned_abs() >= 60 || i.stick_y <= -60;
        if !(dir && BOT_GROUNDED.load(Ordering::Relaxed)) { b |= GUARD_HOLD; }
    }
    if i.grab {
        b |= match GRAB_MODE.load(Ordering::Relaxed) { 0 => CATCH | GUARD | ATTACK, 1 => GUARD | ATTACK, _ => CATCH };
    }
    if i.cstick_x != 0 || i.cstick_y != 0 {
        let (dx, dy) = axis(i.cstick_x, i.cstick_y);
        if BOT_GROUNDED.load(Ordering::Relaxed) || i.smash {
            match SMASH_MODE.load(Ordering::Relaxed) {

                0 => { b |= ATTACK | SMASH; lx = dx * 127; ly = dy * 127; }
                1 => { b |= ATTACK; lx = dx * 127; ly = dy * 127; }
                2 => { b |= CSTICK_ON; rx = i.cstick_x; ry = i.cstick_y; }
                _ => { b |= CSTICK_ON | SMASH; rx = i.cstick_x; ry = i.cstick_y; }
            }
        } else {
            match AERIAL_MODE.load(Ordering::Relaxed) {
                0 => { b |= ATTACK; lx = dx * DIR; ly = dy * DIR; }
                1 => { b |= CSTICK_ON; rx = i.cstick_x; ry = i.cstick_y; }
                _ => { b |= CSTICK_ON | SMASH; rx = i.cstick_x; ry = i.cstick_y; }
            }
        }
    }
    MappedInputs { buttons: b, lstick_x: lx, lstick_y: ly, rstick_x: rx, rstick_y: ry }
}

static NEEDLE_FIM: &[u8] = &[
    0xff, 0x03, 0x02, 0xd1, 0xf7, 0x23, 0x00, 0xf9,
    0xf6, 0x57, 0x05, 0xa9, 0xf4, 0x4f, 0x06, 0xa9,
    0xfd, 0x7b, 0x07, 0xa9, 0xfd, 0xc3, 0x01, 0x91,
    0x3f, 0x04, 0x00, 0x31, 0xe0, 0x77, 0x00, 0x54,
];

const KNOWN_FIM: usize = 0x1750dd0;

const LDR_X17_8: u32 = 0x5800_0051;
const BR_X17: u32 = 0xd61f_0220;
const NOP: u32 = 0xd503_201f;

fn find_unique(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    let first = haystack.windows(needle.len()).position(|w| w == needle)?;
    let again = haystack[first + 1..].windows(needle.len()).position(|w| w == needle);
    if again.is_some() { None } else { Some(first) }
}

fn word(bytes: &[u8], at: usize) -> u32 { u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) }

fn hooked_copy_of_needle(bytes: &[u8]) -> bool {
    if bytes.len() < NEEDLE_FIM.len() { return false; }
    let w0 = word(bytes, 0);
    let jump = (w0 == LDR_X17_8 && word(bytes, 4) == BR_X17)
        || (w0 == NOP && word(bytes, 4) == LDR_X17_8 && word(bytes, 8) == BR_X17)
        || w0 & 0xFC00_0000 == 0x1400_0000;
    jump && bytes[20..32] == NEEDLE_FIM[20..32]
}

pub static OFFSET_FIM: LazyLock<Option<usize>> = LazyLock::new(|| unsafe {
    let start = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as *const u8;
    let end = skyline::hooks::getRegionAddress(skyline::hooks::Region::Rodata) as *const u8;
    if start.is_null() || end <= start { return None; }
    let text = std::slice::from_raw_parts(start, end.offset_from(start) as usize);
    if let Some(off) = find_unique(text, NEEDLE_FIM) {
        crate::log!("[kazuyabot] fonction de lecture de la manette à {:#x}", off);
        return Some(off);
    }

    if KNOWN_FIM + NEEDLE_FIM.len() <= text.len() && hooked_copy_of_needle(&text[KNOWN_FIM..KNOWN_FIM + NEEDLE_FIM.len()]) {
        crate::log!("[kazuyabot] fonction de lecture de la manette déjà détournée, offset connu {:#x}", KNOWN_FIM);
        return Some(KNOWN_FIM);
    }
    crate::log!("[kazuyabot] ERREUR : fonction de lecture de la manette introuvable (version du jeu ?) : le bot ne pourra pas jouer");
    None
});

type FimFn = unsafe extern "C" fn(*mut u8, i32, *mut MappedInputs, *mut u8, bool);

static NEXT_FIM: AtomicUsize = AtomicUsize::new(0);
static HOOK_TRIED: AtomicBool = AtomicBool::new(false);

pub static HOOK_OK: AtomicBool = AtomicBool::new(false);

static FIM_DEPTH: AtomicU32 = AtomicU32::new(0);

static LAST_OVERRIDE: AtomicU64 = AtomicU64::new(0);

pub static OVERRIDE_FRAMES: AtomicU64 = AtomicU64::new(0);

unsafe extern "C" fn kazuyabot_input_hook(
    mappings: *mut u8,
    player_idx: i32,
    out: *mut MappedInputs,
    controller_struct: *mut u8,
    arg: bool,
) {
    if FIM_DEPTH.fetch_add(1, Ordering::Relaxed) >= 8 {
        FIM_DEPTH.fetch_sub(1, Ordering::Relaxed);
        static WARNED: AtomicBool = AtomicBool::new(false);
        if !WARNED.swap(true, Ordering::Relaxed) {
            crate::log!("[kazuyabot] ERREUR : boucle entre les hooks de la manette, appel coupé pour éviter le crash");
        }
        return;
    }
    let next = NEXT_FIM.load(Ordering::Relaxed);
    if next != 0 {
        let f: FimFn = std::mem::transmute(next);
        f(mappings, player_idx, out, controller_struct, arg);
    }
    FIM_DEPTH.fetch_sub(1, Ordering::Relaxed);
    after_mapping(player_idx, out);
}

unsafe fn after_mapping(player_idx: i32, out: *mut MappedInputs) {
    note_controller(player_idx);
    if out.is_null() || !(0..8).contains(&player_idx) { return; }
    let poll = POLLS.fetch_add(1, Ordering::Relaxed) + 1;
    SEEN_POLL[player_idx as usize].store(poll, Ordering::Relaxed);

    let t = BRAIN_TICKS.load(Ordering::Relaxed);
    let in_match = t != 0 && STALE_FRAMES.load(Ordering::Relaxed) <= 10;

    handle_hotkeys_stick(player_idx as usize, (*out).buttons, in_match, (*out).lstick_x, (*out).lstick_y);

    if let Ok(mut r) = RAW_STICKS.lock() {
        let h = &mut r[player_idx as usize];
        h.rotate_right(1);
        h[0] = ((*out).lstick_x, (*out).lstick_y);
    }
    if let Ok(mut r) = RAW_INPUT.lock() { r[player_idx as usize] = *out; }
    let mut bot = BOT_INDEX.load(Ordering::Relaxed);
    let act = active_indices();
    if bot < 0 || (!act.contains(&bot) && !BOT_INDEX_BY_HOTKEY.load(Ordering::Relaxed)) {

        let pick = if act.len() == 1 { Some(act[0]) } else if act.contains(&BOT_CONTROLLER_INDEX) { Some(BOT_CONTROLLER_INDEX) } else { act.first().copied() };
        if let Some(p) = pick {
            if p != bot {
                crate::log!("[kazuyabot] manette du bot : index {} ({})", p, if act.len() == 1 { "la seule manette utilisée" } else { "J1 : plusieurs manettes ; raccourci sur une autre manette pour la choisir" });
                BOT_INDEX.store(p, Ordering::Relaxed);
                bot = p;
            }
        }
    }
    if player_idx != bot { return; }
    HOOK_FRAMES.fetch_add(1, Ordering::Relaxed);

    if SYNC_TICK.load(Ordering::Relaxed) { crate::brain::tick_from_hook(); }
    let t = BRAIN_TICKS.load(Ordering::Relaxed);
    let in_match = t != 0 && STALE_FRAMES.load(Ordering::Relaxed) <= 10;
    if t == LAST_SEEN_TICK.swap(t, Ordering::Relaxed) {
        STALE_FRAMES.fetch_add(1, Ordering::Relaxed);
    } else {
        STALE_FRAMES.store(0, Ordering::Relaxed);
    }

    if !in_match || !BOT_ACTIVE.load(Ordering::Relaxed) || !CONTROL_ENABLED.load(Ordering::Relaxed)
        || !BOT_PLAYING.load(Ordering::Relaxed) || ONLINE_LOCK.load(Ordering::Relaxed) {
        if let Ok(mut p) = PIPE.lock() { p.skip_all(); }
        return;
    }
    let i = match PIPE.lock() { Ok(mut p) => p.take_delayed(sim_delay_now()), Err(_) => match CURRENT_INPUT.lock() { Ok(g) => *g, Err(_) => return } };
    *out = to_mapped(&i);
    LAST_OVERRIDE.store(t.max(1), Ordering::Relaxed);
    if let Ok(mut h) = INJECTED.lock() { h.rotate_right(1); h[0] = ((*out).lstick_x, (*out).lstick_y); }
    OVERRIDE_FRAMES.fetch_add(1, Ordering::Relaxed);
}

fn note_controller(idx: i32) {
    static SEEN: AtomicU32 = AtomicU32::new(0);
    if !(0..32).contains(&idx) { return; }
    let bit = 1u32 << idx;
    if SEEN.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
        crate::log!("[kazuyabot] manette vue par le jeu : index {} (thread {})", idx, unsafe { thread_name() });
    }
}

pub static INJECTED: Mutex<[(i8, i8); 16]> = Mutex::new([(0, 0); 16]);

pub static RAW_STICKS: Mutex<[[(i8, i8); 16]; 8]> = Mutex::new([[(0, 0); 16]; 8]);

pub fn bot_controller_sticks() -> Vec<(f32, f32)> {
    let v = |p: &(i8, i8)| (p.0 as f32 / 127.0, p.1 as f32 / 127.0);
    if bot_in_control() {
        INJECTED.lock().map(|h| h.iter().map(v).collect()).unwrap_or_default()
    } else {
        let idx = BOT_INDEX.load(Ordering::Relaxed);
        if !(0..8).contains(&idx) { return Vec::new(); }
        RAW_STICKS.lock().map(|r| r[idx as usize].iter().map(v).collect()).unwrap_or_default()
    }
}

pub unsafe fn thread_name() -> String {
    let t = skyline::nn::os::GetCurrentThread();
    if t.is_null() { return "?".into(); }
    let p = skyline::nn::os::GetThreadNamePointer(t);
    if p.is_null() { return "?".into(); }
    std::ffi::CStr::from_ptr(p as *const std::ffi::c_char).to_string_lossy().into_owned()
}

#[derive(Debug, PartialEq)]
enum Prologue { Vanilla, Hooked(usize), Unknown }

fn prologue_kind(w: &[u32; 5], addr: usize) -> Prologue {
    let vanilla: [u32; 4] = std::array::from_fn(|i| word(NEEDLE_FIM, 4 * i));
    if w[..4] == vanilla { return Prologue::Vanilla; }
    let lit = |lo: u32, hi: u32| lo as usize | (hi as usize) << 32;
    if w[0] == LDR_X17_8 && w[1] == BR_X17 { return Prologue::Hooked(lit(w[2], w[3])); }
    if w[0] == NOP && w[1] == LDR_X17_8 && w[2] == BR_X17 { return Prologue::Hooked(lit(w[3], w[4])); }
    if w[0] & 0xFC00_0000 == 0x1400_0000 {
        let imm = ((w[0] << 6) as i32 >> 6) as isize;
        return Prologue::Hooked((addr as isize + imm * 4) as usize);
    }
    Prologue::Unknown
}

unsafe fn symbol_name(addr: usize) -> String {
    let mut buf = [0u8; 160];
    let _ = skyline::nn::diag::GetSymbolName(buf.as_mut_ptr(), buf.len() as u64, addr as u64);
    let n = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

pub fn install() {
    load_auto_mode();
    let _ = *OFFSET_FIM;
}

pub fn ensure_hook() {
    if HOOK_TRIED.swap(true, Ordering::Relaxed) { return; }
    unsafe { install_hook_now(); }
}

unsafe fn install_hook_now() {
    let Some(off) = *OFFSET_FIM else {
        crate::log!("[kazuyabot] ERREUR : pas de hook des inputs (fonction introuvable) : le bot ne pourra pas jouer");
        return;
    };
    let base = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as *const u8;
    if base.is_null() { return; }
    let addr = base.add(off) as *const u32;
    let read = || -> [u32; 5] { std::array::from_fn(|i| std::ptr::read_volatile(addr.add(i))) };
    let w = read();
    let ours = kazuyabot_input_hook as FimFn as usize;
    crate::log!("[kazuyabot] début de la fonction : {:08x} {:08x} {:08x} {:08x} | hook du bot à {:#x} (thread {})", w[0], w[1], w[2], w[3], ours, thread_name());
    match prologue_kind(&w, addr as usize) {
        Prologue::Vanilla => crate::log!("[kazuyabot] fonction intacte : hook direct"),
        Prologue::Hooked(t) if t == ours => {
            crate::log!("[kazuyabot] le hook du bot est déjà en place");
            HOOK_OK.store(NEXT_FIM.load(Ordering::Relaxed) != 0, Ordering::Relaxed);
            return;
        }
        Prologue::Hooked(t) => {
            let name = symbol_name(t);
            let who = match name.as_str() {
                "" => "nom inconnu".to_string(),
                "handle_final_input_mapping" => "handle_final_input_mapping = Training Modpack".to_string(),
                _ => name,
            };
            crate::log!("[kazuyabot] déjà détournée par un autre plugin ({}, {:#x}) : le bot se branche devant lui, il reste appelé", who, t);
        }
        Prologue::Unknown => {
            crate::log!("[kazuyabot] ERREUR : début de fonction inconnu, hook annulé par sécurité : le bot ne pourra pas jouer");
            return;
        }
    }

    skyline::hooks::A64HookFunction(
        addr as *const skyline::libc::c_void,
        ours as *const skyline::libc::c_void,
        NEXT_FIM.as_ptr() as *mut *mut skyline::libc::c_void,
    );
    let next = NEXT_FIM.load(Ordering::Relaxed);
    if next == 0 {
        crate::log!("[kazuyabot] ERREUR : skyline n'a pas pu poser le hook des inputs");
        return;
    }
    HOOK_OK.store(true, Ordering::Relaxed);
    let w = read();
    crate::log!("[kazuyabot] hook des inputs installé : {:08x} {:08x} {:08x} {:08x} (suite de la chaîne {:#x})", w[0], w[1], w[2], w[3], next);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn the_simulated_delay_hands_each_input_d_reads_later() {
        for d in 0usize..=8 {
            let mut p = Pipe::new();
            let mut got = Vec::new();
            for t in 1..=20u64 {
                p.push(t, BotInput { stick_x: t as i8, attack: t == 7, ..BotInput::NEUTRAL });
                got.push(p.take_delayed(d));
            }
            for (k, i) in got.iter().enumerate() {
                let want = if k < d { 0 } else { (k - d + 1) as i8 };
                assert_eq!(i.stick_x, want, "délai {d}, lecture {k}");
                assert_eq!(i.attack, k >= d && k - d + 1 == 7, "délai {d} : le bouton arrive avec son stick");
            }
        }

        let mut p = Pipe::new();
        for t in 1..=5u64 { p.push(t, BotInput { stick_x: t as i8, ..BotInput::NEUTRAL }); p.take_delayed(3); }
        p.push(6, BotInput { stick_x: 6, ..BotInput::NEUTRAL });
        assert_eq!(p.take_delayed(0).stick_x, 6);
    }
    #[test]
    fn signature_search() {
        let mut hay = vec![0u8; 1000];
        hay[500..532].copy_from_slice(NEEDLE_FIM);
        assert_eq!(find_unique(&hay, NEEDLE_FIM), Some(500));
        hay[800..832].copy_from_slice(NEEDLE_FIM);
        assert_eq!(find_unique(&hay, NEEDLE_FIM), None);
    }
    #[test]
    fn prologue_detection() {
        let v = |i: usize| word(NEEDLE_FIM, 4 * i);

        assert_eq!(prologue_kind(&[v(0), v(1), v(2), v(3), v(4)], 0x1000), Prologue::Vanilla);

        assert_eq!(prologue_kind(&[LDR_X17_8, BR_X17, 0x149be904, 0x38, v(4)], 0x1000), Prologue::Hooked(0x38_149b_e904));

        assert_eq!(prologue_kind(&[NOP, LDR_X17_8, BR_X17, 0xc39d3f8c, 0x7a], 0x1000), Prologue::Hooked(0x7a_c39d_3f8c));

        assert_eq!(prologue_kind(&[0x1400_0010, 0, 0, 0, 0], 0x1000), Prologue::Hooked(0x1040));
        assert_eq!(prologue_kind(&[0x17ff_fffe, 0, 0, 0, 0], 0x1000), Prologue::Hooked(0xff8));

        assert_eq!(prologue_kind(&[0xd503_201f, 0xd503_201f, 0, 0, 0], 0x1000), Prologue::Unknown);
    }
    #[test]
    fn needle_fallback_on_hooked_function() {
        let mut b = NEEDLE_FIM.to_vec();
        assert!(!hooked_copy_of_needle(&b));
        b[0..4].copy_from_slice(&LDR_X17_8.to_le_bytes());
        b[4..8].copy_from_slice(&BR_X17.to_le_bytes());
        b[8..16].copy_from_slice(&0x38_149b_e904u64.to_le_bytes());
        assert!(hooked_copy_of_needle(&b));
        b[24] ^= 0xff;
        assert!(!hooked_copy_of_needle(&b));
    }
    #[test]
    fn hotkeys_and_confirmation() {
        use buttons::*;
        assert!(!BOT_ACTIVE.load(Ordering::Relaxed));
        handle_hotkeys(1, GUARD, true);
        handle_hotkeys(1, GUARD | APPEAL_LW, true);
        assert!(BOT_ACTIVE.load(Ordering::Relaxed));
        assert_eq!(BOT_INDEX.load(Ordering::Relaxed), 1, "la manette du raccourci devient celle du bot");
        assert_eq!(pulse_color(true), Some((0.1, 1.0, 0.1)));
        handle_hotkeys(1, GUARD | APPEAL_LW, true);
        assert!(BOT_ACTIVE.load(Ordering::Relaxed));
        handle_hotkeys(1, 0, true);
        handle_hotkeys(1, GUARD | APPEAL_HI, true);
        assert!(take_reset_request());
        assert!(!take_reset_request());
        assert_eq!(pulse_color(false), Some((0.2, 0.5, 1.0)));
        handle_hotkeys(1, 0, true);
        handle_hotkeys(1, GUARD | JUMP | APPEAL_SR, true);
        assert!(LAB_ON.load(Ordering::Relaxed));
        assert_eq!(pulse_color(false), Some((1.0, 0.9, 0.1)));

        let m0 = LAB_MODE.load(Ordering::Relaxed);
        handle_hotkeys(1, 0, true);
        handle_hotkeys(1, GUARD | JUMP | APPEAL_HI, true);
        assert_eq!(LAB_MODE.load(Ordering::Relaxed), (m0 + 1) % LAB_MODES);
        assert!(!RESET_REQUEST.swap(false, Ordering::Relaxed), "pas de « nouvel adversaire » pendant le labo");
        for _ in 1..LAB_MODES {
            handle_hotkeys(1, 0, true);
            handle_hotkeys(1, GUARD | JUMP | APPEAL_HI, true);
        }
        assert_eq!(LAB_MODE.load(Ordering::Relaxed), m0);
        handle_hotkeys(1, 0, true);
        handle_hotkeys(1, GUARD | JUMP | APPEAL_SR, true);
        assert!(!LAB_ON.load(Ordering::Relaxed));
        handle_hotkeys(1, 0, true);
        handle_hotkeys(1, GUARD | APPEAL_LW, true);
        assert!(!BOT_ACTIVE.load(Ordering::Relaxed));
        assert_eq!(pulse_color(false), Some((1.0, 0.1, 0.1)));
        for _ in 0..PULSE_FRAMES { pulse_color(true); }
        assert_eq!(pulse_color(false), None);
    }
    #[test]
    fn pipe_never_loses_a_command_frame() {
        let a = |x: i8, y: i8, atk: bool| BotInput { stick_x: x, stick_y: y, attack: atk, ..Default::default() };
        let mut p = Pipe::new();

        p.push(1, a(90, -90, false));
        p.push(2, a(0, -127, false));
        assert_eq!(p.take(), a(90, -90, false));
        p.push(3, a(90, -90, true));
        assert_eq!(p.take(), a(0, -127, false));
        assert_eq!(p.take(), a(90, -90, true), "le A de l'EWGF arrive quand même");

        assert_eq!(p.take(), a(90, -90, true));

        p.push(4, a(0, 0, false));
        p.push(5, a(0, 0, false));
        p.push(6, a(64, 0, false));
        assert_eq!(p.take(), a(0, 0, false));
        assert_eq!(p.take(), a(64, 0, false));
        assert!(p.caught_up >= 1 && p.dropped == 0);

        for t in 7..20 { p.push(t, a(t as i8, 0, false)); }
        let _ = p.take();
        assert!(p.q.len() <= 3);

        let mut p = Pipe::new();
        for (t, i) in [(1, a(0, 0, false)), (2, a(0, 0, false)), (3, a(64, 0, false)), (4, a(0, -127, false)), (5, a(90, -90, true))] { p.push(t, i); }
        let got: Vec<BotInput> = (0..4).map(|_| p.take()).collect();
        assert!(got.contains(&a(64, 0, false)) && got.contains(&a(0, -127, false)) && got.contains(&a(90, -90, true)), "623 + A intact : {:?}", got);
    }
    #[test]
    fn mapping() {
        use buttons::*;

        let grab = to_mapped(&BotInput { grab: true, ..Default::default() });
        assert_eq!(grab.buttons, CATCH | GUARD | ATTACK);
        BOT_GROUNDED.store(true, Ordering::Relaxed);
        let dsmash = to_mapped(&BotInput { cstick_y: -127, stick_x: 90, ..Default::default() });
        assert_eq!(dsmash.buttons, ATTACK | SMASH);

        assert_eq!((dsmash.lstick_x, dsmash.lstick_y, dsmash.rstick_x), (0, -127, 0), "le stick donne la direction du smash");

        BOT_GROUNDED.store(false, Ordering::Relaxed);
        let oos = to_mapped(&BotInput { cstick_y: 127, smash: true, ..Default::default() });
        assert_eq!((oos.buttons, oos.lstick_y), (ATTACK | SMASH, 127));
        BOT_GROUNDED.store(true, Ordering::Relaxed);
        BOT_GROUNDED.store(false, Ordering::Relaxed);
        let bair = to_mapped(&BotInput { cstick_x: -127, stick_x: 127, ..Default::default() });
        assert_eq!(bair.buttons, ATTACK);
        assert_eq!((bair.lstick_x, bair.lstick_y), (-DIR, 0), "aerial vers l'arrière, à mi-course");

        AERIAL_MODE.store(1, Ordering::Relaxed);
        let old = to_mapped(&BotInput { cstick_x: -127, ..Default::default() });
        assert_eq!((old.buttons, old.rstick_x), (CSTICK_ON, -127));
        AERIAL_MODE.store(0, Ordering::Relaxed);
        BOT_GROUNDED.store(true, Ordering::Relaxed);
        let shield = to_mapped(&BotInput { shield: true, ..Default::default() });
        assert_eq!(shield.buttons, GUARD | GUARD_HOLD);

        let dodge = to_mapped(&BotInput { shield: true, stick_y: -127, ..Default::default() });
        assert_eq!(dodge.buttons, GUARD, "esquive sur place : bouclier seul + bas");
        let roll = to_mapped(&BotInput { shield: true, stick_x: -127, ..Default::default() });
        assert_eq!(roll.buttons, GUARD, "roulade : bouclier seul + côté");
        let tilt = to_mapped(&BotInput { shield: true, stick_x: 30, ..Default::default() });
        assert_eq!(tilt.buttons, GUARD | GUARD_HOLD);

        BOT_GROUNDED.store(false, Ordering::Relaxed);
        let ad = to_mapped(&BotInput { shield: true, stick_x: -127, ..Default::default() });
        assert_eq!(ad.buttons, GUARD | GUARD_HOLD);
        BOT_GROUNDED.store(true, Ordering::Relaxed);

        let a = to_mapped(&BotInput { attack: true, stick_x: 90, stick_y: -90, ..Default::default() });
        assert_eq!(a.buttons, ATTACK | ATTACK_RAW);
        let b = to_mapped(&BotInput { special: true, ..Default::default() });
        assert_eq!(b.buttons, SPECIAL | SPECIAL_RAW | SPECIAL_RAW2);
    }

    #[test]
    fn the_public_build_does_not_play_online() {
        assert!(online_locked(false, false, 2, 5));
        assert!(online_locked(false, false, 0, 2));
        assert!(!online_locked(false, false, 2, 0));
        assert!(!online_locked(false, false, 2, 1));
        assert!(!online_locked(false, false, 1, 5));
        assert!(!online_locked(false, true, 2, 5));
        assert!(!online_locked(true, false, 2, 5));
    }
}
