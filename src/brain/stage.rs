
use crate::brain::physics::BlastZones;
use crate::game_state::FighterSnapshot;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Platform {
    pub y: f32, pub x0: f32, pub x1: f32,

    #[serde(default)] pub vx: f32,
    #[serde(default)] pub vy: f32,
}

struct Known { id: i32, name: &'static str, edges: Option<(f32, f32)>, bz: Option<(f32, f32, f32, f32)> }
const KNOWN: [Known; 9] = [
    Known { id: 0x0, name: "Battlefield", edges: Some((-79.99, 79.99)), bz: Some((-240.0, 240.0, 192.0, -140.0)) },

    Known { id: 0x15B, name: "Small Battlefield", edges: None, bz: Some((-240.0, 240.0, 180.0, -140.0)) },
    Known { id: 0x3, name: "Final Destination", edges: Some((-80.0, 79.99)), bz: Some((-240.0, 240.0, 180.0, -140.0)) },
    Known { id: 0x5F, name: "Smashville", edges: Some((-69.05, 70.25)), bz: Some((-229.0, 230.0, 190.0, -115.0)) },
    Known { id: 0x101, name: "Town and City", edges: Some((-81.78, 83.22)), bz: Some((-230.0, 230.0, 195.0, -118.0)) },
    Known { id: 0x169, name: "Hollow Bastion", edges: None, bz: None },
    Known { id: 0xF2, name: "Kalos Pokémon League", edges: Some((-80.0, 80.0)), bz: Some((-245.0, 245.0, 192.0, -118.0)) },
    Known { id: 0x6B, name: "Pokémon Stadium 2", edges: Some((-93.78, 93.78)), bz: Some((-250.0, 250.0, 180.0, -125.0)) },
    Known { id: 0x2C, name: "Yoshi's Story", edges: None, bz: None },
];

pub fn known_name(id: i32) -> Option<&'static str> { KNOWN.iter().find(|k| k.id == id).map(|k| k.name) }

pub type Ray<'a> = &'a mut dyn FnMut(f32, f32, f32, f32, bool) -> Option<(f32, f32)>;

const SCAN_TOP: f32 = 140.0;
const SCAN_STEP: f32 = 3.0;
const SCAN_EVERY: u64 = 10;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Stage {
    pub id: i32,
    pub edge_left: f32,
    pub edge_right: f32,
    pub platforms: [Platform; 6],
    pub n_platforms: usize,
    pub bz_left: f32,
    pub bz_right: f32,
    pub bz_top: f32,
    pub bz_bottom: f32,

    #[serde(default)] pub plat_dy: f32,

    #[serde(skip)] pub scans: u32,
    #[serde(skip)] pub last_scan: u64,

    #[serde(skip)] pub rejected: Option<(f32, f32)>,
    #[serde(skip)] pub reject_logged: bool,
}

impl Stage {
    pub fn new(id: i32) -> Self {

        let mut s = Self { id, edge_left: -70.0, edge_right: 70.0, platforms: [Platform::default(); 6], n_platforms: 0,
               bz_left: -240.0, bz_right: 240.0, bz_top: 190.0, bz_bottom: -150.0, plat_dy: 0.0, scans: 0, last_scan: 0, rejected: None, reject_logged: false };
        s.apply_known();
        s
    }

    fn apply_known(&mut self) {
        let Some(k) = KNOWN.iter().find(|k| k.id == self.id) else { return };
        if let Some((l, r)) = k.edges { self.edge_left = l; self.edge_right = r; }
        if let Some((l, r, t, b)) = k.bz { self.bz_left = l; self.bz_right = r; self.bz_top = t; self.bz_bottom = b; }
    }
    fn bz_known(&self) -> bool { KNOWN.iter().any(|k| k.id == self.id && k.bz.is_some()) }

    fn path(id: i32) -> String { format!("sd:/ultimate/kazuyabot/stages/{}.toml", id) }

    pub fn load(id: i32) -> Self {
        let mut s: Self = std::fs::read_to_string(Self::path(id)).ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_else(|| Self::new(id));
        s.apply_known();
        s.sanitize();
        s
    }

