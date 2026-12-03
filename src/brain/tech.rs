
use crate::brain::contact::{Contact, Surface};
use crate::game_state::FighterSnapshot;
use crate::input::BotInput;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, Debug)]
pub struct Mech { pub passive_trigger: u32, pub no_rapid: u32, pub air_escape_passive: u32 }

static PASSIVE: AtomicU32 = AtomicU32::new(11);
static NO_RAPID: AtomicU32 = AtomicU32::new(40);
static AIR_ESCAPE: AtomicU32 = AtomicU32::new(11);
static READ: AtomicU32 = AtomicU32::new(0);

pub fn mech() -> Mech {
    Mech { passive_trigger: PASSIVE.load(Ordering::Relaxed), no_rapid: NO_RAPID.load(Ordering::Relaxed), air_escape_passive: AIR_ESCAPE.load(Ordering::Relaxed) }
}

pub unsafe fn read_from_game(boma: *mut smash::app::BattleObjectModuleAccessor) {
    if READ.swap(1, Ordering::Relaxed) == 1 { return; }
    use smash::app::lua_bind::WorkModule;
    let get = |name: &str| WorkModule::get_param_int(boma, smash::hash40("common"), smash::hash40(name));
    let (p, r, a) = (get("passive_trigger_frame"), get("no_rapid_frame_value"), get("air_escape_passive_trigger_frame"));
    if (2..=60).contains(&p) { PASSIVE.store(p as u32, Ordering::Relaxed); }
    if (1..=240).contains(&r) { NO_RAPID.store(r as u32, Ordering::Relaxed); }
    if (2..=60).contains(&a) { AIR_ESCAPE.store(a as u32, Ordering::Relaxed); }
    crate::log!("[kazuyabot] paramètres du jeu : tech {} frames (lus : {}), anti-mash {} frames ({}), tech par airdodge {} frames ({})",
                mech().passive_trigger, p, mech().no_rapid, r, mech().air_escape_passive, a);
}

#[derive(Clone, Copy, Debug)]
pub struct Press {

    pub at: u64,
    pub contact_at: u64,
    pub kind: Surface,

    pub dir: f32,
    pub jump: bool,

