
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, Default)]
pub struct Proj {

    pub id: u32,

    pub kind: i32,
    pub x: f32,
    pub y: f32,

    pub vx: f32,
    pub vy: f32,

    pub ay: f32,

    pub owner: u32,

    pub hitbox: bool,

    pub age: u32,
}

#[derive(Clone, Copy)]
struct Entry { p: Proj, seen_at: u64 }

static STORE: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

pub fn observe(id: u32, kind: i32, x: f32, y: f32, owner: u32, hitbox: bool, now: u64) {
    let Ok(mut v) = STORE.lock() else { return };
    if let Some(e) = v.iter_mut().find(|e| e.p.id == id) {
        let dt = now.saturating_sub(e.seen_at);
        if dt == 0 { e.p.hitbox |= hitbox; return; }
        let k = dt as f32;
        let (vx, vy) = ((x - e.p.x) / k, (y - e.p.y) / k);

        if e.p.age >= 1 { e.p.ay = 0.6 * e.p.ay + 0.4 * ((vy - e.p.vy) / k); }

        if (x - e.p.x).abs() > 60.0 || (y - e.p.y).abs() > 60.0 {
            e.p = Proj { id, kind, x, y, owner, hitbox, ..Default::default() };
        } else {
            e.p.vx = vx; e.p.vy = vy; e.p.x = x; e.p.y = y; e.p.hitbox = hitbox; e.p.kind = kind; e.p.owner = owner;
            e.p.age = e.p.age.saturating_add(dt as u32);
        }
        e.seen_at = now;
    } else {
        if v.len() >= 48 { v.remove(0); }
        v.push(Entry { p: Proj { id, kind, x, y, owner, hitbox, ..Default::default() }, seen_at: now });
    }
}

pub fn current(now: u64) -> Vec<Proj> {
    let Ok(mut v) = STORE.lock() else { return Vec::new() };
    v.retain(|e| now <= e.seen_at + 2);
    v.iter().map(|e| e.p).collect()
}

pub fn predict(p: &Proj, t: u32) -> (f32, f32) {
    let t = t as f32;
    (p.x + p.vx * t, p.y + p.vy * t + 0.5 * p.ay * t * t)
}

pub fn first_contact(p: &Proj, max: u32, x0: f32, x1: f32, y0: f32, y1: f32, r: f32) -> Option<u32> {
    (1..=max).find(|t| {
        let (x, y) = predict(p, *t);
        x + r >= x0 && x - r <= x1 && y + r >= y0 && y - r <= y1
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tracks_speed_and_predicts_contact() {
        observe(77, 5, 100.0, 10.0, 3, true, 1);
        observe(77, 5, 98.0, 10.0, 3, true, 2);
        observe(77, 5, 96.0, 10.0, 3, true, 3);
        let p = current(3).into_iter().find(|p| p.id == 77).unwrap();
        assert!((p.vx + 2.0).abs() < 0.01);

        let t = first_contact(&p, 60, -5.0, 5.0, 0.0, 20.0, 3.0).unwrap();
        assert!((40..=46).contains(&t), "{t}");
        assert!(current(10).iter().all(|p| p.id != 77), "disparu");
    }
}