    pub fn sanitize(&mut self) {
        let d = Self::new(self.id);
        if !(self.edge_left < -20.0 && self.edge_right > 20.0 && self.edge_right - self.edge_left < 400.0) {
            self.edge_left = d.edge_left; self.edge_right = d.edge_right;
        }
        if self.bz_left > self.edge_left - 100.0 || self.bz_left < -400.0 { self.bz_left = d.bz_left; }
        if self.bz_right < self.edge_right + 100.0 || self.bz_right > 400.0 { self.bz_right = d.bz_right; }
        if self.bz_top < 120.0 || self.bz_top > 320.0 { self.bz_top = d.bz_top; }
        if self.bz_bottom > -80.0 || self.bz_bottom < -300.0 { self.bz_bottom = d.bz_bottom; }
        if !(self.plat_dy.abs() < 6.0) { self.plat_dy = 0.0; }

        let mut kept = [Platform::default(); 6];
        let mut n = 0;
        for p in self.platforms[..self.n_platforms.min(6)].iter() {
            if p.x1 - p.x0 > 6.0 && p.y > 3.0 { kept[n] = *p; n += 1; }
        }
        self.platforms = kept;
        self.n_platforms = n;
    }

    pub fn save(&self) {
        if let Ok(s) = toml::to_string(self) { crate::log::write_async(Self::path(self.id), s); }
    }

    pub fn blast_zones(&self) -> BlastZones {
        BlastZones { left: self.bz_left, right: self.bz_right, top: self.bz_top, bottom: self.bz_bottom }
    }

    pub fn center(&self) -> f32 { (self.edge_left + self.edge_right) / 2.0 }
    pub fn width(&self) -> f32 { self.edge_right - self.edge_left }

    pub fn dist_to_edge(&self, x: f32) -> f32 {
        (x - self.edge_left).min(self.edge_right - x)
    }

    pub fn nearest_edge_dir(&self, x: f32) -> f32 {
        if x - self.edge_left < self.edge_right - x { -1.0 } else { 1.0 }
    }

    pub fn offstage(&self, x: f32, y: f32) -> bool {
        x < self.edge_left - 2.0 || x > self.edge_right + 2.0 || y < -8.0
    }

    pub fn observe(&mut self, f: &FighterSnapshot) {

        if self.scans > 0 {
            if f.grounded && f.pos_y > 3.0 && !f.at_ledge {
                let n = self.n_platforms.min(6);
                if let Some(p) = self.platforms[..n].iter()
                    .filter(|p| f.pos_x >= p.x0 - 2.0 && f.pos_x <= p.x1 + 2.0 && (p.y - f.pos_y).abs() < 6.0)
                    .min_by(|a, b| (a.y - f.pos_y).abs().total_cmp(&(b.y - f.pos_y).abs())) {
                    let d = p.y - f.pos_y;
                    self.plat_dy = if self.plat_dy == 0.0 { d } else { 0.9 * self.plat_dy + 0.1 * d };
                }
            }
            return;
        }
        if f.grounded && f.pos_y.abs() < 2.0 {
            self.edge_left = self.edge_left.min(f.pos_x);
            self.edge_right = self.edge_right.max(f.pos_x);
        }
        if f.at_ledge {

            if f.pos_x < 0.0 { self.edge_left = f.pos_x + 3.0; } else { self.edge_right = f.pos_x - 3.0; }
        }
        if f.grounded && f.pos_y > 5.0 {
            let n = self.n_platforms;
            let found = self.platforms[..n].iter().position(|p| (p.y - f.pos_y).abs() < 2.0 && f.pos_x > p.x0 - 30.0 && f.pos_x < p.x1 + 30.0);
            match found {
                Some(i) => { let p = &mut self.platforms[i]; p.x0 = p.x0.min(f.pos_x); p.x1 = p.x1.max(f.pos_x); }
                None if n < 6 => { self.platforms[n] = Platform { y: f.pos_y, x0: f.pos_x, x1: f.pos_x, vx: 0.0, vy: 0.0 }; self.n_platforms += 1; }
                None => {}
            }
        }
    }

    pub fn observe_death(&mut self, x: f32, y: f32) {
        if self.bz_known() { return; }
        let d = [(x - self.bz_left).abs(), (self.bz_right - x).abs(), (self.bz_top - y).abs(), (y - self.bz_bottom).abs()];
        let i = (0..4).min_by(|a, b| d[*a].total_cmp(&d[*b])).unwrap_or(0);
        match i {
            0 if x < self.edge_left - 100.0 => self.bz_left = x,
            1 if x > self.edge_right + 100.0 => self.bz_right = x,
            2 if y > 120.0 => self.bz_top = y,
            3 if y < -80.0 => self.bz_bottom = y,
            _ => {}
        }
        self.sanitize();
    }
}

impl Stage {

