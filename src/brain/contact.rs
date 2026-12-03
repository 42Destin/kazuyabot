
use crate::game_state::FighterSnapshot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface { Floor, Wall, Ceil }

impl Surface {
    pub fn name(self) -> &'static str { match self { Surface::Floor => "sol", Surface::Wall => "mur", Surface::Ceil => "plafond" } }
}

#[derive(Clone, Copy, Debug)]
pub struct Contact { pub at: u64, pub kind: Surface, pub x: f32, pub y: f32, pub nx: f32 }

#[derive(Clone, Debug, Default)]
pub struct Path { pub at0: u64, pub pts: Vec<(f32, f32)>, pub from_ground: bool }

const FEET: f32 = 1.0;
const MID: f32 = 8.0;
const HEAD: f32 = 15.0;

const HALF_W: f32 = 4.0;

pub const HORIZON: usize = 24;

pub type Ray<'a> = &'a mut dyn FnMut(f32, f32, f32, f32, bool) -> Option<(f32, f32, f32, f32)>;

pub fn find(path: &Path, ray: Ray) -> Option<Contact> {
    let down = path.pts.len() > 1 && path.pts[1].1 - path.pts[0].1 < -0.2;
    for i in 1..path.pts.len() {
        let (x0, y0) = path.pts[i - 1];
        let (x1, y1) = path.pts[i];
        let (dx, dy) = (x1 - x0, y1 - y0);
        let at = path.at0 + i as u64;

        if dy < -0.01 && !(path.from_ground && !down && i <= 3) {
            if let Some((hx, hy, nx, ny)) = ray(x0, y0 + FEET, dx, dy - FEET - 0.2, true) {
                if ny > 0.4 { return Some(Contact { at, kind: Surface::Floor, x: hx, y: hy, nx }); }
            }
        }

        if dy > 0.01 {
            if let Some((hx, hy, nx, ny)) = ray(x0, y0 + HEAD - FEET, dx, dy + FEET + 0.2, false) {
                if ny < -0.4 { return Some(Contact { at, kind: Surface::Ceil, x: hx, y: hy, nx }); }
            }
        }

        if dx.abs() > 0.01 {
            if let Some((hx, hy, nx, ny)) = ray(x0, y0 + MID, dx + dx.signum() * HALF_W, dy, false) {
                if nx.abs() > 0.6 && ny.abs() < 0.8 { return Some(Contact { at, kind: Surface::Wall, x: hx, y: hy, nx }); }
            }
        }
    }
    None
}

#[derive(Default)]
pub struct Tracker {
    last: Option<(u64, f32, f32)>,
    prev: Option<(u64, f32, f32)>,

    launch_at: Option<u64>,
    was_hitlag: bool,

    pub hitlag_path: Option<Path>,

    pub contact: Option<Contact>,
}

impl Tracker {

    pub fn observe(&mut self, f: u64, p: &FighterSnapshot) {
        match self.last {
            Some((lf, _, _)) if lf == f => { self.last = Some((f, p.pos_x, p.pos_y)); }
            _ => { self.prev = self.last; self.last = Some((f, p.pos_x, p.pos_y)); }
        }

        let flying = (!p.grounded || p.in_hitlag) && (p.in_hitstun() || p.is_tumbling());
        if !flying { self.launch_at = None; self.hitlag_path = None; }
        else if p.in_hitlag { self.launch_at = None; }
        else if self.launch_at.is_none() || self.was_hitlag { self.launch_at = Some(f); }
        self.was_hitlag = p.in_hitlag;
    }

    pub fn velocity(&self) -> Option<(f32, f32)> {
        let ((f1, x1, y1), (f0, x0, y0)) = (self.last?, self.prev?);
        if f1 != f0 + 1 { return None; }
        let (vx, vy) = (x1 - x0, y1 - y0);

        (vx.abs() < 12.0 && vy.abs() < 12.0).then_some((vx, vy))
    }

    pub fn flight_path(&self, f: u64, p: &FighterSnapshot, g: f32, cap: f32) -> Option<Path> {
        let (vx, vy) = self.velocity()?;
        let n = f.saturating_sub(self.launch_at.unwrap_or(f)) as f32;
        Some(flight(f, (p.pos_x, p.pos_y), (vx, vy), n, g, cap))
    }
}

