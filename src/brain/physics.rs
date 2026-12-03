
use crate::brain::moves::{Hit, SAKURAI};

pub const ONE_V_ONE_DAMAGE: f32 = 1.2;
pub const LAUNCH_DECAY: f32 = 0.051;

pub const MAX_DI_DEG: f32 = 9.74;
pub const LSI_UP: f32 = 1.095;
pub const LSI_DOWN: f32 = 0.92;

pub const TUMBLE_KB: f32 = 80.0;

pub const VERTICAL_FALL_SPEED: f32 = 1.8;

pub const KILL_MARGIN_PCT: f32 = 4.0;

pub const HITSTUN_CANCEL_AIRDODGE: u32 = 40;

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub weight: f32,
    pub gravity: f32,
    pub fall_speed: f32,

    pub rage: f32,

    pub can_tech_footstool: bool,

    pub weak_hit_armor: bool,

    pub escape: u32,
}

pub fn rage(attacker_percent: f32) -> f32 {
    1.0 + (attacker_percent.clamp(35.0, 150.0) - 35.0) / 115.0 * 0.1
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Launch {
    pub kb: f32,
    pub angle_deg: f32,
    pub hitstun: u32,
    pub vx: f32,
    pub vy: f32,

    pub fall_cap: f32,
}

pub fn knockback_stale(hit: &Hit, percent_before: f32, body: &Body, stale: f32) -> f32 {
    let dealt = hit.damage * stale * ONE_V_ONE_DAMAGE;
    let d = hit.damage * (1.0 + 0.3 * (stale - 1.0));
    let p = percent_before + dealt;
    (((((p / 10.0 + p * d / 20.0) * 200.0 / (body.weight + 100.0) * 1.4) + 18.0) * hit.kbg / 100.0) + hit.bkb) * body.rage
}

pub fn knockback(hit: &Hit, percent_before: f32, body: &Body) -> f32 { knockback_stale(hit, percent_before, body, 1.0) }

fn resolve_angle(angle: f32, kb: f32, grounded: bool) -> f32 {
    if angle != SAKURAI { return angle; }
    if !grounded { return 38.0; }
    if kb < 60.0 { 0.0 } else if kb >= 88.0 { 38.0 } else { (kb - 60.0) / 28.0 * 38.0 }
}

fn is_vertical_lsi_exempt(a: f32) -> bool {
    let a = a.rem_euclid(360.0);
    (65.0..=115.0).contains(&a) || (245.0..=295.0).contains(&a)
}

pub fn launch_full(hit: &Hit, percent_before: f32, body: &Body, facing: f32, grounded: bool, di: f32, lsi: f32, stale: f32) -> Launch {
    let mut kb = knockback_stale(hit, percent_before, body, stale);
    let mut a = resolve_angle(hit.angle, kb, grounded);

    let ar = a.rem_euclid(360.0);
    if grounded && ar > 180.0 && ar < 360.0 { a = 360.0 - ar; kb *= 0.95; }
    let tumble = kb > TUMBLE_KB;
    if tumble { a += di.clamp(-1.0, 1.0) * MAX_DI_DEG; }
    let lsi = if tumble && !is_vertical_lsi_exempt(a) { lsi.clamp(LSI_DOWN, LSI_UP) } else { 1.0 };
    let rad = a.to_radians();
    let speed = kb * 0.03 * lsi;
    let vertical = (70.0..=110.0).contains(&a.rem_euclid(360.0));
    Launch {
        kb,
        angle_deg: a,
        hitstun: (kb * 0.4) as u32,
        vx: speed * rad.cos() * facing,
        vy: speed * rad.sin(),
        fall_cap: if vertical { VERTICAL_FALL_SPEED } else { body.fall_speed },
    }
}

pub fn speed_up(hitstun: u32) -> (f32, u32) {
    if hitstun <= 33 { return (1.0, 0); }
    let mag = ((1.23 + 0.0975 * (hitstun as f32 - 33.0)) / 1.0975).clamp(1.0, 5.6);
    if mag < 1.05 { return (1.0, 0); }
    let read = (hitstun as f32 - mag - 1.0).max(33.0) as u32;
    let d = speed_up_decay(read);
    (mag, ((mag.ln() / -d.ln()).round() as u32).clamp(1, 40))
}

pub fn speed_up_decay(hitstun: u32) -> f32 { (0.913 - 0.00079 * (hitstun as f32 - 48.0)).clamp(0.85, 0.95) }

pub fn read_hitstun(nominal: u32) -> f32 {
    let r = speed_up(nominal).0;
    (nominal as f32 - 1.0 - if r > 1.0 { r } else { 0.0 }).max(0.0)
}

pub fn nominal_hitstun(read: f32) -> f32 {
    let r = if read > 31.5 { (1.23 + 0.0975 * (read - 32.0)).clamp(1.0, 5.6) } else { 0.0 };
    read + r + 1.0
}

pub fn hitstun_frames(nominal: u32) -> u32 {
    let (rate, rate_t) = speed_up(nominal);
    let mut hs = read_hitstun(nominal);
    let mut n = 0u32;
    while hs > 0.0 && n < 200 { hs -= rate_seq(rate, rate_t, n); n += 1; }
    n.max(1)
}

pub fn hitstun_frames_from(read: f32, now: f32, next: f32, next_t: u32) -> u32 {
    let mut hs = read - now.max(1.0);
    let mut n = 1u32;
    while hs > 0.0 && n < 200 { hs -= rate_seq(next, next_t, n - 1); n += 1; }
    n
}

pub fn hitstun_frames_next(read: f32, next: f32, next_t: u32) -> u32 {
    let mut hs = read;
    let mut n = 0u32;
    while hs > 0.0 && n < 200 { hs -= rate_seq(next, next_t, n); n += 1; }
    n.max(1)
}

pub fn rate_seq(rate: f32, rate_t: u32, i: u32) -> f32 {
    if rate_t == 0 || rate <= 1.0 { return 1.0; }
    let d = (1.0 / rate).powf(1.0 / rate_t as f32);

    let r = rate * d.powi(i as i32);
    if r < 1.2 { 1.0 } else { r }
}

pub const SPEED_UP_TICK: f32 = 1.28;

pub const TUMBLE_FALL_MUL: f32 = 1.1;

pub fn vertical_gravity(weight: f32) -> f32 { 0.042 + 0.000336 * weight }
pub fn is_vertical(vx: f32, vy: f32) -> bool {
    if vx == 0.0 && vy == 0.0 { return false; }
    (70.0..=110.0).contains(&vy.atan2(vx).to_degrees().rem_euclid(360.0))
}

pub fn fall_cap_for(body: &Body, vertical: bool, tumble: bool) -> f32 {
    if !tumble { body.fall_speed } else if vertical { VERTICAL_FALL_SPEED } else { body.fall_speed * TUMBLE_FALL_MUL }
}

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub ux: f32, pub uy: f32,

    pub speed: f32,

    pub grav: f32,
    pub g: f32, pub cap: f32,

    pub started: bool,

    pub tumble: bool,
}
impl Flight {