    pub fn wants_scan(&self, frame: u64) -> bool {
        if frame < self.last_scan || self.last_scan == 0 { return true; }
        frame >= self.last_scan + if self.scans == 0 { 30 } else { SCAN_EVERY }
    }

    pub fn scan(&mut self, ray: Ray, frame: u64) -> bool {
        self.last_scan = frame;
        let (lo, hi) = if self.scans == 0 { (-200.0, 200.0) } else { (self.edge_left - 60.0, self.edge_right + 60.0) };

        let mut cols: Vec<(f32, Option<f32>, Vec<f32>)> = Vec::with_capacity(140);
        let mut x = lo;
        while x <= hi {
            let solid = ray(x, SCAN_TOP, 0.0, -(SCAN_TOP + 80.0), false).map(|p| p.1);
            let floor = solid.unwrap_or(-80.0);
            let mut ys = Vec::new();
            let mut y = SCAN_TOP;
            for _ in 0..4 {
                if y <= floor + 1.0 { break; }
                match ray(x, y, 0.0, -(y - floor + 0.5), true) {
                    Some((_, hy)) if hy > floor + 1.0 => { ys.push(hy); y = hy - 0.6; }
                    _ => break,
                }
            }
            cols.push((x, solid, ys));
            x += SCAN_STEP;
        }

        let mut best: Option<(usize, usize)> = None;
        let mut i = 0;
        while i < cols.len() {
            if cols[i].1.map_or(false, |y| y.abs() < 20.0) {
                let a = i;
                while i + 1 < cols.len() && cols[i + 1].1.map_or(false, |y| y.abs() < 20.0) { i += 1; }
                if best.map_or(true, |(b0, b1)| i - a > b1 - b0) { best = Some((a, i)); }
            }
            i += 1;
        }
        let Some((a, b)) = best else { return false };
        let width = cols[b].0 - cols[a].0;
        if !(40.0..=320.0).contains(&width) { return false; }
        let y_main = cols[a].1.unwrap_or(0.0).max(cols[b].1.unwrap_or(0.0));

        let edge = |inside: f32, outside: f32, ray: &mut dyn FnMut(f32, f32, f32, f32, bool) -> Option<(f32, f32)>| -> f32 {
            let (mut i, mut o) = (inside, outside);
            for _ in 0..6 {
                let m = (i + o) / 2.0;
                if ray(m, y_main + 15.0, 0.0, -30.0, false).map_or(false, |p| (p.1 - y_main).abs() < 6.0) { i = m; } else { o = m; }
            }
            i
        };
        let left = edge(cols[a].0, cols[a].0 - SCAN_STEP, ray);
        let right = edge(cols[b].0, cols[b].0 + SCAN_STEP, ray);

        if !(left < -10.0 && right > 10.0) { self.rejected = Some((left, right)); return false; }
        if let Some((kl, kr)) = KNOWN.iter().find(|k| k.id == self.id).and_then(|k| k.edges) {
            if (left - kl).abs() > 8.0 || (right - kr).abs() > 8.0 { self.rejected = Some((left, right)); return false; }
        }

        let mut pts: Vec<(f32, f32)> = Vec::new();
        for (x, solid, ys) in &cols {
            for y in ys { pts.push((*x, *y)); }
            if let Some(y) = solid { if *y > y_main + 4.0 { pts.push((*x, *y)); } }
        }
        pts.sort_by(|p, q| p.1.total_cmp(&q.1).then(p.0.total_cmp(&q.0)));
        let mut segs: Vec<Platform> = Vec::new();
        for (x, y) in pts {
            if y <= y_main + 4.0 { continue; }
            match segs.iter_mut().find(|s| (s.y - y).abs() < 2.5 && x <= s.x1 + SCAN_STEP * 1.5 && x >= s.x0 - SCAN_STEP * 1.5) {
                Some(s) => { s.x0 = s.x0.min(x); s.x1 = s.x1.max(x); s.y = s.y.max(y); }
                None => segs.push(Platform { y, x0: x, x1: x, vx: 0.0, vy: 0.0 }),
            }
        }

        let mut merged = true;
        while merged {
            merged = false;
            'outer: for i in 0..segs.len() {
                for j in (i + 1)..segs.len() {
                    let (a, b) = (segs[i], segs[j]);
                    if (a.y - b.y).abs() < 2.5 && a.x0 <= b.x1 + SCAN_STEP * 1.5 && b.x0 <= a.x1 + SCAN_STEP * 1.5 {
                        segs[i] = Platform { y: a.y.max(b.y), x0: a.x0.min(b.x0), x1: a.x1.max(b.x1), vx: 0.0, vy: 0.0 };
                        segs.remove(j);
                        merged = true;
                        break 'outer;
                    }
                }
            }
        }

