
use serde::{Deserialize, Serialize};

pub const NAMES: [&str; 7] = ["ledgetrap", "edgeguard", "recovery", "juggle subi", "neutral", "bouclier", "tech chase"];
pub const LEDGE: u8 = 0; pub const EDGE: u8 = 1; pub const REC: u8 = 2; pub const JUGGLE: u8 = 3; pub const NEUTRAL: u8 = 4; pub const SHIELD: u8 = 5; pub const TECHC: u8 = 6;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct SitLearn {

    pub rows: Vec<(String, String, u32, u32)>,

    pub tot: Vec<(String, u32, u32)>,

    #[serde(skip)] pub cur: Option<(u8, String, u64, Vec<String>)>,
    #[serde(skip)] pub game: Vec<(String, u32, u32)>,
    #[serde(skip)] pub free_since: u64,
    #[serde(skip)] pub was_hit: bool,
    #[serde(skip)] pub hit_seen: u64,

    #[serde(skip)] pub recent: Vec<(String, Vec<String>, bool)>,
    #[serde(skip)] pub deaths: Vec<String>,
    #[serde(skip)] pub was_dead: bool,
    #[serde(skip)] pub last_pct: f32,

    #[serde(default)] pub gain: Vec<(String, String, f32, u32)>,
    #[serde(skip)] pub pend: Vec<Pend>,

    #[serde(skip)] pub fine_now: String,
    #[serde(skip)] pub cur_fine: String,
    #[serde(skip)] pub cur_pct: (f32, f32),
    #[serde(skip)] pub now_pct: (f32, f32),
    #[serde(skip)] pub alive_pct: (f32, f32),

    #[serde(skip)] pub game_rows: Vec<(String, String, u32, u32)>,

    #[serde(skip)] pub decs: Vec<(String, String, u64)>,
}

pub const DECIDE_WINDOW: u64 = 100;

#[derive(Clone, Default)]
pub struct Pend { pub keys: Vec<String>, pub opts: Vec<String>, pub my0: f32, pub opp0: f32, pub at: u64, pub kill: bool, pub death: bool }

fn beta(a: u32, b: u32, rng: &mut crate::brain::rng::Rng) -> f32 {
    let n = (a + b - 1).clamp(1, 64) as usize;
    let k = ((a - 1) as usize).min(n - 1);
    let mut v: Vec<f32> = (0..n).map(|_| rng.f32()).collect();
    v.sort_by(|x, y| x.total_cmp(y));
    v[k]
}

impl SitLearn {
    pub fn rate(&self, micro: &str, opt: &str) -> Option<(f32, u32)> {
        self.rows.iter().find(|r| r.0 == micro && r.1 == opt).map(|r| ((r.3 as f32 + 1.0) / (r.2 as f32 + 2.0), r.2))
    }

    pub fn bad_now(&self, opt: &str) -> bool {
        self.cur.as_ref().map_or(false, |c| self.rate(&c.1, opt).map_or(false, |(r, n)| n >= 4 && r < 0.35))
    }

    pub fn rate_now(&self, opt: &str) -> Option<f32> {
        self.cur.as_ref().and_then(|c| self.rate(&c.1, opt)).filter(|x| x.1 >= 4).map(|x| x.0)
    }
    pub fn sit_now(&self) -> Option<u8> { self.cur.as_ref().map(|c| c.0) }

    pub fn pick(&self, opts: &[(&str, f32)], rng: &mut crate::brain::rng::Rng) -> usize {
        let micro = self.cur.as_ref().map(|c| c.1.clone());
        self.pick_in(micro.as_deref(), opts, rng)
    }