    pub fn new(vx: f32, vy: f32, grav: f32, body: &Body, hitstun: bool, tumble: bool, cap: f32) -> Flight {
        let speed = (vx * vx + vy * vy).sqrt();
        let (ux, uy) = if speed > 1e-4 { (vx / speed, vy / speed) } else { (0.0, 0.0) };
        let vertical = hitstun && is_vertical(vx, vy);
        let g = if vertical { vertical_gravity(body.weight) } else { body.gravity };
        let cap = if cap > 0.0 { cap } else { fall_cap_for(body, vertical, hitstun && tumble) };
        Flight { ux, uy, speed, grav, g, cap: cap.max(grav), started: grav != 0.0, tumble: hitstun && tumble }
    }

    pub fn step(&mut self, r: f32) -> (f32, f32) {
        if self.started {
            let s = if r > 1.0 { r * SPEED_UP_TICK } else { 1.0 };
            self.speed = (self.speed - LAUNCH_DECAY * s).max(0.0);
            self.grav = (self.grav + self.g * s).min(self.cap);
        } else {
            self.speed = (self.speed - LAUNCH_DECAY).max(0.0);
            if !self.tumble { self.grav = (self.grav + self.g).min(self.cap); }
            self.started = true;
        }
        (self.ux * self.speed * r, (self.uy * self.speed - self.grav) * r)
    }
}