pub fn flight(at0: u64, pos: (f32, f32), v: (f32, f32), n: f32, g: f32, cap: f32) -> Path {
    let mut grav = -(g * n).min(cap);
    let (kx, ky) = (v.0, v.1 - grav);
    let s0 = (kx * kx + ky * ky).sqrt();
    let (ux, uy) = if s0 > 1e-4 { (kx / s0, ky / s0) } else { (0.0, 0.0) };
    let mut s = s0;
    let (mut x, mut y) = pos;
    let mut pts = Vec::with_capacity(HORIZON + 1);
    pts.push((x, y));
    for _ in 0..HORIZON {
        s = (s - crate::brain::physics::LAUNCH_DECAY).max(0.0);
        grav = (grav - g).max(-cap);
        x += ux * s;
        y += uy * s + grav;
        pts.push((x, y));
    }
    Path { at0, pts, from_ground: false }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn test_ray(x: f32, y: f32, dx: f32, dy: f32, plat: bool) -> Option<(f32, f32, f32, f32)> {

        let segs: [(f32, f32, f32, f32, f32, f32, bool); 5] = [
            (-60.0, 0.0, 60.0, 0.0, 0.0, 1.0, false),
            (-60.0, 0.0, -60.0, -40.0, -1.0, 0.0, false),
            (60.0, 0.0, 60.0, -40.0, 1.0, 0.0, false),
            (-60.0, -40.0, 60.0, -40.0, 0.0, -1.0, false),
            (-20.0, 30.0, 20.0, 30.0, 0.0, 1.0, true),
        ];
        let mut best: Option<(f32, (f32, f32, f32, f32))> = None;
        for (ax, ay, bx, by, nx, ny, pass) in segs {
            if pass && !plat { continue; }

            let (ex, ey) = (bx - ax, by - ay);
            let den = dx * ey - dy * ex;
            if den.abs() < 1e-6 { continue; }
            let t = ((ax - x) * ey - (ay - y) * ex) / den;
            let u = ((ax - x) * dy - (ay - y) * dx) / den;
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) && best.map_or(true, |b| t < b.0) {
                best = Some((t, (x + t * dx, y + t * dy, nx, ny)));
            }
        }
        best.map(|b| b.1)
    }

    #[test]
    fn finds_the_floor_frame() {

        let p = Path { from_ground: false, at0: 100, pts: (0..=12).map(|i| (0.0, 10.0 - 1.5 * i as f32)).collect() };
        let c = find(&p, &mut test_ray).expect("sol");
        assert_eq!(c.kind, Surface::Floor);
        assert_eq!(c.at, 107);
    }

    #[test]
    fn finds_the_wall_of_a_stage_spike() {

        let p = Path { from_ground: false, at0: 0, pts: (0..=12).map(|i| (-80.0 + 3.0 * i as f32, -15.0 - 0.3 * i as f32)).collect() };
        let c = find(&p, &mut test_ray).expect("mur");
        assert_eq!(c.kind, Surface::Wall);
        assert!(c.nx < 0.0, "mur tourné vers la gauche");

        assert_eq!(c.at, 6);
    }

    #[test]
    fn finds_the_ceiling_under_the_stage() {

        let p = Path { from_ground: false, at0: 0, pts: (0..=12).map(|i| (0.0, -70.0 + 3.0 * i as f32)).collect() };
        let c = find(&p, &mut test_ray).expect("plafond");
        assert_eq!(c.kind, Surface::Ceil);
        assert_eq!(c.at, 5, "tête à -55 + 15 = -40 à la frame 5");
    }

    #[test]
    fn platforms_count_only_from_above() {

        let mut pts: Vec<(f32, f32)> = (0..=8).map(|i| (0.0, 20.0 + 3.0 * i as f32)).collect();
        pts.extend((1..=8).map(|i| (0.0, 44.0 - 2.0 * i as f32)));
        let p = Path { at0: 0, pts, from_ground: false };
        let c = find(&p, &mut test_ray).expect("plateforme");
        assert_eq!(c.kind, Surface::Floor);
        assert!((c.y - 30.0).abs() < 0.01);
        assert_eq!(c.at, 15, "44 - 2 x 7 = 30 : pieds sous 31 à la 7e frame de descente");
    }

    #[test]
    fn ground_under_the_feet_is_not_a_contact() {

        let flat: Vec<(f32, f32)> = (0..=10).map(|i| (2.0 * i as f32, 0.6 - 0.05 * (i * i) as f32)).collect();
        assert!(find(&Path { at0: 0, pts: flat.clone(), from_ground: true }, &mut test_ray).map_or(true, |c| c.at > 3));
        let spike: Vec<(f32, f32)> = (0..=10).map(|i| (0.0, 0.5 - 1.5 * i as f32)).collect();
        assert_eq!(find(&Path { at0: 0, pts: spike, from_ground: true }, &mut test_ray).map(|c| c.at), Some(1));
    }
    #[test]
    fn flight_model_matches_decay_and_gravity() {

        let g = 0.108;
        let v = (0.0, 3.0 - 5.0 * g);
        let p = flight(0, (0.0, 0.0), v, 5.0, g, 1.7);
        let (_, y1) = p.pts[1];
        let expect = (3.0 - crate::brain::physics::LAUNCH_DECAY) - 6.0 * g;
        assert!((y1 - expect).abs() < 1e-4, "{} vs {}", y1, expect);

        let p = flight(0, (0.0, 0.0), (0.0, 1.5 - 5.0 * g), 5.0, g, 1.7);
        assert!(p.pts.windows(2).any(|w| w[1].1 < w[0].1));
    }
}
