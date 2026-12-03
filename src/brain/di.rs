
use crate::brain::moves::{Hit, SAKURAI};
use crate::brain::physics::{self, BlastZones, Body, Launch};

pub fn bot_body(attacker_percent: f32) -> Body { crate::brain::kz::body(attacker_percent) }

const DANGER_MARGIN: f32 = 45.0;

pub struct Received<'a> {

    pub hit: Option<&'a Hit>,
    pub me: (f32, f32),

    pub percent_now: f32,
    pub grounded: bool,
    pub attacker: (f32, f32),
    pub attacker_facing: f32,
    pub attacker_percent: f32,
    pub edges: (f32, f32),
    pub center: f32,
    pub bz: BlastZones,
}

#[derive(Clone, Copy, Debug)]
pub struct DiOption { pub stick: (f32, f32), pub margin: f32, pub end: (f32, f32) }

pub fn simulate_all(r: &Received, hit: &Hit) -> Option<Vec<DiOption>> {
    let body = bot_body(r.attacker_percent);
    let before = (r.percent_now - hit.damage * physics::ONE_V_ONE_DAMAGE).max(0.0);
    let base = physics::launch_full(hit, before, &body, r.attacker_facing, r.grounded, 0.0, 1.0, 1.0);

    if base.kb <= physics::TUMBLE_KB { return None; }
    let theta = base.vy.atan2(base.vx);
    let mut out = Vec::with_capacity(16);
    for k in 0..16 {
        let phi = k as f32 * std::f32::consts::PI / 8.0;
        let (sx, sy) = (phi.cos(), phi.sin());

        let di_world = (phi - theta).sin();
        let lsi = if sy >= 0.0 { 1.0 + (physics::LSI_UP - 1.0) * sy } else { 1.0 + (1.0 - physics::LSI_DOWN) * sy };
        let l = physics::launch_full(hit, before, &body, r.attacker_facing, r.grounded, di_world * r.attacker_facing, lsi, 1.0);
        let (margin, end) = sim(r.me, &l, &body, &r.bz);
        out.push(DiOption { stick: (sx, sy), margin, end });
    }
    Some(out)
}

pub fn choose(r: &Received) -> (f32, f32) {
    let away = if r.me.0 >= r.attacker.0 { 1.0 } else { -1.0 };
    let known = r.hit.filter(|h| h.angle <= SAKURAI && h.bkb + h.kbg > 0.0);
    let Some(hit) = known else { return fallback(r, away) };
    let Some(opts) = simulate_all(r, hit) else { return combo_default(r, away) };
    let top = opts.iter().map(|o| o.margin).fold(f32::MIN, f32::max);
    let pick = if top < DANGER_MARGIN {
        opts.iter().max_by(|a, b| a.margin.total_cmp(&b.margin))
    } else {
        opts.iter().max_by(|a, b| combo_score(a, r).total_cmp(&combo_score(b, r)))
    };
    pick.map(|o| o.stick).unwrap_or((away, 0.0))
}

pub fn launch_path(r: &Received, stick: (f32, f32), frames: u32) -> Option<Vec<(f32, f32)>> {
    let hit = r.hit.filter(|h| h.angle <= SAKURAI && h.bkb + h.kbg > 0.0)?;
    let body = bot_body(r.attacker_percent);
    let before = (r.percent_now - hit.damage * physics::ONE_V_ONE_DAMAGE).max(0.0);
    let base = physics::launch_full(hit, before, &body, r.attacker_facing, r.grounded, 0.0, 1.0, 1.0);
    if base.kb <= physics::TUMBLE_KB { return None; }
    let theta = base.vy.atan2(base.vx);
    let phi = stick.1.atan2(stick.0);
    let di_world = if stick.0.abs() + stick.1.abs() > 0.1 { (phi - theta).sin() } else { 0.0 };
    let sy = stick.1;
    let lsi = if sy >= 0.0 { 1.0 + (physics::LSI_UP - 1.0) * sy } else { 1.0 + (1.0 - physics::LSI_DOWN) * sy };
    let l = physics::launch_full(hit, before, &body, r.attacker_facing, r.grounded, di_world * r.attacker_facing, lsi, 1.0);
    let mut pts = Vec::with_capacity(frames as usize + 1);
    pts.push(r.me);
    pts.extend(physics::trajectory(r.me.0, r.me.1, &l, &body, frames));
    Some(pts)
}

