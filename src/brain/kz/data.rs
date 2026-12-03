
use crate::brain::moves::Rect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KHit {
    pub damage: f32,
    pub angle: f32,
    pub bkb: f32,
    pub kbg: f32,

    pub fkb: f32,

    pub extra: u32,

    pub hs_mul: f32,
}

const fn h(damage: f32, angle: f32, bkb: f32, kbg: f32, fkb: f32, extra: u32) -> KHit { KHit { damage, angle, bkb, kbg, fkb, extra, hs_mul: 1.0 } }
const fn r(x0: f32, x1: f32, y0: f32, y1: f32) -> Rect { Rect { x0, x1, y0, y1 } }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum K {
    Jab1, Ftilt, DFtilt1, Dtilt, DBtilt, Btilt, UBtilt, Utilt1, UFtilt1,
    CrouchJab, Tombstone, Csk, Dgf,
    DashAttack, Lsk,
    Fsmash, Usmash, Dsmash,
    Nair, Fair, Bair, Uair, Dair,
    Ewgf, Wgf, Du, SpinDemon,
    Blaster, DevilFist, Wings, HeavensDoor,

    WingsAir,
    Grab,

    RageDrive,

    Jab12, FlashPunch, DFtilt12, Utilt12, UFtiltFull,

    Gates,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {

    Jab,

    Tilt(i8, i8),

    Smash(i8, i8),

    Aerial(i8, i8),

    Crouch(i8, i8),

    Uncrouch,

    DashA,

    DoubleDash,

    Cmd,

    Special(i8, i8),

    Grab,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Ground, Air, Grab }

#[derive(Clone, Copy, Debug)]
pub struct KMove {
    pub id: K,
    pub name: &'static str,
    pub kind: Kind,
    pub how: How,

    pub lead: u32,
    pub startup: u32,
    pub active_end: u32,
    pub faf: u32,
    pub landing_lag: u32,

    pub hit_g: KHit,
    pub hit_a: KHit,
    pub reach: Rect,

    pub dx: f32,

    pub crumple: bool,

    pub intangible: (u32, u32),

    pub armor: (u32, u32),

    pub on_shield: i32,
}

pub const NONE: KHit = h(0.0, 0.0, 0.0, 0.0, 0.0, 0);

pub const T: i8 = 54;

pub const TD: i8 = 40;

pub const MOVES: &[KMove] = &[

    KMove { id: K::Jab1, name: "jab", kind: Kind::Ground, how: How::Jab, lead: 0, startup: 6, active_end: 7, faf: 22, landing_lag: 0,
        hit_g: h(3.0, 361.0, 30.0, 10.0, 0.0, 8), hit_a: h(3.0, 33.0, 35.0, 15.0, 0.0, 8),
        reach: r(0.0, 12.0, 7.0, 17.0), dx: 1.5, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -11 },

    KMove { id: K::Ftilt, name: "ftilt", kind: Kind::Ground, how: How::Tilt(T, 0), lead: 0, startup: 12, active_end: 16, faf: 40, landing_lag: 0,
        hit_g: h(14.5, 20.0, 37.0, 71.0, 0.0, 0), hit_a: h(14.5, 20.0, 37.0, 71.0, 0.0, 0),
        reach: r(3.0, 16.0, 4.0, 13.0), dx: 2.0, crumple: false, intangible: (12, 16), armor: (0, 0), on_shield: -17 },

    KMove { id: K::DFtilt1, name: "dftilt", kind: Kind::Ground, how: How::Tilt(TD, -TD), lead: 0, startup: 10, active_end: 11, faf: 36, landing_lag: 0,
        hit_g: h(7.0, 90.0, 0.0, 120.0, 61.0, 4), hit_a: h(7.0, 70.0, 0.0, 120.0, 21.0, 8),
        reach: r(0.0, 15.0, 0.0, 21.0), dx: 2.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -19 },

    KMove { id: K::Dtilt, name: "dtilt", kind: Kind::Ground, how: How::Tilt(0, -T), lead: 0, startup: 16, active_end: 18, faf: 45, landing_lag: 0,
        hit_g: h(15.0, 85.0, 85.0, 15.0, 0.0, 17), hit_a: h(15.0, 85.0, 85.0, 15.0, 0.0, 17),
        reach: r(2.0, 15.0, 1.0, 12.0), dx: 1.0, crumple: false, intangible: (13, 15), armor: (0, 0), on_shield: -15 },

    KMove { id: K::DBtilt, name: "dbtilt", kind: Kind::Ground, how: How::Tilt(-TD, -TD), lead: 0, startup: 13, active_end: 15, faf: 39, landing_lag: 0,
        hit_g: h(9.0, 0.0, 35.0, 2.0, 0.0, 0), hit_a: h(9.0, 0.0, 35.0, 2.0, 0.0, 0),
        reach: r(0.0, 12.5, 0.0, 12.5), dx: 1.0, crumple: false, intangible: (13, 15), armor: (0, 0), on_shield: -12 },

    KMove { id: K::Btilt, name: "btilt", kind: Kind::Ground, how: How::Tilt(-T, 0), lead: 0, startup: 11, active_end: 13, faf: 34, landing_lag: 0,
        hit_g: h(15.0, 46.0, 55.0, 69.0, 0.0, 0), hit_a: h(15.0, 46.0, 55.0, 69.0, 0.0, 0),
        reach: r(0.0, 15.5, 5.0, 19.0), dx: 0.0, crumple: false, intangible: (7, 13), armor: (0, 0), on_shield: -9 },

    KMove { id: K::UBtilt, name: "ubtilt", kind: Kind::Ground, how: How::Tilt(-TD, TD), lead: 0, startup: 14, active_end: 17, faf: 39, landing_lag: 0,
        hit_g: h(13.5, 48.0, 72.0, 65.0, 0.0, 0), hit_a: h(13.5, 48.0, 72.0, 65.0, 0.0, 0),
        reach: r(0.0, 14.5, 0.0, 18.0), dx: -3.0, crumple: false, intangible: (7, 17), armor: (0, 0), on_shield: -13 },

    KMove { id: K::Utilt1, name: "utilt", kind: Kind::Ground, how: How::Tilt(0, T), lead: 0, startup: 9, active_end: 10, faf: 29, landing_lag: 0,
        hit_g: h(6.0, 88.0, 71.0, 5.0, 0.0, 1), hit_a: h(6.0, 70.0, 46.0, 5.0, 0.0, 3),
        reach: r(0.0, 13.0, 8.0, 20.5), dx: 1.0, crumple: false, intangible: (4, 10), armor: (0, 0), on_shield: -14 },

    KMove { id: K::UFtilt1, name: "uftilt", kind: Kind::Ground, how: How::Tilt(TD, TD), lead: 0, startup: 14, active_end: 16, faf: 42, landing_lag: 0,
        hit_g: h(6.0, 0.0, 0.0, 50.0, 60.0, 10), hit_a: h(6.0, 10.0, 0.0, 40.0, 100.0, 10),
        reach: r(-2.0, 14.5, 7.0, 16.0), dx: 1.0, crumple: false, intangible: (4, 16), armor: (0, 0), on_shield: -22 },

    KMove { id: K::CrouchJab, name: "crouch jab", kind: Kind::Ground, how: How::Crouch(0, -127), lead: 7, startup: 7, active_end: 8, faf: 26, landing_lag: 0,
        hit_g: h(5.0, 77.0, 40.0, 12.0, 0.0, 16), hit_a: h(5.0, 77.0, 40.0, 12.0, 0.0, 16),
        reach: r(2.0, 15.4, 0.0, 12.4), dx: 0.0, crumple: false, intangible: (6, 8), armor: (0, 0), on_shield: -13 },

    KMove { id: K::Tombstone, name: "tombstone", kind: Kind::Ground, how: How::Crouch(90, -90), lead: 7, startup: 14, active_end: 16, faf: 50, landing_lag: 0,
        hit_g: h(16.5, 48.0, 70.0, 64.0, 0.0, 11), hit_a: h(16.5, 48.0, 70.0, 64.0, 0.0, 11),
        reach: r(-3.5, 14.0, 0.0, 14.5), dx: 3.0, crumple: false, intangible: (5, 14), armor: (0, 0), on_shield: -20 },

    KMove { id: K::Csk, name: "crouch spin kick", kind: Kind::Ground, how: How::Crouch(-90, -90), lead: 7, startup: 11, active_end: 16, faf: 35, landing_lag: 0,
        hit_g: h(11.0, 55.0, 78.0, 10.0, 0.0, 9), hit_a: h(11.0, 55.0, 78.0, 10.0, 0.0, 9),
        reach: r(0.0, 17.0, 1.0, 9.0), dx: 0.0, crumple: false, intangible: (11, 16), armor: (0, 0), on_shield: -9 },

    KMove { id: K::Dgf, name: "demon god fist", kind: Kind::Ground, how: How::Uncrouch, lead: 8, startup: 13, active_end: 14, faf: 40, landing_lag: 0,
        hit_g: h(12.0, 361.0, 60.0, 50.0, 0.0, 0), hit_a: h(12.0, 361.0, 40.0, 60.0, 0.0, 0),
        reach: r(0.0, 13.0, 6.0, 14.0), dx: 2.0, crumple: true, intangible: (0, 0), armor: (0, 0), on_shield: -16 },

    KMove { id: K::DashAttack, name: "dash attack", kind: Kind::Ground, how: How::DashA, lead: 0, startup: 15, active_end: 16, faf: 47, landing_lag: 0,
        hit_g: h(16.0, 44.0, 65.0, 62.0, 0.0, 0), hit_a: h(16.0, 44.0, 65.0, 62.0, 0.0, 0),
        reach: r(-1.0, 13.0, 0.0, 14.5), dx: 9.0, crumple: false, intangible: (4, 7), armor: (0, 0), on_shield: -19 },

    KMove { id: K::Lsk, name: "left splits kick", kind: Kind::Ground, how: How::DoubleDash, lead: 4, startup: 13, active_end: 15, faf: 40, landing_lag: 0,
        hit_g: h(18.0, 84.0, 78.0, 40.0, 0.0, 10), hit_a: h(18.0, 84.0, 78.0, 40.0, 0.0, 10),
        reach: r(-1.7, 14.3, 3.5, 15.3), dx: 8.0, crumple: false, intangible: (7, 15), armor: (0, 0), on_shield: -10 },

    KMove { id: K::Fsmash, name: "fsmash", kind: Kind::Ground, how: How::Smash(127, 0), lead: 0, startup: 25, active_end: 26, faf: 67, landing_lag: 0,
        hit_g: h(26.0, 361.0, 50.0, 73.0, 0.0, 0), hit_a: h(26.0, 361.0, 50.0, 73.0, 0.0, 0),
        reach: r(1.0, 15.0, 4.0, 17.0), dx: 6.0, crumple: false, intangible: (0, 0), armor: (7, 24), on_shield: -13 },
    KMove { id: K::Usmash, name: "usmash", kind: Kind::Ground, how: How::Smash(0, 127), lead: 0, startup: 12, active_end: 16, faf: 47, landing_lag: 0,
        hit_g: h(19.0, 90.0, 65.0, 62.0, 0.0, 0), hit_a: h(19.0, 90.0, 65.0, 62.0, 0.0, 0),
        reach: r(-2.0, 12.0, 3.0, 24.0), dx: 1.0, crumple: false, intangible: (12, 17), armor: (7, 11), on_shield: -22 },

    KMove { id: K::Dsmash, name: "dsmash", kind: Kind::Ground, how: How::Smash(0, -127), lead: 0, startup: 17, active_end: 19, faf: 46, landing_lag: 0,
        hit_g: h(17.0, 277.0, 100.0, 10.0, 0.0, 5), hit_a: h(17.0, 277.0, 20.0, 80.0, 0.0, 5),
        reach: r(4.0, 15.5, -1.5, 12.0), dx: 0.0, crumple: false, intangible: (17, 19), armor: (0, 0), on_shield: -16 },

    KMove { id: K::Nair, name: "nair", kind: Kind::Air, how: How::Aerial(0, 0), lead: 0, startup: 8, active_end: 16, faf: 28, landing_lag: 7,
        hit_g: h(11.0, 285.0, 70.0, 70.0, 0.0, 0), hit_a: h(9.0, 65.0, 40.0, 85.0, 0.0, 0),
        reach: r(3.0, 14.0, 1.5, 12.0), dx: 0.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -3 },
    KMove { id: K::Fair, name: "fair", kind: Kind::Air, how: How::Aerial(127, 0), lead: 0, startup: 8, active_end: 14, faf: 30, landing_lag: 10,
        hit_g: h(13.0, 45.0, 42.0, 64.0, 0.0, 0), hit_a: h(13.0, 45.0, 42.0, 64.0, 0.0, 0),
        reach: r(-3.0, 16.0, 2.0, 11.5), dx: 0.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -5 },
    KMove { id: K::Bair, name: "bair", kind: Kind::Air, how: How::Aerial(-127, 0), lead: 0, startup: 11, active_end: 18, faf: 45, landing_lag: 10,
        hit_g: h(16.0, 40.0, 40.0, 74.0, 0.0, 0), hit_a: h(16.0, 40.0, 40.0, 74.0, 0.0, 0),
        reach: r(-15.0, 2.0, 6.0, 16.0), dx: 0.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -4 },
    KMove { id: K::Uair, name: "uair", kind: Kind::Air, how: How::Aerial(0, 127), lead: 0, startup: 4, active_end: 9, faf: 33, landing_lag: 8,
        hit_g: h(12.0, 77.0, 65.0, 73.0, 0.0, 0), hit_a: h(12.0, 77.0, 50.0, 73.0, 0.0, 0),
        reach: r(-3.0, 14.0, 2.0, 26.0), dx: 0.0, crumple: false, intangible: (4, 9), armor: (0, 0), on_shield: -3 },
    KMove { id: K::Dair, name: "dair", kind: Kind::Air, how: How::Aerial(0, -127), lead: 0, startup: 19, active_end: 39, faf: 57, landing_lag: 35,
        hit_g: h(15.0, 48.0, 70.0, 60.0, 0.0, 0), hit_a: h(15.0, 48.0, 70.0, 60.0, 0.0, 0),
        reach: r(-6.0, 7.0, -10.0, 5.0), dx: 0.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -30 },

    KMove { id: K::Ewgf, name: "EWGF", kind: Kind::Ground, how: How::Cmd, lead: 2, startup: 8, active_end: 11, faf: 35, landing_lag: 0,
        hit_g: h(14.5, 88.0, 102.0, 5.0, 0.0, 19), hit_a: h(14.0, 81.0, 92.0, 5.0, 0.0, 14),
        reach: r(0.0, 11.0, 6.0, 24.0), dx: 5.0, crumple: false, intangible: (1, 8), armor: (0, 0), on_shield: 2 },
    KMove { id: K::Wgf, name: "WGF", kind: Kind::Ground, how: How::Cmd, lead: 3, startup: 8, active_end: 11, faf: 35, landing_lag: 0,
        hit_g: h(13.5, 88.0, 102.0, 5.0, 0.0, 15), hit_a: h(13.0, 73.0, 90.0, 5.0, 0.0, 13),
        reach: r(0.0, 11.0, 6.0, 24.0), dx: 6.0, crumple: false, intangible: (1, 11), armor: (0, 0), on_shield: -13 },

    KMove { id: K::Du, name: "dragon uppercut", kind: Kind::Ground, how: How::Cmd, lead: 2, startup: 20, active_end: 25, faf: 47, landing_lag: 0,
        hit_g: h(22.0, 60.0, 80.0, 65.0, 0.0, 0), hit_a: h(22.0, 60.0, 80.0, 65.0, 0.0, 0),
        reach: r(-2.8, 12.2, 0.0, 30.0), dx: 4.0, crumple: false, intangible: (1, 19), armor: (0, 0), on_shield: -22 },

    KMove { id: K::SpinDemon, name: "spinning demon", kind: Kind::Ground, how: How::Cmd, lead: 2, startup: 10, active_end: 36, faf: 66, landing_lag: 0,
        hit_g: h(14.5, 44.0, 75.0, 65.0, 0.0, 0), hit_a: h(14.5, 44.0, 75.0, 65.0, 0.0, 0),
        reach: r(-1.0, 16.0, 1.0, 18.0), dx: 4.0, crumple: false, intangible: (4, 9), armor: (0, 0), on_shield: -19 },

    KMove { id: K::Blaster, name: "devil blaster", kind: Kind::Ground, how: How::Special(0, 0), lead: 0, startup: 27, active_end: 43, faf: 82, landing_lag: 0,
        hit_g: h(11.0, 45.0, 60.0, 50.0, 0.0, 0), hit_a: h(11.0, 45.0, 60.0, 50.0, 0.0, 0),
        reach: r(10.0, 70.0, 10.0, 20.0), dx: 0.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -31 },

    KMove { id: K::DevilFist, name: "devil fist", kind: Kind::Ground, how: How::Special(127, 0), lead: 0, startup: 16, active_end: 22, faf: 66, landing_lag: 0,
        hit_g: h(11.0, 60.0, 80.0, 50.0, 0.0, 0), hit_a: h(11.0, 60.0, 80.0, 50.0, 0.0, 0),
        reach: r(-1.0, 14.0, 4.0, 12.0), dx: 14.0, crumple: true, intangible: (6, 9), armor: (0, 0), on_shield: -32 },

    KMove { id: K::Wings, name: "devil wings", kind: Kind::Ground, how: How::Special(0, 127), lead: 0, startup: 12, active_end: 17, faf: 66, landing_lag: 24,
        hit_g: h(18.0, 76.0, 85.0, 53.0, 0.0, 0), hit_a: h(18.0, 76.0, 85.0, 53.0, 0.0, 0),
        reach: r(-8.5, 12.0, 0.0, 30.0), dx: 2.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -38 },

    KMove { id: K::WingsAir, name: "devil wings (air)", kind: Kind::Air, how: How::Special(0, 127), lead: 0, startup: 12, active_end: 17, faf: 66, landing_lag: 24,
        hit_g: h(18.0, 76.0, 80.0, 53.0, 0.0, 0), hit_a: h(18.0, 76.0, 80.0, 53.0, 0.0, 0),
        reach: r(-8.5, 12.0, 0.0, 30.0), dx: 0.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -38 },

    KMove { id: K::HeavensDoor, name: "heaven's door", kind: Kind::Grab, how: How::Special(0, -127), lead: 0, startup: 14, active_end: 15, faf: 49, landing_lag: 0,
        hit_g: h(17.0, 60.0, 80.0, 60.0, 0.0, 0), hit_a: h(17.0, 60.0, 80.0, 60.0, 0.0, 0),
        reach: r(0.0, 12.0, 0.0, 22.0), dx: 3.0, crumple: false, intangible: (0, 0), armor: (5, 13), on_shield: 0 },

    KMove { id: K::RageDrive, name: "rage drive", kind: Kind::Grab, how: How::Cmd, lead: 4, startup: 15, active_end: 18, faf: 59, landing_lag: 0,
        hit_g: RAGE_DRIVE, hit_a: RAGE_DRIVE,
        reach: r(0.0, 16.0, 0.0, 26.0), dx: 5.0, crumple: false, intangible: (0, 0), armor: (5, 20), on_shield: 0 },

    KMove { id: K::Jab12, name: "jab 1-2", kind: Kind::Ground, how: How::Jab, lead: 0, startup: 6, active_end: 7, faf: 34, landing_lag: 0,
        hit_g: h(3.0, 361.0, 30.0, 10.0, 0.0, 11), hit_a: h(3.0, 30.0, 30.0, 15.0, 0.0, 0),
        reach: r(0.0, 12.0, 7.0, 17.0), dx: 2.5, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -15 },

    KMove { id: K::FlashPunch, name: "flash punch combo", kind: Kind::Ground, how: How::Jab, lead: 0, startup: 6, active_end: 7, faf: 58, landing_lag: 0,
        hit_g: h(9.0, 43.0, 76.0, 70.0, 0.0, 0), hit_a: h(9.0, 43.0, 76.0, 70.0, 0.0, 0),
        reach: r(0.0, 12.0, 7.0, 17.0), dx: 3.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -20 },

    KMove { id: K::DFtilt12, name: "dftilt 1-2", kind: Kind::Ground, how: How::Tilt(TD, -TD), lead: 0, startup: 10, active_end: 11, faf: 54, landing_lag: 0,
        hit_g: h(10.5, 50.0, 78.0, 67.0, 0.0, 0), hit_a: h(10.5, 50.0, 78.0, 67.0, 0.0, 0),
        reach: r(0.0, 15.0, 0.0, 21.0), dx: 3.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: -14 },

    KMove { id: K::Utilt12, name: "utilt 1-2", kind: Kind::Ground, how: How::Tilt(0, T), lead: 0, startup: 9, active_end: 10, faf: 52, landing_lag: 0,
        hit_g: h(10.0, 81.0, 81.0, 68.0, 0.0, 0), hit_a: h(10.0, 81.0, 81.0, 68.0, 0.0, 0),
        reach: r(0.0, 13.0, 8.0, 20.5), dx: 1.5, crumple: false, intangible: (4, 10), armor: (0, 0), on_shield: -18 },

    KMove { id: K::UFtiltFull, name: "uftilt complet", kind: Kind::Ground, how: How::Tilt(TD, TD), lead: 0, startup: 14, active_end: 16, faf: 100, landing_lag: 0,
        hit_g: h(10.5, 53.0, 83.0, 86.0, 0.0, 0), hit_a: h(10.5, 53.0, 83.0, 86.0, 0.0, 0),
        reach: r(-2.0, 14.5, 7.0, 16.0), dx: 3.0, crumple: false, intangible: (4, 16), armor: (0, 0), on_shield: -23 },

    KMove { id: K::Gates, name: "gates of hell", kind: Kind::Grab, how: How::Cmd, lead: 2, startup: 7, active_end: 8, faf: 36, landing_lag: 0,
        hit_g: GATES_THROW, hit_a: GATES_THROW,
        reach: r(1.0, 15.0, 3.0, 11.0), dx: 0.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: 0 },

    KMove { id: K::Grab, name: "grab", kind: Kind::Grab, how: How::Grab, lead: 0, startup: 7, active_end: 8, faf: 39, landing_lag: 0,
        hit_g: NONE, hit_a: NONE,
        reach: r(3.0, 15.0, 5.0, 13.0), dx: 0.0, crumple: false, intangible: (0, 0), armor: (0, 0), on_shield: 0 },
];

pub fn get(id: K) -> &'static KMove { MOVES.iter().find(|m| m.id == id).unwrap() }

pub const HD_ARMOR_DAMAGE: f32 = 10.0;

pub const DASH_GRAB: (u32, u32) = (9, 43);
pub const PIVOT_GRAB: (u32, u32) = (10, 43);

pub fn sweet(id: K) -> Option<(Rect, KHit, u32)> {
    match id {
        K::Nair => Some((r(6.45, 12.05, 3.2, 8.8), h(11.0, 300.0, 7.0, 80.0, 0.0, 0), 2)),
        _ => None,
    }
}

pub fn paralyze(id: K) -> Option<f32> { if id == K::Ewgf { Some(0.3) } else { None } }

pub fn late(id: K, k: u32) -> Option<KHit> {
    match id {
        K::Nair if k >= 2 => Some(h(6.0, 65.0, 30.0, 85.0, 0.0, 0)),
        K::Wings | K::WingsAir if k >= 6 => Some(h(10.0, 63.0, 60.0, 85.0, 0.0, 0)),
        K::Wings | K::WingsAir if k >= 3 => Some(h(13.0, 71.0, 75.0, 65.0, 0.0, 0)),
        K::Wings | K::WingsAir if k >= 1 => Some(h(16.0, 76.0, if id == K::Wings { 85.0 } else { 80.0 }, 53.0, 0.0, 0)),
        _ => None,
    }
}

pub fn pref(id: K) -> f32 {
    match id {

        K::Ewgf => 1.35,
        K::DFtilt1 | K::Utilt1 => 1.1,
        K::CrouchJab | K::Dgf => 1.05,
        K::Wings | K::WingsAir => 0.5,
        K::DevilFist => 0.7,
        K::Blaster => 0.6,
        K::SpinDemon => 0.5,
        K::Fsmash | K::Dsmash => 0.8,

        K::UFtiltFull => 0.85,
        K::FlashPunch | K::Gates => 0.9,
        K::Dair => 0.6,
        _ => 1.0,
    }
}

pub fn hurtbox(fiche: &str) -> (f32, f32) {
    match fiche {
        "pichu" | "pikachu" | "kirby" | "purin" | "olimar" | "squirtle" | "metaknight" | "gamewatch" => (6.0, 9.0),
        "villager" | "isabelle" | "ness" | "lucas" | "younglink" | "toonlink" | "inkling" | "diddy" | "pacman"
        | "ivysaur" | "minmin" | "steve" | "duckhunt" | "wiifit" | "megaman" | "sonic" | "fox" | "falco" | "wolf"
        | "bowserjr" | "mariod" | "mario" | "luigi" | "yoshi" | "rob" | "lucario" | "greninja" | "pit" | "pitb"
        | "sheik" | "szerosuit" | "joker" | "miibrawler" | "miigunner" | "pyra" | "mythra" | "sora" | "littlemac" => (8.0, 13.0),
        "bowser" | "krool" | "donkey" | "ganon" | "dedede" | "charizard" | "ridley" | "incineroar" | "plant" | "kazuya" | "banjo" => (12.0, 20.0),
        _ => (9.0, 15.0),
    }
}

pub mod cd {
    pub const UPPER_XLU: (u32, u32) = (1, 12);
    pub const FULL_XLU: (u32, u32) = (2, 4);
    pub const LEN: u32 = 19;

    pub const END: u32 = 20;

    pub const FREE_DEFAULT: u32 = 14;

    pub const CHAIN_DEFAULT: u32 = 16;

    pub const EARLY_DEFAULT: u32 = 2;

    pub fn default_disp(f: u32) -> f32 {
        match f {
            0 | 1 => 0.0, 2 => 1.77, 3..=4 => 1.18, 5..=9 => 1.27, 10 => 1.17, 11 => 1.05, 12 => 0.92, 13 => 0.73,
            14 => 0.51, 15 => 0.25, 16 => 0.03, _ => 0.0,
        }
    }
}

pub const LSK_REFLECT: (u32, u32) = (7, 17);
pub const LSK_REFLECT_ZONE: Rect = r(-3.0, 15.0, 0.0, 22.0);

pub mod stats {
    pub const WEIGHT: f32 = 113.0;
    pub const GRAVITY: f32 = 0.108;
    pub const FALL_SPEED: f32 = 1.7;
    pub const FAST_FALL: f32 = 2.72;

    pub const WALK_PROFILE: [f32; 11] = [0.05, 0.11, 0.17, 0.21, 0.24, 0.27, 0.29, 0.31, 0.33, 0.34, 0.35];
    pub const WALK_MAX: f32 = 0.35;

    pub fn walk_next(v: f32) -> f32 {
        WALK_PROFILE.iter().copied().find(|p| *p > v + 0.005).unwrap_or(WALK_MAX)
    }

    pub const FULL_HOP_RISE: [f32; 15] = [3.0, 2.8, 2.3, 1.9, 1.3, 1.1, 1.0, 0.95, 0.9, 0.8, 0.7, 0.45, 0.25, 0.2, 0.1];

    pub const AERIAL_LIFT: [f32; 5] = [0.0, 1.0, 2.5, 3.5, 4.0];

    pub const FULL_HOP_APEX: f32 = 17.75;

    pub const SHORT_HOP_APEX: f32 = 12.1;

    pub const TRACTION: f32 = 0.115;
    pub const INITIAL_DASH: f32 = 1.58;
    pub const RUN: f32 = 1.55;

    pub const DASH_FRAMES: u32 = 11;
    pub const AIR_SPEED: f32 = 0.89;

    pub const AIR_ACCEL: f32 = 0.04;

    pub const JUMP_SQUAT: u32 = 7;

    pub const SHORT_HOP_VY: f32 = 1.67;
    pub const FULL_HOP_VY: f32 = 1.97;
    pub const DOUBLE_JUMP_VY: f32 = 3.25;

    pub const DJ_DELAY: u32 = 11;
    pub const DJC_DELAY: u32 = 6;
    pub const DJC_HEIGHT: f32 = 20.0;

    pub const SHIELD_DROP: u32 = 11;
    pub const SHIELD_GRAB: u32 = 11;

    pub const LANDING_LAG: u32 = 4;

    pub const NAIR_LANDING: u32 = 7;

    pub const RAGE_DAMAGE: f32 = 1.1;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KThrow { F, B, U, D }
pub const THROWS: [KThrow; 4] = [KThrow::D, KThrow::F, KThrow::B, KThrow::U];

#[derive(Clone, Copy, Debug)]
pub struct ThrowData {
    pub pre: f32,
    pub hit: KHit,
    pub release: u32,
    pub faf: u32,
    pub stick: (f32, f32),
    pub name: &'static str,
    pub at: (f32, f32),
    pub grounded: bool,
}

pub fn throw(t: KThrow) -> ThrowData {
    match t {

        KThrow::D => ThrowData { pre: 7.0, hit: h(1.0, 72.0, 53.0, 100.0, 0.0, 0), release: 35, faf: 54, stick: (0.0, -1.0), name: "dthrow",
                                 at: (8.0, 0.0), grounded: true },

        KThrow::F => ThrowData { pre: 10.0, hit: h(2.0, 40.0, 70.0, 125.0, 0.0, 0), release: 42, faf: 75, stick: (1.0, 0.0), name: "fthrow",
                                 at: (12.0, 0.0), grounded: true },

        KThrow::B => ThrowData { pre: 14.0, hit: h(0.0, 58.0, 34.0, 340.0, 0.0, 0), release: 47, faf: 83, stick: (-1.0, 0.0), name: "bthrow",
                                 at: (-12.0, 0.0), grounded: true },

        KThrow::U => ThrowData { pre: 2.0, hit: h(10.0, 55.0, 85.0, 62.0, 0.0, 0), release: 40, faf: 76, stick: (0.0, 1.0), name: "uthrow",
                                 at: (10.0, 15.0), grounded: false },
    }
}

pub const RAGE_DRIVE: KHit = h(16.0, 60.0, 55.0, 95.0, 0.0, 0);

pub const RAGE_DRIVE_STD: KHit = h(13.0, 60.0, 67.0, 95.0, 0.0, 0);

pub const GATES_THROW: KHit = h(1.0, 165.0, 65.0, 150.0, 0.0, 0);
pub const GATES_PRE: f32 = 23.0;

#[derive(Clone, Copy, Debug)]
pub struct Chain {

    pub gap: u32,

    pub pre: f32,

    pub presses: &'static [u32],
}

pub fn chain(id: K) -> Option<Chain> {
    match id {
        K::Jab12 => Some(Chain { gap: 9, pre: 3.0, presses: &[8] }),
        K::FlashPunch => Some(Chain { gap: 23, pre: 6.0, presses: &[8, 22] }),
        K::DFtilt12 => Some(Chain { gap: 16, pre: 7.0, presses: &[12] }),
        K::Utilt12 => Some(Chain { gap: 15, pre: 6.0, presses: &[11] }),
        K::UFtiltFull => Some(Chain { gap: 53, pre: 12.0, presses: &[17, 33, 52] }),
        _ => None,
    }
}

pub fn autocancel(id: K) -> Option<(u32, u32)> {
    match id {
        K::Nair => Some((3, 25)),
        K::Fair => Some((3, 25)),
        K::Bair => Some((5, 35)),
        K::Uair => Some((2, 30)),
        K::Dair => Some((19, 50)),
        _ => None,
    }
}

pub fn aerial_landing(id: K, f: u32) -> u32 {
    let m = get(id);
    match autocancel(id) {
        Some((on, off)) if f < on || f >= off => stats::LANDING_LAG,
        _ => m.landing_lag,
    }
}

pub fn chain_base(id: K) -> K {
    match id { K::Jab12 | K::FlashPunch => K::Jab1, K::DFtilt12 => K::DFtilt1, K::Utilt12 => K::Utilt1, K::UFtiltFull => K::UFtilt1, x => x }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_is_consistent() {
        for m in MOVES {
            assert!(m.startup <= m.active_end, "{}", m.name);
            assert!(m.active_end < m.faf, "{}", m.name);
            assert!(m.reach.x0 <= m.reach.x1 && m.reach.y0 <= m.reach.y1, "{}", m.name);
        }

        for id in [K::Nair, K::Fair, K::Bair, K::Uair, K::Dair] {
            let (on, off) = autocancel(id).unwrap();
            let m = get(id);
            assert!(on <= m.startup && off > m.active_end && off <= m.faf, "{}", m.name);
            assert_eq!(aerial_landing(id, off), stats::LANDING_LAG);
            assert_eq!(aerial_landing(id, off - 1), m.landing_lag);
        }

        for (i, a) in MOVES.iter().enumerate() { for b in &MOVES[i + 1..] { assert_ne!(a.id, b.id); } }
    }
}
