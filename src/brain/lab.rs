
use crate::brain::kz::cmd::{cat4_names, status_name};
use crate::brain::kz::Flags;
use crate::game_state::FighterSnapshot;
use crate::input::{buttons, MappedInputs};
use smash::lib::lua_const::*;
use std::collections::VecDeque;

const DIR: &str = "sd:/ultimate/kazuyabot/labo";
const PART_BYTES: usize = 70_000;
const MAX_BYTES: usize = 2_000_000;
const KEEP_SESSIONS: u32 = 6;

const FLUSH_EVERY: u64 = 300;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who { Human, Bot }

#[derive(Clone, Copy, Debug)]
struct ThrowTrack { start: u64, free_at: Option<u64>, free_mf: f32, release: Option<u64>, noted_next: bool, a_at: Option<u64>, ewgf_at: Option<u64> }

#[derive(Clone, Debug, Default)]
pub struct Hints {
    pub cdc: Vec<(crate::brain::kz::EarlyKind, u32, u8, u32)>,
    pub dthrow_faf: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
struct CdTrack { t3: u64, t_cd: u64 }

pub struct Lab {
    pub on: bool,
    session: u32,
    take: u32,
    part: u32,
    buf: String,
    total: usize,
    full_noted: bool,
    last_flush: u64,
    cleaned: bool,
    prev_key: String,
    repeat: u32,
    repeat_from: u64,

    hist: VecDeque<(u64, MappedInputs, u8)>,

    mhist: VecDeque<(MappedInputs, u8, Option<crate::brain::kz::cmd::Ctx>, f32)>,

    pub new_macros: Vec<(crate::brain::kz::cmd::Cmd, crate::brain::kz::cmd::Ctx)>,
    prev_status: i32,
    status_since: u64,
    prev_opp_pct: f32,
    prev_opp_hs: bool,
    throw: Option<ThrowTrack>,
    cd: Option<CdTrack>,

    pub hints: Hints,
    pub lines: u32,

    pub notes: Vec<String>,
}

impl Default for Lab { fn default() -> Self { Self::new() } }

pub fn numpad(x: i32, y: i32, fwd: f32) -> u8 {
    const T: i32 = 25;
    let x = if fwd < 0.0 { -x } else { x };
    let (ax, ay) = (x.abs(), y.abs());
    let mut dx = if ax >= T { x.signum() } else { 0 };
    let mut dy = if ay >= T { y.signum() } else { 0 };
    if dx != 0 && dy != 0 {

        if ax.min(ay) * 10 < ax.max(ay) * 4 { if ax > ay { dy = 0 } else { dx = 0 } }
    }
    match (dx, dy) { (-1, -1) => 1, (0, -1) => 2, (1, -1) => 3, (-1, 0) => 4, (0, 0) => 5, (1, 0) => 6, (-1, 1) => 7, (0, 1) => 8, _ => 9 }
}

pub fn button_letters(b: u32) -> String {
    use buttons::*;
    let mut s = String::new();
    for (bit, c) in [(ATTACK, 'A'), (SPECIAL, 'B'), (JUMP, 'X'), (GUARD, 'R'), (CATCH, 'Z'), (SMASH, 'S'), (CSTICK_ON, 'C')] {
        if b & bit != 0 { s.push(c); }
    }
    s
}

fn calm(s: i32) -> bool {
    [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_FALL,
     *FIGHTER_STATUS_KIND_CLIFF_WAIT, *FIGHTER_STATUS_KIND_REBIRTH, *FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_STANDBY].contains(&s)
}

fn is_throw(s: i32) -> bool { s == *FIGHTER_STATUS_KIND_THROW }

fn is_attack_like(s: i32) -> bool {
    s == *FIGHTER_STATUS_KIND_ATTACK || s == *FIGHTER_STATUS_KIND_ATTACK_DASH || s == *FIGHTER_STATUS_KIND_ATTACK_S3
        || s == *FIGHTER_STATUS_KIND_ATTACK_HI3 || s == *FIGHTER_STATUS_KIND_ATTACK_LW3 || s == *FIGHTER_STATUS_KIND_ATTACK_HI4_START
        || s == *FIGHTER_STATUS_KIND_ATTACK_S4_START || s == *FIGHTER_STATUS_KIND_ATTACK_LW4_START || s == *FIGHTER_STATUS_KIND_JUMP_SQUAT
        || s == *FIGHTER_STATUS_KIND_CATCH || s >= *FIGHTER_STATUS_KIND_SPECIAL_N
}

impl Lab {
    pub fn new() -> Self {
        Self { on: false, session: 0, take: 0, part: 0, buf: String::new(), total: 0, full_noted: false, last_flush: 0, cleaned: false,
               prev_key: String::new(), repeat: 0, repeat_from: 0, hist: VecDeque::new(), mhist: VecDeque::new(), new_macros: Vec::new(), prev_status: -1, status_since: 0,
               prev_opp_pct: 0.0, prev_opp_hs: false, throw: None, cd: None, hints: Hints::default(), lines: 0, notes: Vec::new() }
    }