pub fn terry_answer(motion: u64, away: f32, grounded: bool, go: bool, to_edge: f32) -> Option<(Option<(f32, f32)>, Option<(f32, f32)>, bool, &'static str)> {
    let inward = (-away, 0.0);
    let up_away = (away * 0.7, 0.7);
    Some(match motion {

        0x99c52257e | 0x9055b74c4 | 0xa18b4d5e5 =>
            if go { (None, Some(up_away), true, "jab / dtilt, il a ses supers (Buster Wolf) : SDI haut-extérieur") }
            else { (None, Some(inward), true, "jab / dtilt (Power Dunk derrière) : SDI vers lui") },

        0xab6928cf2 | 0xc701f4d5d | 0x1311716a97 | 0x1521fc3211 =>
            (None, Some(if grounded { inward } else { (-away * 0.7, 0.7) }), true, "Power Dunk (montée) : SDI vers lui"),

        0x11b7bf50dd | 0x13ed66eae2 | 0xe46c0e666 | 0x10d0840804 | 0x1282644000 | 0x1451318744 | 0x14cae29db5 | 0x13434c5490 =>
            (Some(if to_edge > 100.0 { (0.0, -1.0) } else { inward }), Some(inward), false, "Power Dunk / Burn Knuckle / Buster Wolf : DI vers lui"),

        0xa28f17495 | 0xb03917908 | 0xed8a31e01 | 0xff4037c3f | 0x12aabaeb7d | 0x1627c4bb7c =>
            (Some((away, 0.0)), Some((away, 0.0)), true, "Rising Tackle : SDI et DI vers l'extérieur"),
        0xa5598d745 => (Some((away, 0.0)), None, false, "up smash : DI loin de lui"),

        0xdfe1bd74f | 0xefc48f9db =>
            (Some(if to_edge < 30.0 { (0.0, -1.0) } else { (away * 0.7, -0.7) }), None, false, "Power Geyser : DI bas-extérieur"),

        0x9b01369d5 | 0xb7dd72b57 | 0xc3a4e2597 => (Some(up_away), None, false, "ftilt / nair : DI haut-extérieur"),
        0xacbfc42e6 => (Some(inward), None, false, "utilt (Power Geyser derrière) : DI vers lui"),

        0x83ec83f4b => (Some(inward), None, false, "down throw : DI vers lui"),
        0x8a0abc72c => (Some((away, 0.0)), None, false, "up throw : DI vers l'extérieur"),
        0x749f709a8 | 0x74e9acdb1 => (Some(if to_edge < 40.0 { inward } else { (0.0, 1.0) }), None, false, "lancer avant / arrière : DI vers la scène près du rebord, sinon en haut"),
        _ => return None,
    })
}

pub fn terry_throw_di(motion: u64, attacker_facing: f32) -> Option<(f32, f32)> {
    (motion == 0x83ec83f4b).then(|| (if attacker_facing >= 0.0 { -1.0 } else { 1.0 }, 0.0))
}

pub fn sdi_partner(di: (f32, f32), away: f32) -> (f32, f32) {
    let a = di.1.atan2(di.0);

    let target = if away > 0.0 { 0.0f32 } else { std::f32::consts::PI };
    let mut d = target - a;
    while d > std::f32::consts::PI { d -= 2.0 * std::f32::consts::PI; }
    while d < -std::f32::consts::PI { d += 2.0 * std::f32::consts::PI; }
    let rot = if d.abs() < 0.2 { std::f32::consts::FRAC_PI_4 } else { d.signum() * std::f32::consts::FRAC_PI_4 };
    ((a + rot).cos(), (a + rot).sin())
}

fn sim(start: (f32, f32), l: &Launch, body: &Body, bz: &BlastZones) -> (f32, (f32, f32)) {
    let (mut x, mut y) = start;
    let speed0 = (l.vx * l.vx + l.vy * l.vy).sqrt().max(1e-4);
    let (ux, uy) = (l.vx / speed0, l.vy / speed0);
    let mut speed = speed0;
    let mut grav = 0.0f32;
    let cap = if l.fall_cap > 0.0 { l.fall_cap } else { body.fall_speed };
    let mut margin = f32::MAX;
    let mut end = start;

    let frames = l.hitstun + 30;
    for t in 0..frames {
        speed = (speed - physics::LAUNCH_DECAY).max(0.0);
        grav = (grav - body.gravity).max(-cap);
        x += ux * speed;
        y += uy * speed + grav;
        margin = margin.min((x - bz.left).min(bz.right - x).min(bz.top - y).min(y - bz.bottom));
        if t + 1 == l.hitstun.max(1) { end = (x, y); }
        if speed <= 0.0 && grav <= -cap { break; }
    }
    if l.hitstun == 0 { end = (x, y); }
    (margin, end)
}