pub fn launch(hit: &Hit, percent_before: f32, body: &Body, facing: f32, grounded: bool, di: f32) -> Launch {
    launch_full(hit, percent_before, body, facing, grounded, di, 1.0, 1.0)
}

pub fn trajectory(x0: f32, y0: f32, l: &Launch, body: &Body, frames: u32) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(frames as usize);
    let (mut x, mut y) = (x0, y0);
    let speed0 = (l.vx * l.vx + l.vy * l.vy).sqrt().max(1e-4);
    let (ux, uy) = (l.vx / speed0, l.vy / speed0);
    let mut speed = speed0;
    let mut grav_vy = 0.0f32;
    let cap = fall_cap(l, body);
    for _ in 0..frames {
        speed = (speed - LAUNCH_DECAY).max(0.0);
        grav_vy = (grav_vy - body.gravity).max(-cap);
        x += ux * speed;
        y += uy * speed + grav_vy;
        out.push((x, y));
    }
    out
}

fn fall_cap(l: &Launch, body: &Body) -> f32 { if l.fall_cap > 0.0 { l.fall_cap } else { body.fall_speed } }

#[derive(Clone, Copy, Debug, Default)]
pub struct BlastZones { pub left: f32, pub right: f32, pub top: f32, pub bottom: f32 }

pub fn trajectory_end(x0: f32, y0: f32, l: &Launch, body: &Body, frames: u32) -> (f32, f32) {
    let (rate, rate_t) = speed_up(l.hitstun);
    let mut fl = Flight::new(l.vx, l.vy, 0.0, body, true, l.kb > TUMBLE_KB, 0.0);
    let (mut x, mut y) = (x0, y0);
    let mut hs = l.hitstun.max(1) as f32;
    for i in 0..frames {
        if hs <= 0.0 { break; }
        let r = rate_seq(rate, rate_t, i);
        let (dx, dy) = fl.step(r);
        x += dx;
        y += dy;
        hs -= r;
    }
    (x, y)
}

fn crosses_blast_zone(x0: f32, y0: f32, l: &Launch, body: &Body, _frames: u32, bz: &BlastZones) -> bool { flies_out(x0, y0, l, body, bz) }

pub fn flies_out(x0: f32, y0: f32, l: &Launch, body: &Body, bz: &BlastZones) -> bool {
    let (rate, rate_t) = speed_up(l.hitstun);
    let mut fl = Flight::new(l.vx, l.vy, 0.0, body, true, l.kb > TUMBLE_KB, 0.0);
    let (mut x, mut y) = (x0, y0);
    let mut hs = l.hitstun.max(1) as f32;
    let mut i = 0u32;
    while hs > 0.0 && i < 240 {
        let r = rate_seq(rate, rate_t, i);
        let (dx, dy) = fl.step(r);
        x += dx;
        y += dy;
        if x < bz.left || x > bz.right || y > bz.top || y < bz.bottom { return true; }
        hs -= r;
        i += 1;
    }
    false
}

const DEFENSES: [(f32, f32); 6] = [
    (-1.0, 1.0), (1.0, 1.0), (0.0, LSI_DOWN),
    (-0.707, 0.943), (0.707, 0.943), (0.0, 1.0),
];

pub fn kills(hit: &Hit, percent: f32, body: &Body, x: f32, y: f32, facing: f32, grounded: bool, bz: &BlastZones) -> bool {
    kills_stale(hit, percent, body, x, y, facing, grounded, bz, 1.0)
}

