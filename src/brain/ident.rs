
pub const HIST: usize = 16;

#[derive(Clone, Copy, Default)]
struct Seen { kind: i32, cpu: Option<bool>, last: u64 }

pub struct Ident {
    sticks: [[(f32, f32); HIST]; 8],
    last_push: [u64; 8],
    seen: [Seen; 8],

    votes: [u32; 8],
    last_vote: u64,

    pub link: Option<(i32, i32)>,
}

impl Default for Ident { fn default() -> Self { Self::new() } }

impl Ident {
    pub fn new() -> Self {
        Self { sticks: [[(0.0, 0.0); HIST]; 8], last_push: [0; 8], seen: [Seen::default(); 8], votes: [0; 8], last_vote: 0, link: None }
    }

    pub fn reset(&mut self) { *self = Self::new(); }

    pub fn observe(&mut self, t: u64, entry: i32, kind: i32, stick: (f32, f32)) {
        if !(0..8).contains(&entry) { return; }
        let e = entry as usize;
        if self.last_push[e] != t {
            self.sticks[e].rotate_right(1);
            self.last_push[e] = t;
        }
        self.sticks[e][0] = stick;
        if self.seen[e].kind != kind { self.seen[e].cpu = None; }
        self.seen[e].kind = kind;
        self.seen[e].last = t;
    }

    pub fn needs_cpu_check(&self, entry: i32) -> bool { (0..8).contains(&entry) && self.seen[entry as usize].cpu.is_none() }
    pub fn set_cpu(&mut self, entry: i32, cpu: bool) { if (0..8).contains(&entry) { self.seen[entry as usize].cpu = Some(cpu); } }

    fn present(&self, e: usize, t: u64) -> bool { self.seen[e].last != 0 && t.saturating_sub(self.seen[e].last) < 30 }

    pub fn vote(&mut self, t: u64, controller: i32, ctrl: &[(f32, f32)]) {
        if t < self.last_vote + 8 { return; }
        self.last_vote = t;
        let mut scores = [0u32; 8];
        for e in 0..8 { if self.present(e, t) { scores[e] = link_score(ctrl, &self.sticks[e]); } }
        let (best, s) = scores.iter().enumerate().max_by_key(|(_, s)| **s).map(|(e, s)| (e, *s)).unwrap();
        let second = scores.iter().enumerate().filter(|(e, _)| *e != best).map(|(_, s)| *s).max().unwrap_or(0);
        if s >= 5 && second * 2 <= s {
            self.votes[best] += 1;
            let others = (0..8).filter(|e| *e != best).map(|e| self.votes[e]).max().unwrap_or(0);
            if self.votes[best] >= 3 && others * 3 <= self.votes[best] && self.link != Some((controller, best as i32)) {
                self.link = Some((controller, best as i32));
                crate::log!("[kazuyabot] la manette {} pilote le combattant {} (son stick la suit)", controller, best);
            }
        }
    }

    pub fn bot_entry(&self, controller: i32, kazuya: i32, t: u64) -> Option<i32> {
        if controller < 0 { return None; }
        let e = match self.link { Some((c, e)) if c == controller => e, _ => controller };
        if !(0..8).contains(&e) { return None; }
        let s = self.seen[e as usize];
        (self.present(e as usize, t) && s.kind == kazuya && s.cpu == Some(false)).then_some(e)
    }

    pub fn driven(&self, controller: i32) -> Option<(i32, i32)> {
        let e = match self.link { Some((c, e)) if c == controller => e, _ => controller };
        (0..8).contains(&e).then(|| (e, self.seen[e as usize].kind))
    }

    pub fn sticks(&self, entry: i32) -> Option<&[(f32, f32); HIST]> { (0..8).contains(&entry).then(|| &self.sticks[entry as usize]) }
}

pub fn link_score(ctrl: &[(f32, f32)], fighter: &[(f32, f32)]) -> u32 {
    let mut best = 0;
    for d in 0..=10usize {
        let mut s = 0;
        let n = fighter.len().min(ctrl.len().saturating_sub(d));
        for k in 0..n {
            let (cx, cy) = ctrl[k + d];
            let (fx, fy) = fighter[k];
            if cx.abs() + cy.abs() < 0.5 { continue; }
            if (cx - fx).abs() < 0.15 && (cy - fy).abs() < 0.15 { s += 1; }
        }
        best = best.max(s);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    const KZ: i32 = 90;

    fn wave(k: usize) -> (f32, f32) { (((k as f32) * 0.7).sin(), ((k as f32) * 0.3).cos() * 0.8) }

    #[test]
    fn follows_the_controller_with_online_delay() {

        let mut id = Ident::new();
        let mut ctrl: Vec<(f32, f32)> = Vec::new();
        for t in 1..=64u64 {
            ctrl.insert(0, wave(t as usize));
            let delayed = if t > 4 { wave(t as usize - 4) } else { (0.0, 0.0) };
            id.observe(t, 0, KZ, (0.9, 0.0));
            id.observe(t, 1, KZ, delayed);
            id.set_cpu(0, false);
            id.set_cpu(1, false);
            let h: Vec<(f32, f32)> = ctrl.iter().take(HIST).copied().collect();
            id.vote(t, 0, &h);
        }
        assert_eq!(id.link, Some((0, 1)));

        assert_eq!(id.bot_entry(0, KZ, 64), Some(1));
    }

    #[test]
    fn never_an_opponent_or_a_cpu() {
        let mut id = Ident::new();

        id.observe(10, 0, KZ, (0.0, 0.0));
        id.observe(10, 1, 7, (0.0, 0.0));
        id.set_cpu(0, false);
        id.set_cpu(1, false);
        assert_eq!(id.bot_entry(1, KZ, 10), None, "le Kazuya d'en face n'est pas le bot");

        id.observe(11, 1, KZ, (0.0, 0.0));
        id.set_cpu(1, true);
        assert_eq!(id.bot_entry(1, KZ, 11), None);
        id.set_cpu(1, false);
        assert_eq!(id.bot_entry(1, KZ, 11), Some(1));
    }

    #[test]
    fn neutral_proves_nothing() {
        let neutral = [(0.0f32, 0.0f32); HIST];
        assert_eq!(link_score(&neutral, &neutral), 0);
        let mut c = [(0.0f32, 0.0f32); HIST];
        for (k, v) in c.iter_mut().enumerate() { *v = wave(k); }
        assert!(link_score(&c, &c) >= 10);
    }
}
