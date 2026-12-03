
use crate::brain::physics::{self, BlastZones, Body};
use std::sync::atomic::{AtomicU32, Ordering};

static FLIGHT_SX: AtomicU32 = AtomicU32::new(0x3f80_0000);
static FLIGHT_SY: AtomicU32 = AtomicU32::new(0x3f80_0000);
pub fn set_flight_fix(sx: f32, sy: f32) { FLIGHT_SX.store(sx.to_bits(), Ordering::Relaxed); FLIGHT_SY.store(sy.to_bits(), Ordering::Relaxed); }
pub fn flight_fix() -> (f32, f32) { (f32::from_bits(FLIGHT_SX.load(Ordering::Relaxed)), f32::from_bits(FLIGHT_SY.load(Ordering::Relaxed))) }

pub const HORIZON: usize = 70;

#[derive(Clone, Copy, Debug)]
pub struct OppState {
    pub x: f32, pub y: f32, pub vx: f32, pub vy: f32,
    pub grounded: bool,
    pub percent: f32,

    pub actionable_in: u32,
    pub body: Body,

    pub lands_untechable: bool,

    pub in_move: bool,

    pub lying: bool,

    pub rate: f32, pub rate_t: u32,

    pub frozen: u32,

    pub no_para: u32,

    pub grav: f32,

    pub cap: f32,
}

pub const NO_PARA_FRAMES: u32 = 60;

impl OppState {

    pub fn para_ok_at(&self, t: u32) -> bool { self.no_para <= t }

    pub fn para_ok(&self) -> bool { self.no_para == 0 }

    pub fn set_flight_from_read(&mut self, speed_x: f32, speed_y: f32, r: f32, grav: f32, cap: f32) {
        let r = r.max(1.0);
        self.vx = speed_x / r;
        self.vy = speed_y / r + grav;
        self.grav = if grav == 0.0 { 1e-6 } else { grav };
        self.cap = cap;
    }
}

pub struct World {
    pub edges: (f32, f32),
    pub bz: BlastZones,

    pub plats: [(f32, f32, f32); 4],
    pub n_plats: usize,
}

pub const FLOOR_TOL: f32 = 1.5;

impl World {

    pub fn floor_at(&self, x: f32, y_from: f32) -> Option<f32> {
        let mut best: Option<f32> = if x > self.edges.0 && x < self.edges.1 && y_from >= -0.5 { Some(0.0) } else { None };
        for &(py, x0, x1) in &self.plats[..self.n_plats.min(4)] {
            if x >= x0 - 3.0 && x <= x1 + 3.0 && y_from >= py - 0.5 && best.map_or(true, |b| py > b) { best = Some(py); }
        }
        best
    }

    pub fn on_floor(&self, x: f32, y: f32) -> bool {
        self.floor_at(x, y + FLOOR_TOL).map_or(false, |f| (y - f).abs() < FLOOR_TOL)
    }

    pub fn stand(&mut self, x: f32, y: f32) {
        if y <= 3.0 { return; }
        let n = self.n_plats.min(4);
        let mut best: Option<usize> = None;
        for (i, p) in self.plats[..n].iter().enumerate() {
            if x >= p.1 - 4.0 && x <= p.2 + 4.0 && (p.0 - y).abs() < 6.0 && best.map_or(true, |b| (p.0 - y).abs() < (self.plats[b].0 - y).abs()) { best = Some(i); }
        }
        match best {
            Some(i) => { let p = &mut self.plats[i]; p.0 = y; p.1 = p.1.min(x); p.2 = p.2.max(x); }
            None => {
                let slot = if n < 4 { self.n_plats = n + 1; n } else { 3 };
                self.plats[slot] = (y, x - 15.0, x + 15.0);
            }
        }
    }
}

pub type OppPath = [(f32, f32); HORIZON];

pub fn rate_at(o: &OppState, i: u32) -> f32 { physics::rate_seq(o.rate, o.rate_t, i) }

fn flight_of(o: &OppState) -> physics::Flight {
    physics::Flight::new(o.vx, o.vy, o.grav, &o.body, o.actionable_in > 0, o.rate > 1.0, o.cap)
}

pub fn flight_after(o: &OppState, n: u32) -> (f32, f32, f32, f32) {
    let mut fl = flight_of(o);
    for i in 0..n { fl.step(rate_at(o, i)); }
    (fl.ux * fl.speed, fl.uy * fl.speed, if fl.grav == 0.0 { 1e-6 } else { fl.grav }, fl.cap)
}

pub fn opp_path(o: &OppState, w: &World) -> (OppPath, Option<u32>) {
    if o.frozen > 0 {

        let f = (o.frozen as usize).min(HORIZON);
        let (rest, land) = opp_path(&OppState { frozen: 0, ..*o }, w);
        let mut p = [(o.x, o.y); HORIZON];
        p[f..].copy_from_slice(&rest[..HORIZON - f]);
        return (p, land.map(|l| l + f as u32).filter(|l| (*l as usize) < HORIZON));
    }
    let mut p = [(o.x, o.y); HORIZON];
    if o.grounded {

        let (mut x, mut vx) = (o.x, o.vx);
        for pt in p.iter_mut() {
            vx = if vx.abs() <= 0.1 { 0.0 } else { vx - 0.1 * vx.signum() };
            x += vx;
            *pt = (x, o.y);
        }
        return (p, None);
    }
    if o.in_move {

        let (mut x, mut y, mut vy) = (o.x, o.y, o.vy);
        let mut landed: Option<u32> = None;
        for (i, pt) in p.iter_mut().enumerate() {
            if landed.is_none() {
                vy = (vy - o.body.gravity).max(-o.body.fall_speed);
                let (nx, ny) = (x + o.vx, y + vy);
                if vy < 0.0 {
                    if let Some(fl) = w.floor_at(nx, y) { if ny <= fl { x = nx; y = fl; landed = Some(i as u32 + 1); *pt = (x, y); continue; } }
                }
                x = nx; y = ny;
            }
            *pt = (x, y);
        }
        return (p, landed);
    }
    let (mut x, mut y) = (o.x, o.y);

    let mut fl = flight_of(o);
    let mut landed: Option<u32> = None;
    let (sx, sy) = flight_fix();
    for (i, pt) in p.iter_mut().enumerate() {
        if landed.is_some() { *pt = (x, y); continue; }
        let (dx, dy) = fl.step(rate_at(o, i as u32));
        let (dx, dy) = (dx * sx, if dy > 0.0 { dy * sy } else { dy });
        let (nx, ny) = (x + dx, y + dy);

        if ny < y {
            if let Some(fl) = w.floor_at(nx, y) {
                if ny <= fl { x = nx; y = fl; landed = Some(i as u32); *pt = (x, y); continue; }
            }
        }
        x = nx; y = ny;
        *pt = (x, y);
    }
    (p, landed)
}