    fn path(&self) -> String { format!("{DIR}/labo_{}_{:02}.txt", self.session, self.part) }

    pub fn set_on(&mut self, on: bool, frame: u64, header: &str) {
        if on == self.on { return; }
        self.on = on;
        if on {
            self.session = crate::log::SESSION_ID.load(std::sync::atomic::Ordering::Relaxed);
            if !self.cleaned { self.cleaned = true; self.clean_old(); }
            self.take += 1;
            if self.part == 0 { self.part = 1; }
            self.prev_key.clear();
            self.repeat = 0;
            self.hist.clear();
            self.prev_status = -1;
            self.throw = None;
            self.raw(format!("#### LABO enregistrement {} (session {}, {}) : {}", self.take, self.session, crate::log::version(), header));
            self.raw("#### chaque ligne : frame | T = toi, B = bot | entrée lue à cette frame (direction 1-9 : 6 = vers l'adversaire, 5 = neutre ; boutons A B X(saut) R(bouclier) Z(grab) S(smash) C(C-stick) ; stick brut -127..127 ; [bits]) | vu = stick du combattant (ce que le jeu a déjà lu) | statut de Kazuya, frame de son animation, * = il peut agir | cd[k compte à rebours d'annulation, h frames tenues, C annulable, N neutre vu] | cmd = commandes reconnues par le jeu | x, vx | lui : statut, hitstun restant, %, écart (x vers l'adversaire, y)".to_string());
            crate::log!("[kazuyabot] f{} LABO : enregistrement {} dans {}", frame, self.take, self.path());
        } else {
            self.flush_pending_repeat();
            self.raw(format!("#### LABO coupé (enregistrement {}, {} lignes au total)", self.take, self.lines));
            self.flush(true, frame);
            crate::log!("[kazuyabot] f{} LABO coupé : {} lignes, dernier fichier {}", frame, self.lines, self.path());
        }
    }

    fn clean_old(&self) {
        let Ok(rd) = std::fs::read_dir(DIR) else { return };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let Some(rest) = n.strip_prefix("labo_") else { continue };
            let Some(id) = rest.split('_').next().and_then(|s| s.parse::<u32>().ok()) else { continue };
            if id + KEEP_SESSIONS <= self.session { let _ = std::fs::remove_file(e.path()); }
        }
    }

    fn raw(&mut self, s: String) {
        if self.total > MAX_BYTES {
            if !self.full_noted {
                self.full_noted = true;
                crate::log!("[kazuyabot] LABO : 2 Mo enregistrés, la suite n'est plus écrite (coupe et relance le jeu pour une nouvelle session)");
            }
            return;
        }
        self.total += s.len() + 1;
        self.buf.push_str(&s);
        self.buf.push('\n');
        self.lines += 1;
        if self.buf.len() > PART_BYTES {
            crate::log::write_async(self.path(), std::mem::take(&mut self.buf));
            self.part += 1;
        }
    }

    pub fn flush(&mut self, force: bool, frame: u64) {
        if self.buf.is_empty() { return; }
        if !force && frame < self.last_flush + FLUSH_EVERY { return; }
        self.last_flush = frame;
        crate::log::write_async(self.path(), self.buf.clone());
    }