fn combo_score(o: &DiOption, r: &Received) -> f32 {
    let (x, y) = o.end;
    let dist = ((x - r.attacker.0).powi(2) + (y - r.attacker.1).powi(2)).sqrt();
    let off = (r.edges.0 - x).max(0.0) + (x - r.edges.1).max(0.0);
    let low = if off > 0.0 && y < -10.0 { 60.0 } else { 0.0 };
    dist - 2.5 * off - low
}

fn combo_default(r: &Received, away: f32) -> (f32, f32) {
    let to_center = (r.center - r.me.0).signum();
    let near_edge = r.me.0 < r.edges.0 + 20.0 || r.me.0 > r.edges.1 - 20.0;
    if near_edge && away != to_center { (to_center, 0.0) } else { (away, 0.0) }
}

fn fallback(r: &Received, away: f32) -> (f32, f32) {
    let to_center = (r.center - r.me.0).signum();
    let to_center = if to_center == 0.0 { -away } else { to_center };
    if r.percent_now > 90.0 { (to_center * std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2) }
    else { combo_default(r, away) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bz() -> BlastZones { BlastZones { left: -240.0, right: 240.0, top: 190.0, bottom: -150.0 } }
    fn recv<'a>(hit: &'a Hit, me: (f32, f32), pct: f32, attacker: (f32, f32), facing: f32) -> Received<'a> {
        Received { hit: Some(hit), me, percent_now: pct, grounded: true, attacker, attacker_facing: facing, attacker_percent: 50.0,
                   edges: (-70.0, 70.0), center: 0.0, bz: bz() }
    }

    const FSMASH: Hit = Hit { damage: 17.8, angle: 361.0, bkb: 25.0, kbg: 99.0 };

    const USMASH: Hit = Hit { damage: 14.0, angle: 83.0, bkb: 32.0, kbg: 94.0 };

    #[test]
    fn survival_di_beats_no_di_at_the_ledge() {

        let r = recv(&FSMASH, (60.0, 0.0), 130.0, (48.0, 0.0), 1.0);
        let opts = simulate_all(&r, &FSMASH).unwrap();
        let (sx, sy) = choose(&r);
        let chosen = opts.iter().find(|o| (o.stick.0 - sx).abs() < 1e-3 && (o.stick.1 - sy).abs() < 1e-3).unwrap();
        let worst = opts.iter().map(|o| o.margin).fold(f32::MAX, f32::min);
        println!("DI fsmash rebord : stick ({sx:.2}, {sy:.2}) marge {:.0} (pire {:.0})", chosen.margin, worst);
        assert!(sx < 0.0, "vers la scène");
        assert!(chosen.margin >= worst, "la DI choisie garde plus de marge");
        assert!(opts.iter().all(|o| chosen.margin >= o.margin - 1e-3), "c'est la meilleure marge");
    }
    #[test]
    fn computed_di_survives_longer() {

        for (name, hit, x, att, facing) in [("fsmash au rebord", FSMASH, 60.0f32, 48.0f32, 1.0f32),
                                             ("usmash au centre", USMASH, 0.0, 2.0, -1.0)] {
            let dies_at = |use_di: bool| -> f32 {
                for p in (40..260).step_by(2) {
                    let pct = p as f32;
                    let r = recv(&hit, (x, 0.0), pct, (att, 0.0), facing);
                    let body = bot_body(r.attacker_percent);
                    let before = (pct - hit.damage * physics::ONE_V_ONE_DAMAGE).max(0.0);
                    let margin = if use_di {
                        let (sx, sy) = choose(&r);
                        simulate_all(&r, &hit).map(|o| o.iter().find(|o| (o.stick.0 - sx).abs() < 1e-3 && (o.stick.1 - sy).abs() < 1e-3).unwrap().margin)
                            .unwrap_or(f32::MAX)
                    } else {
                        let l = physics::launch_full(&hit, before, &body, facing, true, 0.0, 1.0, 1.0);
                        sim((x, 0.0), &l, &body, &r.bz).0
                    };
                    if margin < 0.0 { return pct; }
                }
                999.0
            };
            let (a, b) = (dies_at(false), dies_at(true));
            println!("DI {name} : mort à {a:.0} % sans DI, {b:.0} % avec la DI calculée (+{:.0} %)", b - a);
            assert!(b >= a, "la DI calculée ne doit jamais faire mourir plus tôt");
        }
    }
    #[test]
    fn vertical_kill_di_is_sideways() {
        let r = recv(&USMASH, (0.0, 0.0), 150.0, (2.0, 0.0), -1.0);
        let (sx, sy) = choose(&r);
        println!("DI usmash : stick ({sx:.2}, {sy:.2})");
        assert!(sx.abs() > sy.abs(), "contre une éjection verticale, DI sur le côté");
    }
    #[test]
    fn low_percent_escapes_combo() {

        const BAIR: Hit = Hit { damage: 10.5, angle: 361.0, bkb: 12.0, kbg: 106.0 };
        let mut r = recv(&BAIR, (-20.0, 20.0), 70.0, (-30.0, 20.0), 1.0);
        r.grounded = false;
        if let Some(opts) = simulate_all(&r, &BAIR) {
            for o in &opts { println!("  stick ({:.2},{:.2}) marge {:.0} fin ({:.0},{:.0}) score {:.1}", o.stick.0, o.stick.1, o.margin, o.end.0, o.end.1, combo_score(o, &r)); }
        }
        let (sx, _) = choose(&r);
        assert!(sx >= -0.2, "on ne revient pas vers lui ({sx:.2})");
    }
    #[test]
    fn strong_hit_near_edge_keeps_stage() {

        let r = recv(&FSMASH, (0.0, 0.0), 75.0, (-12.0, 0.0), 1.0);
        if let Some(opts) = simulate_all(&r, &FSMASH) {
            for o in &opts { println!("  stick ({:.2},{:.2}) marge {:.0} fin ({:.0},{:.0})", o.stick.0, o.stick.1, o.margin, o.end.0, o.end.1); }
        }
        let (sx, _) = choose(&r);
        assert!(sx < 0.0, "il reste sur la scène plutôt que de partir loin hors du stage");
    }
    #[test]
    fn unknown_hit_high_percent_goes_up_and_in() {
        let mut r = recv(&FSMASH, (55.0, 0.0), 120.0, (40.0, 0.0), 1.0);
        r.hit = None;
        let (sx, sy) = choose(&r);
        assert!(sx < 0.0 && sy > 0.0);
    }
    #[test]
    fn terry_moves_have_their_own_di_and_sdi() {

        let (_, sdi, all, _) = terry_answer(0x99c52257e, 1.0, true, false, 80.0).unwrap();
        assert_eq!((sdi, all), (Some((-1.0, 0.0)), true), "jab sans supers : SDI vers lui, sur toutes les frames");
        let (_, sdi, _, _) = terry_answer(0xa18b4d5e5, 1.0, true, true, 80.0).unwrap();
        assert!(sdi.unwrap().0 > 0.0 && sdi.unwrap().1 > 0.0, "dtilt avec ses supers : SDI haut-extérieur");
        let (di, sdi, _, _) = terry_answer(0xa28f17495, -1.0, false, false, 80.0).unwrap();
        assert_eq!((di, sdi), (Some((-1.0, 0.0)), Some((-1.0, 0.0))), "Rising Tackle : SDI et DI vers l'extérieur");
        assert_eq!(terry_answer(0x10d0840804, 1.0, true, false, 60.0).unwrap().0, Some((-1.0, 0.0)), "Burn Knuckle : DI vers lui");
        assert_eq!(terry_answer(0x10d0840804, 1.0, true, false, 140.0).unwrap().0, Some((0.0, -1.0)), "à travers la scène : DI vers le bas");
        assert_eq!(terry_answer(0xdfe1bd74f, 1.0, true, true, 20.0).unwrap().0, Some((0.0, -1.0)), "Power Geyser près du rebord : DI vers le bas");
        assert_eq!(terry_answer(0x83ec83f4b, 1.0, true, false, 80.0).unwrap().0, Some((-1.0, 0.0)), "down throw : DI vers lui");

        assert_eq!(terry_throw_di(0x83ec83f4b, 1.0), Some((-1.0, 0.0)));
        assert_eq!(terry_throw_di(0x83ec83f4b, -1.0), Some((1.0, 0.0)));
        assert_eq!(terry_throw_di(0x8a0abc72c, 1.0), None);
        assert_eq!(terry_answer(0x8a0abc72c, 1.0, true, false, 80.0).unwrap().0, Some((1.0, 0.0)), "up throw : DI vers l'extérieur");
        assert!(terry_answer(0x1054ce06fe, 1.0, true, false, 80.0).is_none(), "Crack Shoot : pas de règle sourcée, la DI calculée");
    }
    #[test]
    fn sdi_partner_is_45_degrees_away() {
        let (x, y) = sdi_partner((0.0, 1.0), 1.0);
        assert!(x > 0.6 && y > 0.6, "quart de cercle vers l'extérieur ({x:.2}, {y:.2})");
    }
}
