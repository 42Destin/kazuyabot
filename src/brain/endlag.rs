
use crate::game_state::FighterSnapshot;

#[derive(Default)]
pub struct EndlagLearner {
    prev_motion: u64,
    prev_can_act: bool,

    prev_lag: u32,

    table: Vec<(u64, f32)>,

    fiche: Option<&'static str>,
    new_entries: u32,
}

const DIR: &str = "sd:/ultimate/kazuyabot/learned";

impl EndlagLearner {
    pub fn reset(&mut self) { *self = Self::default(); }

    pub fn load(fiche: &'static str) -> Self {
        let mut l = Self { fiche: Some(fiche), ..Self::default() };
        if let Ok(txt) = std::fs::read_to_string(format!("{DIR}/endlag_{fiche}.txt")) {
            l.table = parse(&txt);
            crate::log!("[kazuyabot] fins de lag de {} : {} coups connus (sessions précédentes)", fiche, l.table.len());
        }
        l
    }

    pub fn save(&mut self) {
        let Some(f) = self.fiche else { return };
        if self.new_entries == 0 { return; }
        self.new_entries = 0;
        crate::log::write_async(format!("{DIR}/endlag_{f}.txt"), format(&self.table));
    }

    pub fn observe(&mut self, o: &mut FighterSnapshot) {
        if o.motion == self.prev_motion && !self.prev_can_act && o.can_act && self.prev_lag > 0 {
            match self.table.iter_mut().find(|e| e.0 == o.motion) {
                Some(e) => if o.motion_frame < e.1 { e.1 = o.motion_frame; self.new_entries += 1; },
                None => if self.table.len() < 512 { self.table.push((o.motion, o.motion_frame)); self.new_entries += 1; },
            }
        }
        self.prev_motion = o.motion;
        self.prev_can_act = o.can_act;
        self.prev_lag = o.lag_left;
        if o.lag_left == 0 { o.lag_sure = true; return; }
        if o.can_act { o.lag_left = 0; o.lag_sure = true; return; }
        if let Some(e) = self.table.iter().find(|e| e.0 == o.motion) {

            let r = if o.motion_rate > 0.05 { o.motion_rate } else { 1.0 };
            o.lag_left = o.lag_left.min(((e.1 - o.motion_frame).max(0.0) / r).ceil() as u32);
            o.lag_sure = true;
        }
    }

    pub fn known(&self) -> usize { self.table.len() }
}

fn parse(txt: &str) -> Vec<(u64, f32)> {
    txt.lines().filter_map(|l| {
        let mut it = l.split_whitespace();
        let m = u64::from_str_radix(it.next()?.trim_start_matches("0x"), 16).ok()?;
        let f = it.next()?.parse::<f32>().ok()?;
        (f >= 0.0 && f < 400.0).then_some((m, f))
    }).take(512).collect()
}

fn format(t: &[(u64, f32)]) -> String {
    let mut s = String::from("# Fins de lag apprises (animation, frame d'animation où il peut agir). Généré par le bot.\n");
    for (m, f) in t { s.push_str(&format!("{:#x} {}\n", m, f)); }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn learns_cancel_frame() {
        let mut l = EndlagLearner::default();
        let mut o = FighterSnapshot { motion: 77, motion_frame: 20.0, lag_left: 30, can_act: false, valid: true, ..Default::default() };
        l.observe(&mut o);
        assert_eq!(o.lag_left, 30, "rien d'appris encore");

        let mut o2 = FighterSnapshot { motion: 77, motion_frame: 25.0, lag_left: 0, can_act: true, valid: true, ..Default::default() };
        l.observe(&mut o2);
        assert_eq!(o2.lag_left, 0, "il peut agir : plus de lag");

        let mut o3 = FighterSnapshot { motion: 1, ..Default::default() };
        l.observe(&mut o3);
        let mut o4 = FighterSnapshot { motion: 77, motion_frame: 10.0, lag_left: 40, can_act: false, valid: true, ..Default::default() };
        l.observe(&mut o4);
        assert_eq!(o4.lag_left, 15, "fenêtre réelle : jusqu'à la frame 25");
        assert!(o4.lag_sure);
    }
    #[test]
    fn table_round_trip() {
        let t = vec![(0x9055b74c4u64, 22.0f32), (0x12b6d89003, 41.5)];
        assert_eq!(parse(&format(&t)), t);
        assert!(parse("n'importe quoi\n0xzz 3\n").is_empty());
    }
}