    fn flush_pending_repeat(&mut self) {
        if self.repeat > 0 {
            let r = self.repeat;
            let from = self.repeat_from;
            self.repeat = 0;
            self.raw(format!("        (même chose {} frame(s) depuis f{})", r, from));
        }
    }

    pub fn note(&mut self, frame: u64, s: &str) {
        if !self.on { return; }
        self.flush_pending_repeat();
        self.raw(format!("## f{} {}", frame, s));
    }

    fn inputs_since(&self, from: u64, max: usize) -> String {
        let v: Vec<String> = self.hist.iter().filter(|(f, _, _)| *f >= from).map(|(_, i, d)| {
            let b = button_letters(i.buttons);
            format!("{}{}", d, b)
        }).collect();
        let skip = v.len().saturating_sub(max);
        v[skip..].join(" ")
    }

    fn human_macro(&mut self, frame: u64, st: i32) {
        use crate::brain::kz::cmd::Cmd;
        let cmd = if st == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F { Cmd::Ewgf }
            else if st == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2 { Cmd::Wgf }
            else if st == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S { Cmd::SpinDemon }
            else if st == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP { Cmd::Cd }
            else { return };

        let n = self.mhist.len();
        if n < 3 { return; }
        let past: Vec<(u32, i8, i8, i8, i8, u8)> = self.mhist.iter().take(n - 1).map(|(i, d, _, f)| {
            let flip = |v: i8| if *f < 0.0 { v.saturating_neg() } else { v };
            (i.buttons, flip(i.lstick_x), i.lstick_y, flip(i.rstick_x), i.rstick_y, *d)
        }).collect();
        let Some((frames, press)) = crate::brain::kz::macros::cut(&past) else { return };

        let first = n - 1 - frames.len();
        let Some(ctx) = self.mhist.get(first).and_then(|e| e.2) else { return };
        if cmd.n_synth(ctx) == 0 { return; }
        let m = crate::brain::kz::macros::Macro { cmd: cmd.name().into(), ctx: ctx.name().into(), frames: frames.clone(), press, from: format!("toi (labo, session {})", self.session) };
        if crate::brain::kz::macros::TABLE.read().map_or(false, |t| t.contains(&m)) { return; }
        crate::brain::kz::macros::set(m);
        self.new_macros.push((cmd, ctx));
        let seq: Vec<String> = frames.iter().map(|f| {
            let d = numpad(f.1 as i32, f.2 as i32, 1.0);
            format!("{}{}", d, button_letters(f.0))
        }).collect();
        let s = format!("TA MACRO {} ({}) enregistrée : {} ({} frames) : le bot la rejouera telle quelle d'abord", cmd.name(), ctx.name(), seq.join(" "), frames.len());
        self.note(frame, &s);
        crate::log!("[kazuyabot] f{} labo : {}", frame, s);
    }