    pub air: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {

    Press(BotInput),

    Hold(BotInput),

    Locked(u32),
}

pub fn lead(window: u32) -> i64 { (((window as i64) - 1) / 2).clamp(2, 5) }

pub fn alive(me: &FighterSnapshot, st: &Option<Press>) -> bool {
    if me.grounded && !me.in_hitlag { return false; }
    if me.in_hitstun() || me.is_tumbling() { return true; }
    st.map_or(false, |p| p.air) && me.status == *smash::lib::lua_const::FIGHTER_STATUS_KIND_ESCAPE_AIR
}

pub fn decide(me: &FighterSnapshot, ct: Option<Contact>, frame: u64, lat: u32, m: Mech, st: &mut Option<Press>,
              option: usize, to_center: f32, offstage: bool) -> Option<Act> {

    if !alive(me, st) { *st = None; return None; }

    if let Some(p) = *st {
        if frame > p.contact_at + 3 { *st = None; }
        else {
            let late = frame + lat as u64 + 1 >= p.contact_at;
            let stick = if p.air && !late { BotInput::neutral() } else { BotInput::stick(p.dir, if p.jump { 1.0 } else { 0.0 }) };
            if frame <= p.at + 1 { return Some(Act::Press(BotInput { shield: true, jump: p.jump, ..stick })); }
            return Some(Act::Hold(stick));
        }
    }
    let ct = ct?;
    let k = ct.at as i64 - frame as i64;
    if k < 1 { return None; }

    let kf = (k - me.hitlag_left as i64).max(0);

    let stun_at_contact = me.in_hitstun() && me.hitstun_left >= kf as f32;
    if ct.kind != Surface::Floor && !stun_at_contact { return None; }

    if ct.kind == Surface::Floor && !me.is_tumbling() { return None; }
    if ct.kind == Surface::Floor && option == 3 { return None; }

    let air = !stun_at_contact || (me.escape_lock >= 0 && me.escape_lock as i64 <= kf);
    let window = if air { m.air_escape_passive } else { m.passive_trigger };
    let gap = k - lat as i64;
    if gap > lead(window) || gap < 1 { return None; }

    if !air {
        let since = me.guard_trig as i64 + lat as i64;

        if me.guard_trig as i64 + k < window as i64 && me.guard_trig_prev >= m.no_rapid as i32 { return None; }
        if since < m.no_rapid as i64 { return Some(Act::Locked(since as u32)); }
    }
    let (dir, jump) = match ct.kind {
        Surface::Floor => (match option { 1 => to_center, 2 => -to_center, _ => 0.0 }, false),

        Surface::Wall => (0.0, offstage),
        Surface::Ceil => (0.0, false),
    };
    *st = Some(Press { at: frame, contact_at: ct.at, kind: ct.kind, dir, jump, air });
    let late = frame + lat as u64 + 1 >= ct.at;
    let stick = if air && !late { BotInput::neutral() } else { BotInput::stick(dir, if jump { 1.0 } else { 0.0 }) };
    Some(Act::Press(BotInput { shield: true, jump, ..stick }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use smash::lib::lua_const::*;

    fn tumbling(hitstun: f32) -> FighterSnapshot {
        FighterSnapshot { status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, hitstun_left: hitstun, grounded: false, valid: true,
                          guard_trig: 255, guard_trig_prev: 255, escape_lock: -1, ..Default::default() }
    }
    fn floor(at: u64) -> Contact { Contact { at, kind: Surface::Floor, x: 0.0, y: 0.0, nx: 0.0 } }
    fn wall(at: u64) -> Contact { Contact { at, kind: Surface::Wall, x: -60.0, y: -10.0, nx: -1.0 } }
    const M: Mech = Mech { passive_trigger: 11, no_rapid: 40, air_escape_passive: 11 };

    #[test]
    fn presses_once_five_frames_before_contact() {
        let me = tumbling(30.0);
        let mut st = None;

        for f in 100..114 { assert_eq!(decide(&me, Some(floor(120)), f, 1, M, &mut st, 0, 1.0, false), None, "trop tôt à {}", f); }
        match decide(&me, Some(floor(120)), 114, 1, M, &mut st, 0, 1.0, false) { Some(Act::Press(i)) => assert!(i.shield), x => panic!("{:?}", x) }

        assert!(matches!(decide(&me, Some(floor(120)), 115, 1, M, &mut st, 0, 1.0, false), Some(Act::Press(_))));
        for f in 116..=121 {
            match decide(&me, Some(floor(120)), f, 1, M, &mut st, 0, 1.0, false) { Some(Act::Hold(i)) => assert!(!i.shield), x => panic!("{} {:?}", f, x) }
        }
    }

    #[test]
    fn tech_roll_holds_the_stick_at_contact() {
        let me = tumbling(30.0);
        let mut st = None;
        decide(&me, Some(floor(120)), 114, 1, M, &mut st, 1, -1.0, false);
        match decide(&me, Some(floor(120)), 118, 1, M, &mut st, 1, -1.0, false) { Some(Act::Hold(i)) => assert!(i.stick_x < -100), x => panic!("{:?}", x) }
    }

    #[test]
    fn a_recent_shield_press_locks_the_tech() {

        let mut me = tumbling(30.0);
        me.guard_trig = 10;
        me.guard_trig_prev = 255;
        let mut st = None;

        assert_eq!(decide(&me, Some(floor(120)), 114, 1, M, &mut st, 0, 1.0, false), Some(Act::Locked(11)));

        me.guard_trig = 2;
        assert_eq!(decide(&me, Some(floor(120)), 114, 1, M, &mut st, 0, 1.0, false), None);
    }

    #[test]
    fn wall_needs_hitstun_and_wall_jumps_offstage() {
        let mut st = None;

        let me = tumbling(3.0);
        assert_eq!(decide(&me, Some(wall(120)), 114, 1, M, &mut st, 0, 1.0, true), None);

        let me = tumbling(30.0);
        match decide(&me, Some(wall(120)), 114, 1, M, &mut st, 3, 1.0, true) {
            Some(Act::Press(i)) => { assert!(i.shield && i.jump && i.stick_y > 100); }
            x => panic!("{:?}", x),
        }
    }

    #[test]
    fn tumble_without_hitstun_presses_with_a_neutral_stick() {

        let me = FighterSnapshot { status: *FIGHTER_STATUS_KIND_DAMAGE_FALL, grounded: false, valid: true, guard_trig: 3, guard_trig_prev: 3, escape_lock: -1, ..Default::default() };
        let mut st = None;
        match decide(&me, Some(floor(120)), 114, 1, M, &mut st, 1, 1.0, false) {
            Some(Act::Press(i)) => { assert!(i.shield); assert_eq!(i.stick_x, 0); }
            x => panic!("{:?}", x),
        }
        match decide(&me, Some(floor(120)), 117, 1, M, &mut st, 1, 1.0, false) { Some(Act::Hold(i)) => assert_eq!(i.stick_x, 0), x => panic!("{:?}", x) }
        match decide(&me, Some(floor(120)), 118, 1, M, &mut st, 1, 1.0, false) { Some(Act::Hold(i)) => assert!(i.stick_x > 100), x => panic!("{:?}", x) }
    }

    #[test]
    fn v374_the_roll_direction_is_still_sent_once_the_airdodge_is_out() {

        let tumble = FighterSnapshot { status: *FIGHTER_STATUS_KIND_DAMAGE_FALL, grounded: false, valid: true, guard_trig: 3, guard_trig_prev: 3, escape_lock: -1, ..Default::default() };
        let dodge = FighterSnapshot { status: *FIGHTER_STATUS_KIND_ESCAPE_AIR, grounded: false, valid: true, guard_trig: 1, guard_trig_prev: 3, escape_lock: -1, ..Default::default() };
        let mut st = None;
        assert!(matches!(decide(&tumble, Some(floor(120)), 114, 1, M, &mut st, 1, 1.0, false), Some(Act::Press(_))));
        match decide(&dodge, Some(floor(120)), 116, 1, M, &mut st, 1, 1.0, false) { Some(Act::Hold(i)) => assert_eq!(i.stick_x, 0, "airdodge neutre"), x => panic!("{:?}", x) }
        for f in 118..=120 {
            match decide(&dodge, Some(floor(120)), f, 1, M, &mut st, 1, 1.0, false) { Some(Act::Hold(i)) => assert!(i.stick_x > 100, "direction du roll tenue à {}", f), x => panic!("{} {:?}", f, x) }
        }

        let mut none = None;
        assert_eq!(decide(&dodge, Some(floor(120)), 116, 1, M, &mut none, 1, 1.0, false), None);

        let landed = FighterSnapshot { status: *FIGHTER_STATUS_KIND_PASSIVE_FB, grounded: true, valid: true, ..Default::default() };
        assert_eq!(decide(&landed, None, 121, 1, M, &mut st, 1, 1.0, false), None);
        assert!(st.is_none());
    }

    #[test]
    fn lead_fits_the_window() {
        assert_eq!(lead(11), 5);
        assert_eq!(lead(7), 3);
        assert_eq!(lead(3), 2);
    }
}
