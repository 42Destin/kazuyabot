
pub const SAKURAI: f32 = 361.0;

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub damage: f32,
    pub angle: f32,
    pub bkb: f32,
    pub kbg: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Rect { pub x0: f32, pub x1: f32, pub y0: f32, pub y1: f32 }

pub const TILT: i8 = 54;