    pub fn pick_at(&self, micro: &str, opts: &[(&str, f32)], rng: &mut crate::brain::rng::Rng) -> usize {
        self.pick_in(Some(micro), opts, rng)
    }
    fn pick_in(&self, micro: Option<&str>, opts: &[(&str, f32)], rng: &mut crate::brain::rng::Rng) -> usize {

        let mut w: Vec<f32> = Vec::with_capacity(opts.len());
        for (name, prior) in opts.iter() {
            if *prior <= 0.0 { w.push(0.0); continue; }
            let key: String = name.chars().take(40).collect();
            let (ok, n) = micro.and_then(|m| self.rows.iter().find(|r| r.0 == m && r.1 == key)).map_or((0, 0), |r| (r.3.min(r.2), r.2));

            let (gok, gn) = micro.and_then(|m| self.game_rows.iter().find(|r| r.0 == m && r.1 == key)).map_or((0, 0), |r| (r.3.min(r.2), r.2));
            let (ok, n) = (ok + gok, n + gn);
            let v = beta(ok + 1, n - ok + 1, rng);
            w.push(prior * v * v * v);
        }
        let total: f32 = w.iter().sum();
        if total <= 0.0 { return opts.iter().position(|o| o.1 > 0.0).unwrap_or(0); }
        let mut r = rng.f32() * total;
        let mut last = 0usize;
        for (i, x) in w.iter().enumerate() { if *x <= 0.0 { continue; } last = i; if r < *x { return i; } r -= x; }
        last
    }

    pub fn forget(&mut self, prefixes: &[&str]) {
        self.rows.retain(|r| !prefixes.iter().any(|p| r.0.starts_with(p)));
        self.tot.retain(|r| !prefixes.iter().any(|p| r.0.starts_with(p)));
    }

    pub fn forget_opts(&mut self, prefixes: &[&str]) {
        self.rows.retain(|r| !prefixes.iter().any(|p| r.1.starts_with(p)));
        self.gain.retain(|r| !prefixes.iter().any(|p| r.1.starts_with(p)));
    }

    pub fn refine(&mut self, what: &str) {
        if let Some(c) = self.cur.as_mut() { if !c.1.contains(" > ") { c.1 = format!("{} > {}", c.1, what); } }
    }

    pub fn note(&mut self, opt: &str) {
        if let Some((_, _, _, v)) = self.cur.as_mut() {
            let o: String = opt.chars().take(40).collect();
            if !o.is_empty() && !v.contains(&o) && v.len() < 8 { v.push(o); }
        }
    }

    pub fn gain_tick(&mut self, frame: u64, my_pct: f32, opp_pct: f32, me_dead: bool, opp_dead: bool, fine: &str) {
        if self.fine_now != fine { self.fine_now = fine.to_string(); }
        for p in self.pend.iter_mut() { if opp_dead { p.kill = true; } if me_dead { p.death = true; } }
        let mut i = 0;
        while i < self.pend.len() {
            if frame >= self.pend[i].at + 150 || self.pend[i].kill || self.pend[i].death {
                let p = self.pend.remove(i);
                let dealt = if p.kill { (self.alive_pct.1 - p.opp0).max(0.0) + 40.0 } else { (opp_pct - p.opp0).max(0.0) };
                let taken = if p.death { (self.alive_pct.0 - p.my0).max(0.0) + 40.0 } else { (my_pct - p.my0).max(0.0) };
                let g = (dealt - taken).clamp(-80.0, 100.0);
                for k in p.keys.iter() {
                    for o in p.opts.iter() {
                        match self.gain.iter_mut().find(|r| &r.0 == k && &r.1 == o) {

                            Some(r) => { if r.3 >= 40 { r.2 *= 39.0 / 40.0; r.3 = 39; } r.2 += g; r.3 += 1; }
                            None => if self.gain.len() < 2500 { self.gain.push((k.clone(), o.clone(), g, 1)); },
                        }
                    }
                }
            } else { i += 1; }
        }
        if !me_dead { self.alive_pct.0 = my_pct; }
        if !opp_dead { self.alive_pct.1 = opp_pct; }
        self.now_pct = (my_pct, opp_pct);
    }