    fn human_cd(&mut self, frame: u64, st: i32) {
        use crate::brain::kz::EarlyKind;
        let step = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
        if st == step {

            let t3 = self.hist.iter().rev().filter(|(f, _, d)| *f < frame && *d == 3).map(|(f, _, _)| *f).next().unwrap_or(frame.saturating_sub(1));
            self.cd = Some(CdTrack { t3, t_cd: frame });
            return;
        }
        let Some(cd) = self.cd.take() else { return };
        let kind = if [*FIGHTER_STATUS_KIND_SQUAT, *FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO].contains(&st) { Some(EarlyKind::Crouch) }
            else if [*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_TURN_DASH].contains(&st) { Some(EarlyKind::Dash) }
            else if st == *FIGHTER_DEMON_STATUS_KIND_DASH_BACK { Some(EarlyKind::Back) }
            else if [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_WALK].contains(&st) { Some(EarlyKind::Stand) }
            else { None };
        let held = frame.saturating_sub(cd.t_cd);
        let Some(kind) = kind else { return };

        if held >= 13 { return; }

        let after: Vec<(u64, u8)> = self.hist.iter().filter(|(f, _, _)| *f > cd.t3 && *f <= frame).map(|(f, _, d)| (*f, *d)).collect();
        let t_n = after.iter().find(|(_, d)| *d == 5).map(|(f, _)| *f);
        let dir = t_n.and_then(|tn| after.iter().find(|(f, d)| *f > tn && *d != 5 && *d != 3 && *d != 2).copied());
        let (n, d, at) = match (t_n, dir) {
            (Some(tn), Some((td, d))) => ((td - tn) as u32, d, (td - cd.t3 + 1) as u32),
            (None, Some(_)) | (None, None) => {

                match after.iter().find(|(_, d)| *d != 3 && *d != 2).copied() { Some((td, d)) => (0, d, (td - cd.t3 + 1) as u32), None => return }
            }
            (Some(_), None) => (0, 5, 0),
        };

        let kind = if kind == EarlyKind::Stand && st == *FIGHTER_STATUS_KIND_WALK && matches!(d, 3 | 6 | 9) { EarlyKind::Dash } else { kind };
        let kn = match kind { EarlyKind::Crouch => "accroupi", EarlyKind::Dash => "en dash", EarlyKind::Back => "en backdash", EarlyKind::Stand => "debout" };
        let s = format!("TON CDC {} : neutre {} f puis {} à la frame {} du crouch dash -> {} au bout de {} f | entrées : {}", kn, n, d, at,
                        status_name(st), held, self.inputs_since(cd.t3, 20));
        self.note(frame, &s);
        crate::log!("[kazuyabot] f{} labo : {}", frame, s);
        if d != 5 && at >= 2 {
            self.hints.cdc.retain(|h| h.0 != kind);
            self.hints.cdc.push((kind, n, d, at));
        }
    }

