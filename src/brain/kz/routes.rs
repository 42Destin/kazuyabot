
use crate::brain::kz::data::K;

#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {

    pub pct: f32,

    pub grounded: bool,

    pub near_ledge: bool,
    pub rage: bool,

    pub low: bool,

    pub off: bool,
}

pub fn bonus(prev: Option<K>, next: K, s: Spot) -> f32 {
    let Some(p) = prev else { return 0.0 };
    use K::*;
    match (p, next) {

        (CrouchJab, CrouchJab) => 4.0,
        (CrouchJab, Ewgf) => 5.0,
        (CrouchJab, DFtilt1 | Utilt1 | DBtilt) => 2.0,

        (DBtilt, DFtilt1) => 3.0,
        (DFtilt1, Utilt1) => 3.0,
        (DFtilt1 | Utilt1 | DBtilt, Ewgf) => 5.0,
        (DFtilt1, Jab1 | Jab12) => 2.0,
        (DFtilt1 | Ewgf | Jab12, Grab) => 2.0,
        (Ewgf, Jab12) => if s.rage { 4.0 } else { 2.0 },
        (Jab12, Ewgf) if s.rage => 5.0,
        (Grab, Jab12) => 2.0,
        (Utilt12, Ewgf) => 4.0,
        (Utilt1, Ewgf) if s.pct >= 80.0 => 4.0,

        (Ewgf | DFtilt1 | Utilt1, Utilt1) if s.pct >= 65.0 && s.pct <= 130.0 => 3.0,
        (Fair, Grab) => 3.0,
        (Grab, Ewgf) if s.pct < 40.0 => 4.0,
        (Nair, Nair | Fair) if s.off => 3.0,
        (CrouchJab, Usmash | Ftilt) => 2.0,
        (Dtilt, CrouchJab | Ewgf | DFtilt1 | Utilt1 | DBtilt | Grab | Jab12) if s.pct < 60.0 => 2.0,
        (DevilFist, Fair) => 3.0,

        (Dgf, Ewgf) => 5.0,
        (Dgf, Nair) => 3.0,
        (Dgf, RageDrive) if s.rage => 6.0,
        (Dgf, CrouchJab | DFtilt1 | Utilt1 | DBtilt) => 2.0,
        (DevilFist, Nair) => 3.0,

        (Ewgf, CrouchJab) if s.grounded || s.low => if s.pct < 25.0 { 7.0 } else if s.pct < 60.0 { 3.0 } else { 1.0 },
        (Ewgf, Nair) => if s.near_ledge { 6.0 } else { 4.0 },
        (Ewgf, Jab1) => 2.0,
        (Ewgf, Usmash | Fsmash | Wings | Bair | Dsmash | Du) if s.pct >= 80.0 => 3.0,
        (Ewgf, Bair | Dsmash) if s.near_ledge => 3.0,

        (Nair, Ewgf) => 4.0,
        (Nair, RageDrive) if s.rage => 6.0,
        (Nair, Dgf) => 3.0,
        (Nair, Nair) if s.off => 3.0,

        (Wgf, n) if wgf_follow(n, s.pct) => 3.0,

        (_, Du | UFtiltFull | SpinDemon | HeavensDoor | Gates | RageDrive) if s.pct >= 90.0 => 2.0,
        _ => 0.0,
    }
}