    pub fn gain_now(&self, opt: &str) -> Option<(f32, u32)> {
        let micro = &self.cur.as_ref()?.1;
        let key: String = opt.chars().take(40).collect();
        let get = |m: &str| self.gain.iter().find(|r| r.0 == m && r.1 == key).filter(|r| r.3 >= 1).map(|r| (r.2 / r.3 as f32, r.3));
        let fine = format!("{} | {}", micro, self.fine_now);
        if let Some(x) = get(&fine).filter(|x| x.1 >= 3) { return Some(x); }
        let own = get(micro);
        if micro.starts_with("cpu : ") || own.map_or(false, |x| x.1 >= 3) { return own; }
        let cpu = get(&format!("cpu : {} | {}", micro, self.fine_now)).filter(|x| x.1 >= 3).or_else(|| get(&format!("cpu : {}", micro))).map(|(g, n)| (g, n.min(4)));
        match (own, cpu) {
            (Some((g, n)), Some((gc, nc))) => Some(((g * n as f32 + gc * nc as f32) / (n + nc) as f32, n + nc)),
            (a, b) => a.or(b),
        }
    }
    fn close(&mut self, ok: bool, frame: u64) {
        let Some((_, micro, start, opts)) = self.cur.take() else { return };
        let _ = (start, frame);
        if !opts.is_empty() {
            self.pend.push(Pend { keys: vec![micro.clone(), format!("{} | {}", micro, self.cur_fine)], opts: opts.clone(), my0: self.cur_pct.0, opp0: self.cur_pct.1, at: frame, kill: false, death: false });
            if self.pend.len() > 8 { self.pend.remove(0); }
        }
        self.recent.push((micro.clone(), opts.clone(), ok));
        if self.recent.len() > 4 { self.recent.remove(0); }
        for o in opts.iter() { self.bump(&micro, o, ok); }
        for v in [&mut self.tot, &mut self.game] {
            match v.iter_mut().find(|x| x.0 == micro) { Some(x) => { x.1 += 1; if ok { x.2 += 1; } } None => if v.len() < 300 { v.push((micro.clone(), 1, ok as u32)) } }
        }
    }

    fn bump(&mut self, micro: &str, o: &str, ok: bool) {
        match self.rows.iter_mut().find(|r| r.0 == micro && r.1 == o) {
            Some(r) => { if r.2 >= 30 { r.3 = (r.3 as f32 * 29.0 / 30.0).round() as u32; r.2 = 29; } r.2 += 1; if ok { r.3 += 1; } }
            None => if self.rows.len() < 1500 { self.rows.push((micro.to_string(), o.to_string(), 1, ok as u32)); },
        }
        match self.game_rows.iter_mut().find(|r| r.0 == micro && r.1 == o) {
            Some(r) => { r.2 += 1; if ok { r.3 += 1; } }
            None => if self.game_rows.len() < 400 { self.game_rows.push((micro.to_string(), o.to_string(), 1, ok as u32)); },
        }
    }

    pub fn decide(&mut self, micro: &str, opt: &str, frame: u64) {
        let o: String = opt.chars().take(40).collect();
        let fam = |s: &str| s.split(" : ").next().unwrap_or("").to_string();
        let f = fam(&o);
        self.decs.retain(|d| fam(&d.1) != f);
        if self.decs.len() < 8 { self.decs.push((micro.to_string(), o, frame)); }
    }

    pub fn seen_at(&self, micro: &str, opt: &str) -> (u32, u32, u32, u32) {
        let key: String = opt.chars().take(40).collect();
        let (ok, n) = self.rows.iter().find(|r| r.0 == micro && r.1 == key).map_or((0, 0), |r| (r.3, r.2));
        let (gok, gn) = self.game_rows.iter().find(|r| r.0 == micro && r.1 == key).map_or((0, 0), |r| (r.3, r.2));
        (ok, n, gok, gn)
    }

