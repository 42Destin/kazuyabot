
use crate::brain::kz::cmd::{Cmd, Ctx};
use crate::input::BotInput;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Macro {

    pub cmd: String,

    pub ctx: String,

    pub frames: Vec<(u32, i8, i8, i8, i8)>,

    pub press: usize,

    #[serde(default)]
    pub from: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct MacroFile { #[serde(default)] macros: Vec<Macro> }

pub static TABLE: std::sync::RwLock<Vec<Macro>> = std::sync::RwLock::new(Vec::new());

const PATH: &str = "sd:/ultimate/kazuyabot/learned/kazuya_macros.toml";

pub const MAX_FRAMES: usize = 12;

fn seeds() -> Vec<Macro> {
    vec![Macro {
        cmd: Cmd::Ewgf.name().into(), ctx: Ctx::Walk.name().into(),
        frames: vec![(0, 57, -7, 0, 0), (0, 19, -73, 0, 0), (0, -10, -127, 0, 0), (0, -22, -125, 0, 0), (0, 0, -127, 0, 0),
                     (0, 53, -114, 0, 0), (0x201, 68, -105, 0, 0)],
        press: 6, from: "toi (labo, session 25)".into(),
    }]
}

pub fn load() {
    let mut v = std::fs::read_to_string(PATH).ok().and_then(|t| toml::from_str::<MacroFile>(&t).ok()).map(|f| f.macros).unwrap_or_default();
    for s in seeds() { if !v.iter().any(|m| m.cmd == s.cmd && m.ctx == s.ctx) { v.push(s); } }
    v.retain(|m| !m.frames.is_empty() && m.press < m.frames.len() && m.frames.len() <= MAX_FRAMES);
    crate::log!("[kazuyabot] macros : {}", if v.is_empty() { "aucune".to_string() } else {
        v.iter().map(|m| format!("{} ({}) {} f", m.cmd, m.ctx, m.frames.len())).collect::<Vec<_>>().join(", ") });
    if let Ok(mut t) = TABLE.write() { *t = v; }
}

pub fn save() {
    let v = TABLE.read().map(|t| t.clone()).unwrap_or_default();
    if let Ok(t) = toml::to_string(&MacroFile { macros: v }) { crate::log::write_async(PATH.to_string(), t); }
}

pub fn get(cmd: Cmd, ctx: Ctx) -> Option<(Vec<BotInput>, usize)> {
    let t = TABLE.read().ok()?;
    let m = t.iter().find(|m| m.cmd == cmd.name() && m.ctx == ctx.name())?;
    Some((m.frames.iter().map(|f| to_input(*f)).collect(), m.press))
}
pub fn exists(cmd: Cmd, ctx: Ctx) -> bool {
    TABLE.read().map_or(false, |t| t.iter().any(|m| m.cmd == cmd.name() && m.ctx == ctx.name()))
}

pub fn to_input(f: (u32, i8, i8, i8, i8)) -> BotInput {
    use crate::input::buttons::*;
    let (b, lx, ly, rx, ry) = f;
    BotInput { stick_x: lx, stick_y: ly, cstick_x: rx, cstick_y: ry, attack: b & ATTACK != 0, special: b & SPECIAL != 0, jump: b & JUMP != 0,
               shield: b & GUARD != 0, grab: b & CATCH != 0, raw: Some(b), smash: false }
}

pub fn set(m: Macro) {
    if let Ok(mut t) = TABLE.write() {
        t.retain(|x| !(x.cmd == m.cmd && x.ctx == m.ctx));
        t.push(m);
    }
}

pub fn cut(hist: &[(u32, i8, i8, i8, i8, u8)]) -> Option<(Vec<(u32, i8, i8, i8, i8)>, usize)> {
    if hist.is_empty() { return None; }
    let mut start = hist.len() - 1;
    while start > 0 && hist.len() - start < MAX_FRAMES {
        let d = hist[start - 1].5;
        if !matches!(d, 1 | 2 | 3 | 6) { break; }
        start -= 1;
    }
    let mut v: Vec<(u32, i8, i8, i8, i8, u8)> = hist[start..].to_vec();
    while v.len() >= 3 && v[0].5 == v[1].5 && v[0].0 == v[1].0 { v.remove(0); }
    if v.len() < 2 { return None; }
    let press = v.len() - 1;
    Some((v.into_iter().map(|f| (f.0, f.1, f.2, f.3, f.4)).collect(), press))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cuts_your_ewgf_from_the_lab() {

        let h: Vec<(u32, i8, i8, i8, i8, u8)> = vec![(0, 69, 101, 0, 0, 9), (0, 75, 39, 0, 0, 9), (0, 57, -7, 0, 0, 6), (0, 19, -73, 0, 0, 2),
            (0, -10, -127, 0, 0, 2), (0, -22, -125, 0, 0, 2), (0, 0, -127, 0, 0, 2), (0, 53, -114, 0, 0, 3), (0x201, 68, -105, 0, 0, 3)];
        let (f, press) = cut(&h).unwrap();
        assert_eq!(f.len(), 7);
        assert_eq!(press, 6);
        assert_eq!(f[0].1, 57);
        assert_eq!(f[6].0, 0x201);

        let h2: Vec<(u32, i8, i8, i8, i8, u8)> = vec![(0, 0, -127, 0, 0, 2); 9].into_iter()
            .chain([(0, 53, -114, 0, 0, 3), (0, 0, -127, 0, 0, 2), (0x201, 53, -114, 0, 0, 3)]).collect();
        let (f2, p2) = cut(&h2).unwrap();
        assert_eq!(f2.len(), 4);
        assert_eq!(p2, 3);

        let i = to_input(f[6]);
        assert_eq!(i.raw, Some(0x201));
        assert!(i.attack);
    }
}