        for sg in segs.iter_mut() {
            let on = |x: f32, ray: &mut dyn FnMut(f32, f32, f32, f32, bool) -> Option<(f32, f32)>| ray(x, sg.y + 2.0, 0.0, -4.0, true).map_or(false, |p| (p.1 - sg.y).abs() < 2.5);
            let (mut i, mut o) = (sg.x0, sg.x0 - SCAN_STEP);
            for _ in 0..4 { let m = (i + o) / 2.0; if on(m, ray) { i = m; } else { o = m; } }
            let x0 = i;
            let (mut i, mut o) = (sg.x1, sg.x1 + SCAN_STEP);
            for _ in 0..4 { let m = (i + o) / 2.0; if on(m, ray) { i = m; } else { o = m; } }
            sg.x0 = x0; sg.x1 = i;
        }
        segs.retain(|p| p.x1 - p.x0 > 6.0);
        segs.sort_by(|p, q| (q.x1 - q.x0).total_cmp(&(p.x1 - p.x0)));
        segs.truncate(6);

        let dt = if self.scans == 0 { 0.0 } else { SCAN_EVERY as f32 };
        for sg in segs.iter_mut() {
            let c = (sg.x0 + sg.x1) / 2.0;
            let prev = self.platforms[..self.n_platforms.min(6)].iter()
                .filter(|p| (p.y - sg.y).abs() < 8.0 && (((p.x0 + p.x1) / 2.0) - c).abs() < 25.0 && ((p.x1 - p.x0) - (sg.x1 - sg.x0)).abs() < 8.0)
                .min_by(|p, q| (((p.x0 + p.x1) / 2.0 - c).abs()).total_cmp(&(((q.x0 + q.x1) / 2.0 - c).abs())));
            if let (Some(p), true) = (prev, dt > 0.0) {
                let vx = (c - (p.x0 + p.x1) / 2.0) / dt;
                let vy = (sg.y - p.y) / dt;
                sg.vx = if vx.abs() < 0.02 { 0.0 } else { 0.5 * vx + 0.5 * p.vx };
                sg.vy = if vy.abs() < 0.02 { 0.0 } else { 0.5 * vy + 0.5 * p.vy };
            }
        }
        self.edge_left = left;
        self.edge_right = right;
        self.platforms = [Platform::default(); 6];
        self.n_platforms = segs.len();
        for (i, p) in segs.into_iter().enumerate() { self.platforms[i] = p; }
        self.scans += 1;
        true
    }