    pub fn tick(&mut self, sit_now: Option<(u8, String)>, we_hit: bool, got_hit: bool, opp_dead: bool, me_dead: bool, opp_free_onstage: bool,
                me_safe: bool, frame: u64) {
        let hit_edge = got_hit && !self.was_hit;
        self.was_hit = got_hit;

        if !self.decs.is_empty() {
            let res = if we_hit { Some(true) } else if hit_edge || me_dead { Some(false) } else { None };
            if let Some(ok) = res {
                let done = std::mem::take(&mut self.decs);
                for (m, o, _) in done.iter() { self.bump(m, o, ok); }
            } else if me_safe {

                let (done, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.decs).into_iter().partition(|d| d.1.starts_with("retour : "));
                for (m, o, _) in done.iter() { self.bump(m, o, true); }
                self.decs = keep;
            }

            self.decs.retain(|d| frame <= d.2 + if d.1.starts_with("retour : ") { 4 * DECIDE_WINDOW } else { DECIDE_WINDOW });
        }
        let sit_id = sit_now.as_ref().map(|x| x.0);
        if let Some((sit, _, start, _)) = self.cur.clone() {
            let age = frame.saturating_sub(start);
            let verdict: Option<bool> = match sit {
                LEDGE => if we_hit { Some(true) } else if hit_edge { Some(false) } else if opp_free_onstage {
                    if self.free_since == 0 { self.free_since = frame; }
                    if frame > self.free_since + 60 { Some(false) } else { None }
                } else { self.free_since = 0; None },
                EDGE => if opp_dead || we_hit { Some(true) } else if hit_edge { Some(false) } else if sit_id == Some(LEDGE) || opp_free_onstage { Some(false) } else { None },
                REC => if me_dead || hit_edge { Some(false) } else if me_safe { Some(true) } else { None },
                JUGGLE => if hit_edge { Some(false) } else if me_safe { Some(true) } else { None },
                NEUTRAL => if we_hit { Some(true) } else if hit_edge { Some(false) } else { None },

                TECHC => if we_hit { Some(true) } else if hit_edge { Some(false) } else if opp_free_onstage {
                    if self.free_since == 0 { self.free_since = frame; }
                    if frame > self.free_since + 20 { Some(false) } else { None }
                } else { None },
                SHIELD => if hit_edge { Some(false) } else if we_hit { Some(true) } else if sit_id != Some(SHIELD) && age > 20 { Some(true) } else { None },
                _ => None,
            };

            if let Some(ok) = verdict { self.close(ok, frame); self.free_since = 0; }
            else if age > 1200 { self.cur = None; }
            else if sit_id.map_or(false, |s| s != sit) && matches!(sit, NEUTRAL) { self.cur = None; }
        }
        if self.cur.is_none() {
            if let Some((s, m)) = sit_now {
                self.cur = Some((s, m, frame, Vec::new()));
                self.free_since = 0;
                self.cur_fine = self.fine_now.clone();
                self.cur_pct = self.now_pct;
            }
        }
    }

    pub fn death(&mut self, pct: f32, frame: u64) {
        let cur = self.cur.clone().map(|c| (c.1, c.3));
        let last = cur.clone().or_else(|| self.recent.last().map(|r| (r.0.clone(), r.1.clone())));
        let Some((micro, opts)) = last else { return };

        for o in opts.iter() {
            match self.rows.iter_mut().find(|r| r.0 == micro && &r.1 == o) { Some(r) => r.2 += 1, None => if self.rows.len() < 1500 { self.rows.push((micro.clone(), o.clone(), 1, 0)); } }
        }
        let best = self.rows.iter().filter(|r| r.0 == micro && r.2 >= 2 && !opts.contains(&r.1))
            .max_by(|a, b| ((a.3 as f32 + 1.0) / (a.2 as f32 + 2.0)).partial_cmp(&((b.3 as f32 + 1.0) / (b.2 as f32 + 2.0))).unwrap_or(std::cmp::Ordering::Equal))
            .filter(|r| (r.3 as f32 + 1.0) / (r.2 as f32 + 2.0) >= 0.5)
            .map(|r| format!("« {} » ({}/{} ici)", r.1, r.3, r.2));
        let hint = if micro.starts_with("recovery") || micro.starts_with("moi au rebord") { "revenir autrement (autre hauteur, autre timing, rebord bas) : il essaiera une autre façon de revenir" }
            else if micro.starts_with("juggle") { "sortir du juggle autrement (dériver loin, airdodge plus tard, double saut gardé)" }
            else if micro.starts_with("edgeguard") || micro.starts_with("ledgetrap") { "moins de risques hors de la scène / au rebord à ce % : rester sur la scène" }
            else if micro.starts_with("bouclier") { "sortir du bouclier plus tôt, ou esquiver au lieu de bloquer" }
            else { "à ce %, plus de coups laggy : des options sûres (CDC, EWGF de loin, bouclier)" };
        let prev = self.recent.iter().rev().nth(if cur.is_some() { 0 } else { 1 }).map(|r| r.0.clone());
        let txt = format!("à {:.0} % dans « {} » (joué : {}){} -> mieux : {}", pct, micro, if opts.is_empty() { "rien".into() } else { opts.join(", ") },
                          prev.map_or(String::new(), |p| format!(", juste avant : « {} »", p)), best.unwrap_or_else(|| hint.to_string()));
        crate::log!("[kazuyabot] f{} MORT {}", frame, txt);
        self.deaths.push(txt);
        self.cur = None;
    }