pub fn allowed(prev: K, next: K, s: Spot) -> bool {
    use K::*;
    let filler = |k: K| matches!(k, CrouchJab | DBtilt | DFtilt1 | Utilt1 | Dgf);
    let ender = |k: K| matches!(k, Du | UFtilt1 | UFtiltFull | SpinDemon | HeavensDoor | Gates | RageDrive);
    match prev {

        Ewgf => matches!(next, Nair | Jab1 | Jab12) || (next == CrouchJab && (s.grounded || s.low))

            || (matches!(next, Usmash | Fsmash | Wings | WingsAir | Bair | Dsmash) && s.pct >= 95.0)

            || (next == Fair && s.near_ledge),

        Nair => next == Ewgf || filler(next) || next == DevilFist || (next == Nair && s.off) || (next == RageDrive && s.rage),

        CrouchJab => next == Ewgf || (filler(next) && next != Dgf) || ender(next) || matches!(next, Usmash | Ftilt | Jab12),

        Dgf => next == Ewgf || filler(next) || ender(next) || matches!(next, Nair | Fsmash | Usmash | Dsmash),
        DBtilt | DFtilt1 | DFtilt12 | Utilt1 | Utilt12 => next == Ewgf || filler(next) || ender(next) || matches!(next, Jab1 | Jab12 | Grab),
        Dtilt => next == Ewgf || filler(next) || matches!(next, Grab | Jab12),

        Jab1 | Jab12 => matches!(next, Grab | Ewgf),

        Wgf => wgf_follow(next, s.pct),

        Grab => next == Ewgf || matches!(next, Jab1 | Jab12) || filler(next),

        DevilFist => matches!(next, Nair | Fair) || (s.grounded && matches!(next, DBtilt | Dgf | Ewgf)),

        Fair => next == Grab,

        _ => false,
    }
}

pub fn kill_ok(prev: K, next: K, s: Spot) -> bool {
    use K::*;
    if allowed(prev, next, s) { return true; }
    let filler = |k: K| matches!(k, CrouchJab | DBtilt | DFtilt1 | DFtilt12 | Utilt1 | Utilt12 | Dgf);
    match prev {
        Ewgf => matches!(next, Fsmash | Usmash | Wings | WingsAir | Bair | Nair | Dsmash | Du),
        p if filler(p) => matches!(next, Du | UFtilt1 | UFtiltFull | SpinDemon | HeavensDoor | Gates | RageDrive | Usmash | Ewgf),
        Grab => matches!(next, Ewgf | Du | Usmash),
        Wgf => wgf_follow(next, s.pct) || matches!(next, Wings | WingsAir),
        _ => false,
    }
}

fn wgf_follow(n: K, pct: f32) -> bool {
    use K::*;
    let list: &[K] = if pct < 20.0 {
        &[Uair, Usmash, UFtilt1, Btilt, Lsk, Grab, Ftilt, DFtilt1, Utilt1, Ewgf, CrouchJab]
    } else if pct < 60.0 {
        &[Uair, Usmash, Btilt, Lsk, Ftilt, DFtilt1, Utilt1, Ewgf]
    } else if pct < 100.0 {
        &[Uair, Usmash, Btilt, DFtilt1, Utilt1, Ewgf]
    } else {
        &[Uair, Utilt1, Ewgf]
    };
    list.contains(&n)
}

pub const ROUTES: &[(&str, &[K])] = {
    use K::*;
    &[
        ("ToD dthrow", &[Grab, Ewgf, Nair, Ewgf, Nair, Dgf, DBtilt, DFtilt1, Ewgf, Usmash]),
        ("ToD", &[CrouchJab, CrouchJab, Ewgf, Nair, Ewgf, Nair, Dgf, Ewgf, Usmash]),
        ("ToD Rage Drive", &[CrouchJab, CrouchJab, Ewgf, Nair, Ewgf, Nair, Dgf, RageDrive]),
        ("ToD standard", &[Ewgf, Nair, Ewgf, Nair, Ewgf, Usmash]),
        ("ToD non orthodoxe", &[Dgf, DBtilt, DFtilt1, Ewgf, Nair, Dgf, CrouchJab, CrouchJab, SpinDemon]),
        ("electric loop", &[Ewgf, CrouchJab, CrouchJab, Ewgf, CrouchJab, CrouchJab, Ewgf, CrouchJab, CrouchJab, Ewgf, Usmash]),
        ("Mizushi (DGF)", &[Dgf, Nair, Dgf, Nair, Dgf, Nair]),
        ("Mizushi (side B)", &[DevilFist, Nair, DevilFist, Nair, DevilFist, Fair]),
        ("starters dftilt", &[DBtilt, DFtilt1, Utilt1, Ewgf]),

        ("crouch jabs > tsunami", &[CrouchJab, CrouchJab, DFtilt1, Ewgf, Nair]),
        ("jab 1-2", &[DFtilt1, Jab12, Grab]),
        ("jab 1-2 électrique", &[Ewgf, Jab12, Ewgf, Usmash]),
        ("dthrow jab 1-2", &[Grab, Jab12, Grab]),
        ("dthrow 0-death", &[Grab, Ewgf, Nair, Ewgf, Nair, Ewgf, Usmash]),
        ("fair grab", &[Fair, Grab, Ewgf, Nair, Ewgf]),
        ("utilt electric", &[Utilt1, Ewgf, Nair, Ewgf]),
        ("nair electric", &[Nair, Ewgf, Nair, Ewgf]),
        ("nair au rebord", &[Ewgf, Nair, Nair, Nair]),
        ("Mizushi (fair)", &[DevilFist, Fair, DevilFist, Fair]),
    ]
};