#[allow(clippy::too_many_arguments)]
pub fn kills_stale(hit: &Hit, percent: f32, body: &Body, x: f32, y: f32, facing: f32, grounded: bool, bz: &BlastZones, stale: f32) -> bool {
    let percent = (percent - KILL_MARGIN_PCT).max(0.0);

    let kb = knockback_stale(hit, percent, body, stale);
    let v0 = kb * 0.03 * LSI_UP;
    let frames = (kb * 0.4) as u32;
    let reach = v0 * v0 / (2.0 * LAUNCH_DECAY) + body.fall_speed.max(VERTICAL_FALL_SPEED) * frames as f32;
    let nearest = (x - bz.left).min(bz.right - x).min(bz.top - y).min(y - bz.bottom);
    if reach < nearest { return false; }
    DEFENSES.iter().all(|(di, lsi)| {
        let l = launch_full(hit, percent, body, facing, grounded, *di, *lsi, stale);
        crosses_blast_zone(x, y, &l, body, l.hitstun.max(1), bz)
    })
}

#[allow(clippy::too_many_arguments)]
pub fn kills_nodi(hit: &Hit, percent: f32, body: &Body, x: f32, y: f32, facing: f32, grounded: bool, bz: &BlastZones, stale: f32) -> bool {
    let percent = (percent - KILL_MARGIN_PCT).max(0.0);
    let l = launch_full(hit, percent, body, facing, grounded, 0.0, 1.0, stale);
    crosses_blast_zone(x, y, &l, body, l.hitstun.max(1), bz)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lsi_only_off_vertical() {
        let body = Body { weight: 98.0, gravity: 0.087, fall_speed: 1.5, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 };
        let side = Hit { damage: 12.0, angle: 40.0, bkb: 50.0, kbg: 100.0 };
        let up = Hit { damage: 12.0, angle: 90.0, bkb: 50.0, kbg: 100.0 };
        let a = launch_full(&side, 100.0, &body, 1.0, false, 0.0, LSI_DOWN, 1.0);
        let b = launch_full(&side, 100.0, &body, 1.0, false, 0.0, 1.0, 1.0);
        assert!(a.vx < b.vx * 0.93);
        let c = launch_full(&up, 100.0, &body, 1.0, false, 0.0, LSI_DOWN, 1.0);
        let d = launch_full(&up, 100.0, &body, 1.0, false, 0.0, 1.0, 1.0);
        assert!((c.vy - d.vy).abs() < 1e-4);
        assert_eq!(c.fall_cap, VERTICAL_FALL_SPEED);
    }

    #[test]
    fn recorded_launches_match() {
        #[allow(clippy::type_complexity)]
        let traces: &[(&str, f32, f32, f32, (f32, f32), [f32; 8], &[(f32, f32)])] = &[
            ("Pit sombre EWGF à 72 %", 96.0, 0.081, 1.48, (-1.40, 8.36), [2.92, 2.66, 2.43, 2.21, 2.02, 1.84, 1.68, 1.53], &[(-5.0, 18.0), (-7.0, 24.0), (-9.0, 24.0), (-10.0, 23.0), (-11.0, 21.0), (-11.0, 18.0), (-12.0, 14.0), (-13.0, 10.0), (-13.0, 4.0)]),
            ("Pit sombre grab à 90 %", 96.0, 0.081, 1.48, (-8.18, 12.62), [3.36, 3.05, 2.76, 2.51, 2.27, 2.06, 1.87, 1.70], &[(-23.0, 27.0), (-37.0, 38.0), (-45.0, 43.0), (-51.0, 47.0), (-57.0, 49.0), (-62.0, 51.0), (-66.0, 52.0), (-70.0, 53.0), (-74.0, 53.0)]),
            ("Pit sombre fsmash à 71 %", 96.0, 0.081, 1.48, (-13.53, 9.90), [3.53, 3.20, 2.90, 2.62, 2.38, 2.15, 1.95, 1.76], &[(-38.0, 19.0), (-60.0, 24.0), (-74.0, 26.0), (-83.0, 27.0), (-91.0, 28.0), (-99.0, 28.0), (-106.0, 27.0), (-112.0, 26.0), (-118.0, 25.0)]),
            ("Terry EWGF à 61 %", 108.0, 0.090, 1.48, (-0.44, 11.68), [3.71, 3.35, 3.03, 2.74, 2.48, 2.24, 2.02, 1.83], &[(5.0, 22.0), (7.0, 26.0), (8.0, 25.0), (9.0, 24.0), (10.0, 21.0), (10.0, 18.0), (11.0, 15.0), (11.0, 10.0), (11.0, 4.0)]),
            ("Terry grab à 10 %", 108.0, 0.090, 1.48, (-0.66, 1.96), [1.00; 8], &[(-2.0, 7.0), (-5.0, 11.0), (-7.0, 14.0), (-8.0, 14.0), (-10.0, 12.0), (-11.0, 9.0), (-12.0, 7.0)]),
            ("Terry grab à 83 %", 108.0, 0.090, 1.48, (-8.33, 9.37), [3.01, 2.74, 2.50, 2.27, 2.07, 1.89, 1.72, 1.57], &[(-24.0, 20.0), (-39.0, 27.0), (-47.0, 31.0), (-54.0, 33.0), (-60.0, 34.0), (-66.0, 35.0), (-71.0, 35.0), (-76.0, 35.0), (-80.0, 34.0)]),
            ("Robin grab à 83 %", 95.0, 0.089, 1.50, (-7.12, 10.95), [3.09, 2.82, 2.56, 2.33, 2.12, 1.93, 1.76, 1.60], &[(-21.0, 25.0), (-33.0, 33.0), (-40.0, 37.0), (-46.0, 40.0), (-51.0, 42.0), (-55.0, 43.0), (-60.0, 44.0), (-63.0, 44.0), (-67.0, 43.0)]),
            ("Robin grab à 97 %", 95.0, 0.089, 1.50, (5.97, 13.17), [3.27, 2.97, 2.70, 2.45, 2.22, 2.02, 1.83, 1.67], &[(17.0, 30.0), (27.0, 42.0), (33.0, 48.0), (38.0, 51.0), (42.0, 54.0), (46.0, 57.0), (49.0, 58.0), (52.0, 59.0), (55.0, 59.0)]),
            ("Robin heaven's door à 119 %", 95.0, 0.089, 1.50, (18.18, 21.62), [4.84, 4.33, 3.88, 3.48, 3.11, 2.79, 2.50, 2.24], &[(50.0, 44.0), (78.0, 62.0), (93.0, 71.0), (103.0, 76.0), (111.0, 80.0), (119.0, 83.0), (126.0, 86.0), (132.0, 88.0), (138.0, 89.0)]),
            ("Robin nair à 31 %", 95.0, 0.089, 1.50, (-0.74, 1.50), [1.00; 8], &[(-3.0, 5.0), (-5.0, 7.0), (-7.0, 7.0), (-9.0, 6.0), (-10.0, 2.0)]),
            ("Robin grab à 69 %", 95.0, 0.089, 1.50, (7.54, 8.49), [2.83, 2.58, 2.36, 2.16, 1.97, 1.80, 1.64, 1.50], &[(22.0, 19.0), (35.0, 25.0), (43.0, 27.0), (50.0, 29.0), (56.0, 29.0), (61.0, 29.0), (66.0, 29.0), (70.0, 28.0), (74.0, 26.0)]),
            ("Robin EWGF à 65 %", 95.0, 0.089, 1.50, (0.44, 11.76), [3.71, 3.35, 3.03, 2.74, 2.48, 2.24, 2.02, 1.83], &[(-5.0, 23.0), (-7.0, 27.0), (-8.0, 26.0), (-9.0, 25.0), (-10.0, 23.0), (-10.0, 20.0), (-11.0, 16.0), (-11.0, 13.0)]),
        ];
        let (mut sum, mut sum_old) = (0.0f32, 0.0f32);
        for &(name, weight, gravity, fall_speed, v, mags, real) in traces {
            let body = Body { weight, gravity, fall_speed, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 };
            let r0 = mags[0];
            let rate = |j: usize| if j < 8 { mags[j] } else { let r = mags[7] * 0.905f32.powi(j as i32 - 7); if r < 1.2 { 1.0 } else { r } };

            let vertical = is_vertical(v.0, v.1);
            let g0 = if r0 > 1.0 { 1e-6 } else if vertical { vertical_gravity(weight) } else { gravity };
            let mut fl = Flight::new(v.0 / r0, v.1 / r0 + g0, g0, &body, true, r0 > 1.0, 0.0);

            let (mut ks, mut kg) = ((v.0 * v.0 + v.1 * v.1).sqrt() / r0, 0.0f32);
            let (ux, uy) = (v.0 / (ks * r0), v.1 / (ks * r0));
            let cap_old = if vertical { VERTICAL_FALL_SPEED } else { fall_speed };
            let (mut x, mut y, mut yo) = (0.0f32, 0.0f32, 0.0f32);
            let (mut worst, mut worst_x, mut worst_old) = (0.0f32, 0.0f32, 0.0f32);
            for j in 1..=(real.len() * 4) {
                let r = rate(j);
                let (dx, dy) = fl.step(r);
                x += dx;
                y += dy;
                ks = (ks - LAUNCH_DECAY * r).max(0.0);
                kg = (kg + gravity * r).min(cap_old);
                yo += (uy * ks - kg) * r;
                let _ = ux;
                if j % 4 == 0 {
                    let (rx, ry) = real[j / 4 - 1];
                    worst = worst.max((y - ry).abs());
                    worst_x = worst_x.max((x.abs() - rx.abs()).abs());
                    worst_old = worst_old.max((yo - ry).abs());
                }
            }
            println!("{name} : écart max en hauteur {:.1} (ancien calcul {:.1}), en x {:.1}", worst, worst_old, worst_x);
            assert!(worst <= 4.6, "{name} : le vol simulé s'écarte du jeu de {:.1} unités", worst);
            if !name.contains("EWGF") { assert!(worst_x <= 9.0, "{name} : écart en x {:.1}", worst_x); }
            sum += worst;
            sum_old += worst_old;
        }
        let n = traces.len() as f32;
        println!("écart max moyen : {:.1} unités (ancien calcul : {:.1})", sum / n, sum_old / n);
        assert!(sum / n <= 2.6, "écart moyen {:.1}", sum / n);
        assert!(sum_old / n >= 3.0 * (sum / n), "le nouveau vol doit être nettement plus proche du jeu");
    }

    #[test]
    fn speed_up_matches_the_game() {

        for (nominal, game) in [(52u32, 2.83f32), (61, 3.62), (62, 3.71), (55, 3.01), (75, 4.84), (42, 1.95)] {
            let (r, _) = speed_up(nominal);
            assert!((r - game).abs() <= 0.12, "hitstun {nominal} : {r:.2} contre {game:.2} dans le jeu");
        }
        assert_eq!(speed_up(30).0, 1.0);

        for i in 0..40 { let r = rate_seq(3.62, 13, i); assert!(r == 1.0 || r >= 1.2); }

        assert!((read_hitstun(61) - 56.0).abs() <= 0.6, "EWGF : lu {}", read_hitstun(61));
        assert!((nominal_hitstun(56.0) - 61.0).abs() <= 0.6 && (nominal_hitstun(28.0) - 29.0).abs() < 0.01);
        let n = hitstun_frames(61);
        assert!((41..=43).contains(&n), "EWGF : libre {n} frames après son départ (jeu : 42)");
        let n2 = hitstun_frames_from(50.0, 3.01, rate_seq(3.01, 11, 1), 10);
        assert!((39..=41).contains(&n2), "bthrow à 83 % : libre {n2} frames après son départ (jeu : 40)");
        assert_eq!(hitstun_frames_from(28.0, 1.0, 1.0, 0), 28);
    }
}