    pub fn describe(&self) -> String {
        let mut out = format!("sol {:.1} .. {:.1}", self.edge_left, self.edge_right);
        for p in &self.platforms[..self.n_platforms.min(6)] {
            out += &format!(" | plateforme y {:.1} x {:.1} .. {:.1}", p.y, p.x0, p.x1);
            if p.vx != 0.0 || p.vy != 0.0 { out += &format!(" (bouge {:+.2} / {:+.2} par frame)", p.vx, p.vy); }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bf(shift: f32) -> impl FnMut(f32, f32, f32, f32, bool) -> Option<(f32, f32)> {
        move |x, y, _dx, dy, plat| {
            let mut hits: Vec<f32> = Vec::new();
            if (-80.0..=80.0).contains(&x) { hits.push(0.0); }
            if plat {
                for (py, x0, x1) in [(27.0, -55.0 + shift, -20.0 + shift), (27.0, 20.0, 55.0), (54.0, -18.0, 18.0)] {
                    if x >= x0 && x <= x1 { hits.push(py); }
                }
            }
            hits.into_iter().filter(|h| *h <= y && *h >= y + dy).fold(None, |a: Option<f32>, h| Some(a.map_or(h, |v| v.max(h)))).map(|h| (x, h))
        }
    }
    #[test]
    fn scan_merges_an_uneven_platform() {

        let mut s = Stage::new(0x6B);
        let mut r = |x: f32, y: f32, _dx: f32, dy: f32, plat: bool| -> Option<(f32, f32)> {
            let mut hits: Vec<f32> = Vec::new();
            if (-94.0..=94.0).contains(&x) { hits.push(0.0); }
            if plat && (25.0..=56.0).contains(&x) { hits.push(if x < 38.0 { 28.2 } else { 28.0 }); }
            hits.into_iter().filter(|h| *h <= y && *h >= y + dy).fold(None, |a: Option<f32>, h| Some(a.map_or(h, |v| v.max(h)))).map(|h| (x, h))
        };
        assert!(s.scan(&mut r, 1));
        println!("{}", s.describe());
        assert_eq!(s.n_platforms, 1);
    }
    #[test]
    fn v51_scan_rejects_a_floor_that_is_not_the_stage() {

        let mut s = Stage::new(0xF2);
        let mut r = |x: f32, y: f32, _dx: f32, dy: f32, _plat: bool| -> Option<(f32, f32)> {
            let mut hits: Vec<f32> = Vec::new();
            if (-188.0..=-62.0).contains(&x) || (-25.0..=25.0).contains(&x) { hits.push(0.0); }
            if (-97.0..=-25.5).contains(&x) || (25.5..=97.0).contains(&x) { hits.push(31.1); }
            hits.into_iter().filter(|h| *h <= y && *h >= y + dy).fold(None, |a: Option<f32>, h| Some(a.map_or(h, |v| v.max(h)))).map(|h| (x, h))
        };
        assert!(!s.scan(&mut r, 1), "lecture refusée");
        assert_eq!(s.scans, 0);
        assert!((s.edge_left + 80.0).abs() < 0.1 && (s.edge_right - 80.0).abs() < 0.1, "rebords connus gardés : {} .. {}", s.edge_left, s.edge_right);
        assert_eq!(s.n_platforms, 0);
        assert!(s.rejected.is_some());

        assert!(!s.wants_scan(2) && !s.wants_scan(20) && s.wants_scan(31));
    }
    #[test]
    fn v51_platform_height_follows_where_fighters_stand() {

        let mut s = Stage::new(0x169);
        let mut r = |x: f32, y: f32, _dx: f32, dy: f32, plat: bool| -> Option<(f32, f32)> {
            let mut hits: Vec<f32> = Vec::new();
            if (-80.0..=80.0).contains(&x) { hits.push(0.0); }
            if plat && (-23.9..=23.9).contains(&x) { hits.push(26.1); }
            hits.into_iter().filter(|h| *h <= y && *h >= y + dy).fold(None, |a: Option<f32>, h| Some(a.map_or(h, |v| v.max(h)))).map(|h| (x, h))
        };
        assert!(s.scan(&mut r, 1));
        assert_eq!(s.n_platforms, 1);
        let f = FighterSnapshot { pos_x: 3.0, pos_y: 25.2, grounded: true, valid: true, ..Default::default() };
        s.observe(&f);
        assert!((s.plat_dy - 0.9).abs() < 0.05, "écart appris : {}", s.plat_dy);
    }
    #[test]
    fn scan_reads_floor_ledges_and_platforms() {
        let mut s = Stage::new(0x0);
        let mut r = bf(0.0);
        assert!(s.scan(&mut r, 1));
        println!("{}", s.describe());
        assert!((s.edge_left + 80.0).abs() < 0.2 && (s.edge_right - 80.0).abs() < 0.2);
        assert_eq!(s.n_platforms, 3);
        let top = s.platforms.iter().find(|p| (p.y - 54.0).abs() < 0.1).expect("plateforme du haut");
        assert!((top.x0 + 18.0).abs() < 0.5 && (top.x1 - 18.0).abs() < 0.5, "{:?}", top);

        let mut r2 = bf(3.0);
        assert!(s.scan(&mut r2, 11));
        println!("{}", s.describe());
        let left = s.platforms.iter().find(|p| (p.y - 27.0).abs() < 0.1 && p.x1 < 0.0 + 5.0).unwrap();
        assert!(left.vx > 0.1, "vitesse mesurée : {:?}", left);
    }
}