pub fn route_bonus(hist: &[K], next: K) -> (f32, Option<&'static str>) {
    let mut best: (f32, Option<&'static str>) = (0.0, None);
    for (name, r) in ROUTES {
        let max_l = hist.len().min(r.len().saturating_sub(1));
        for l in (1..=max_l).rev() {
            let tail = &hist[hist.len() - l..];
            let hit = (0..r.len() - l).any(|i| &r[i..i + l] == tail && r[i + l] == next);
            if hit {
                let b = 2.0 + 1.5 * l as f32;
                if b > best.0 { best = (b, Some(*name)); }
                break;
            }
        }
    }
    best
}

pub fn starter_bonus(id: K) -> f32 {
    use K::*;
    match id {
        DFtilt1 | DBtilt | Utilt1 | CrouchJab | Dgf | Ewgf => 1.5,
        Dtilt | Dsmash | Nair => 1.0,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn electric_loop_only_on_grounded_opponent() {
        let g = Spot { pct: 30.0, grounded: true, ..Default::default() };
        let a = Spot { pct: 30.0, grounded: false, ..Default::default() };
        assert!(bonus(Some(K::Ewgf), K::CrouchJab, g) > 0.0);
        assert_eq!(bonus(Some(K::Ewgf), K::CrouchJab, a), 0.0);

        let low = Spot { pct: 10.0, low: true, ..Default::default() };
        assert!(allowed(K::Ewgf, K::CrouchJab, low) && bonus(Some(K::Ewgf), K::CrouchJab, low) > bonus(Some(K::Ewgf), K::Nair, low));
    }
    #[test]
    fn v44_ledge_routes() {

        let ledge = Spot { pct: 40.0, near_ledge: true, ..Default::default() };
        let off = Spot { pct: 40.0, near_ledge: true, off: true, ..Default::default() };
        assert!(!allowed(K::Nair, K::Nair, ledge) && allowed(K::Nair, K::Nair, off));
        assert!(!allowed(K::Ewgf, K::Dsmash, ledge) && !allowed(K::Ewgf, K::Bair, ledge));
        assert!(kill_ok(K::Ewgf, K::Bair, ledge) && kill_ok(K::Ewgf, K::Dsmash, ledge));
    }
    #[test]
    fn follows_tod_routes() {
        use K::*;
        let (b, name) = route_bonus(&[CrouchJab, CrouchJab], Ewgf);
        assert!(b >= 5.0 && name.is_some(), "CJab > CJab > EWGF");
        let (b2, _) = route_bonus(&[CrouchJab, CrouchJab, Ewgf, Nair], Ewgf);
        assert!(b2 > b, "plus long morceau de route -> plus de bonus");
        assert_eq!(route_bonus(&[Fsmash], Dair).0, 0.0);
    }
    #[test]
    fn wgf_table_by_percent() {
        let low = Spot { pct: 0.0, ..Default::default() };
        let high = Spot { pct: 130.0, ..Default::default() };
        assert!(bonus(Some(K::Wgf), K::Lsk, low) > 0.0);
        assert_eq!(bonus(Some(K::Wgf), K::Lsk, high), 0.0);
        assert!(bonus(Some(K::Wgf), K::Uair, high) > 0.0);
    }
}