    pub fn report(&mut self) {
        if !self.deaths.is_empty() {
            crate::log!("[kazuyabot] SES MORTS DE LA PARTIE ET CE QU'IL CHANGE : {}", self.deaths.join(" || "));
            self.deaths.clear();
        }

        let mut d: Vec<String> = self.game_rows.iter().filter(|r| r.0.contains("décision neutral ")).map(|r| format!("{} > {} {}/{}",
            r.0.trim_start_matches("cpu : ").trim_start_matches("décision neutral "), r.1.trim_start_matches("approche : "), r.3, r.2)).collect();
        if !d.is_empty() {
            d.sort();
            crate::log!("[kazuyabot] APPROCHES DE LA PARTIE, PAR CE QU'IL FAISAIT AU MOMENT DU CHOIX (réussies / jugées) : {}", d.join(" | "));
        }
        if self.game.is_empty() { return; }
        let mut g = self.game.clone();
        g.sort_by(|a, b| ((a.2 as f32 + 0.5) / (a.1 as f32 + 1.0)).partial_cmp(&((b.2 as f32 + 0.5) / (b.1 as f32 + 1.0))).unwrap_or(std::cmp::Ordering::Equal));
        let s: Vec<String> = g.iter().take(12).map(|x| format!("{} {}/{} ({:.0} %)", x.0, x.2, x.1, x.2 as f32 * 100.0 / x.1.max(1) as f32)).collect();
        crate::log!("[kazuyabot] MICRO-SITUATIONS DE LA PARTIE (réussies / jouées, les pires d'abord) : {}", s.join(" | "));
        for w in g.iter().filter(|x| x.1 >= 2 && x.2 * 2 < x.1).take(3) {
            let m = &w.0;
            let bad: Vec<String> = self.rows.iter().filter(|r| &r.0 == m && r.2 >= 4 && (r.3 as f32 + 1.0) / (r.2 as f32 + 2.0) < 0.35).map(|r| format!("{} {}/{}", r.1, r.3, r.2)).collect();
            let good: Vec<String> = self.rows.iter().filter(|r| &r.0 == m && r.2 >= 2 && r.3 * 2 >= r.2).map(|r| format!("{} {}/{}", r.1, r.3, r.2)).collect();
            crate::log!("[kazuyabot] À TRAVAILLER : « {} » ({}/{} cette partie) | remis en question (joués moins, d'autres essayés) : {} | ce qui marche : {}",
                        m, w.2, w.1, if bad.is_empty() { "pas encore assez d'essais".into() } else { bad.join(", ") },
                        if good.is_empty() { "rien encore".into() } else { good.join(", ") });
        }
        self.game.clear();
        self.game_rows.clear();
    }

    pub fn seen_now(&self, opt: &str) -> (u32, u32, u32, u32) {
        let Some(m) = self.cur.as_ref().map(|c| c.1.as_str()) else { return (0, 0, 0, 0) };
        let key: String = opt.chars().take(40).collect();
        let (ok, n) = self.rows.iter().find(|r| r.0 == m && r.1 == key).map_or((0, 0), |r| (r.3, r.2));
        let (gok, gn) = self.game_rows.iter().find(|r| r.0 == m && r.1 == key).map_or((0, 0), |r| (r.3, r.2));
        (ok, n, gok, gn)
    }
}