    pub fn record(&mut self, frame: u64, who: Who, inp: &MappedInputs, me: &FighterSnapshot, fl: &Flags, o: &FighterSnapshot, detail: bool) {
        if !self.on { return; }
        for s in std::mem::take(&mut self.notes) { self.note(frame, &s); }
        let fwd = if fl.cmd_lr != 0.0 { fl.cmd_lr.signum() } else if o.pos_x >= me.pos_x { 1.0 } else { -1.0 };
        let d = numpad(inp.lstick_x as i32, inp.lstick_y as i32, fwd);
        self.hist.push_back((frame, *inp, d));
        while self.hist.len() > 40 { self.hist.pop_front(); }
        self.mhist.push_back((*inp, d, crate::brain::kz::cmd::ctx_of(me), fwd));
        while self.mhist.len() > 24 { self.mhist.pop_front(); }

        let st = me.status;
        if st != self.prev_status {
            let held = frame.saturating_sub(self.status_since);
            if self.prev_status >= 0 {
                let entries = self.inputs_since(self.status_since.saturating_sub(10), 26);
                let s = format!("{} ({} f) -> {} | entrées : {}", status_name(self.prev_status), held, status_name(st), entries);
                self.note(frame, &s);
            }
            self.prev_status = st;
            self.status_since = frame;
            if is_throw(st) { self.throw = Some(ThrowTrack { start: frame, free_at: None, free_mf: 0.0, release: None, noted_next: false, a_at: None, ewgf_at: None }); }
            if who == Who::Human { self.human_cd(frame, st); self.human_macro(frame, st); }
        }
        if let Some(mut t) = self.throw {
            if t.release.is_none() && o.status != *FIGHTER_STATUS_KIND_THROWN && frame > t.start + 2 {
                t.release = Some(frame);
                let s = format!("lancer : il est relâché {} f après le début du lancer ({})", frame - t.start, status_name(o.status));
                self.note(frame, &s);
            }
            if t.free_at.is_none() && (me.can_act || !is_throw(st)) && frame > t.start + 2 {
                t.free_at = Some(frame);
                t.free_mf = me.motion_frame;
                let s = format!("lancer : Kazuya peut agir {} f après le début du lancer (frame {:.0} de l'animation, statut {})",
                                frame - t.start, me.motion_frame, status_name(st));
                self.note(frame, &s);
            }

            let prev_a = self.hist.iter().rev().nth(1).map_or(false, |(_, i, _)| i.buttons & buttons::ATTACK != 0);
            if who == Who::Human && t.a_at.is_none() && inp.buttons & buttons::ATTACK != 0 && !prev_a && frame > t.start { t.a_at = Some(frame); }
            if t.ewgf_at.is_none() && st == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F { t.ewgf_at = Some(frame); }

            if who == Who::Human && t.ewgf_at.is_some() && self.prev_opp_hs && o.percent > self.prev_opp_pct + 0.3 && o.status != *FIGHTER_STATUS_KIND_THROWN {
                if let (Some(a), Some(_)) = (t.a_at, t.ewgf_at) {
                    let faf = (a - t.start + 1) as u32;
                    if self.hints.dthrow_faf != Some(faf) {
                        self.hints.dthrow_faf = Some(faf);
                        let s = format!("TON dthrow > EWGF A TOUCHÉ : ton A à {} f du début du lancer -> le bot essaiera d'abord ce timing (FAF {})", a - t.start, faf);
                        self.note(frame, &s);
                        crate::log!("[kazuyabot] f{} labo : {}", frame, s);
                    }
                }
            }
            if let Some(free) = t.free_at {
                if !t.noted_next && !is_throw(st) && is_attack_like(st) {
                    t.noted_next = true;
                    let s = format!("après le lancer : {} part {} f après la première frame libre | entrées depuis la relâche : {}",
                                    status_name(st), frame as i64 - free as i64, self.inputs_since(t.release.unwrap_or(t.start), 30));
                    self.note(frame, &s);
                }
            }
            if frame > t.start + 140 { self.throw = None; } else { self.throw = Some(t); }
        }
        let opp_hs = o.in_hitstun();
        if o.percent > self.prev_opp_pct + 0.3 {
            let s = format!("TOUCHÉ : +{:.1} % (lui {:.0} %, {}) pendant {} (frame {:.0})", o.percent - self.prev_opp_pct, o.percent,
                            status_name(o.status), status_name(st), me.motion_frame);
            self.note(frame, &s);
        } else if self.prev_opp_hs && !opp_hs {
            let s = format!("son hitstun est fini ({})", status_name(o.status));
            self.note(frame, &s);
        }
        self.prev_opp_pct = o.percent;
        self.prev_opp_hs = opp_hs;

        let b = button_letters(inp.buttons);
        let mut entry = format!("{}{} ({:+},{:+})", d, b, inp.lstick_x, inp.lstick_y);
        if inp.rstick_x != 0 || inp.rstick_y != 0 { entry.push_str(&format!(" c({:+},{:+})", inp.rstick_x, inp.rstick_y)); }
        if inp.buttons != 0 { entry.push_str(&format!(" [{:#x}]", inp.buttons)); }
        let seen = numpad((me.stick_x * 127.0) as i32, (me.stick_y * 127.0) as i32, fwd);
        let mut state = format!("{}", status_name(st));
        let cd = if fl.step_cancel >= 0 {
            format!(" cd[k{} h{}{}{}]", fl.step_cancel, fl.step_hold, if fl.step_can { " C" } else { "" }, if fl.step_neutral { " N" } else { "" })
        } else { String::new() };
        let cmd = if me.cat4 != 0 { format!(" cmd[{}]", cat4_names(me.cat4)) } else { String::new() };
        let opp = format!("lui {} hs{:.0} {:.0}% d{:+.0},{:+.0}", status_name(o.status), o.hitstun_left.max(0.0), o.percent,
                          (o.pos_x - me.pos_x) * fwd, o.pos_y - me.pos_y);
        let key = format!("{entry}|{seen}|{state}{cd}{cmd}|{}|{}", status_name(o.status), opp_hs);
        let quiet = calm(st) && !detail && !opp_hs && key == self.prev_key;
        if quiet {
            if self.repeat == 0 { self.repeat_from = frame; }
            self.repeat += 1;
            return;
        }
        self.flush_pending_repeat();
        self.prev_key = key;
        state.push_str(&format!(" {:.0}{}", me.motion_frame, if me.can_act { "*" } else { "" }));
        let line = format!("{} {} {} | vu {}({:+.2},{:+.2}) | {}{}{} | x{:+.1} vx{:+.2} | {}",
                           frame, if who == Who::Human { 'T' } else { 'B' }, entry, seen, me.stick_x, me.stick_y, state, cd, cmd,
                           me.pos_x, me.speed_x, opp);
        self.raw(line);
        self.flush(false, frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numpad_directions() {
        assert_eq!(numpad(0, 0, 1.0), 5);
        assert_eq!(numpad(90, -90, 1.0), 3);
        assert_eq!(numpad(90, -90, -1.0), 1, "bas-avant vu de l'autre côté = bas-arrière");
        assert_eq!(numpad(0, -127, 1.0), 2);
        assert_eq!(numpad(64, 0, 1.0), 6);
        assert_eq!(numpad(-127, 10, 1.0), 4, "petit y ignoré");
        assert_eq!(numpad(120, -30, 1.0), 6, "diagonale trop plate : avant");
        assert_eq!(button_letters(buttons::ATTACK | buttons::ATTACK_RAW | buttons::GUARD), "AR");
    }
    #[test]
    fn learns_your_cdc() {

        let mut lab = Lab::new();
        lab.set_on(true, 1, "test");
        let fl = Flags { step_cancel: -1, cmd_lr: 1.0, ..Default::default() };
        let o = FighterSnapshot { status: *FIGHTER_STATUS_KIND_WAIT, pos_x: 30.0, ..Default::default() };
        let st = |s: i32| FighterSnapshot { status: s, ..Default::default() };
        let i = |x: i8, y: i8| MappedInputs { lstick_x: x, lstick_y: y, ..Default::default() };
        let seq: [(MappedInputs, i32); 10] = [
            (i(90, -90), *FIGHTER_STATUS_KIND_WAIT), (i(0, -127), *FIGHTER_STATUS_KIND_SQUAT), (i(90, -90), *FIGHTER_STATUS_KIND_SQUAT),
            (i(0, 0), *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP), (i(0, 0), *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP),
            (i(-90, -90), *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP), (i(-90, -90), *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP),
            (i(-90, -90), *FIGHTER_STATUS_KIND_SQUAT), (i(0, -127), *FIGHTER_STATUS_KIND_SQUAT_WAIT), (i(0, -127), *FIGHTER_STATUS_KIND_SQUAT_WAIT),
        ];
        for (k, (inp, s)) in seq.iter().enumerate() { lab.record(10 + k as u64, Who::Human, inp, &st(*s), &fl, &o, false); }
        println!("{:?}", lab.hints);
        assert_eq!(lab.hints.cdc.len(), 1, "{}", lab.buf);
        let (kind, n, d, at) = lab.hints.cdc[0];
        assert_eq!(kind, crate::brain::kz::EarlyKind::Crouch);
        assert_eq!((n, d, at), (2, 1, 4), "neutre 2 f puis 1 à la frame 4 du crouch dash");
    }
    #[test]
    fn records_and_groups_calm_frames() {
        let mut lab = Lab::new();
        lab.set_on(true, 1, "test");
        let me = FighterSnapshot { status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
        let o = FighterSnapshot { status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
        let fl = Flags { step_cancel: -1, ..Default::default() };
        let n = MappedInputs::default();
        for f in 2..12 { lab.record(f, Who::Human, &n, &me, &fl, &o, false); }
        let lines_before = lab.lines;
        let a = MappedInputs { buttons: buttons::ATTACK, lstick_x: 90, lstick_y: -90, ..Default::default() };
        lab.record(12, Who::Human, &a, &me, &fl, &o, false);
        assert!(lab.lines >= lines_before + 2, "la répétition puis la nouvelle frame");
        assert!(lab.buf.contains("même chose"), "{}", lab.buf);
        assert!(lab.buf.contains("3A (+90,-90)"), "{}", lab.buf);
    }
}
