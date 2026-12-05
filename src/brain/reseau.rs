
pub const H: u64 = 20;

pub const STEP: u64 = 3;

pub const C_IDLE: u8 = 0;
pub const C_MOVE: u8 = 1;
pub const C_JUMP: u8 = 2;
pub const C_AIR: u8 = 3;
pub const C_SHIELD: u8 = 4;
pub const C_DODGE: u8 = 5;
pub const C_GRAB: u8 = 6;
pub const C_GATK: u8 = 7;
pub const C_AERIAL: u8 = 8;
pub const C_SPN: u8 = 9;
pub const C_SPS: u8 = 10;
pub const C_SPH: u8 = 11;
pub const C_SPL: u8 = 12;
pub const C_LEDGE: u8 = 13;
pub const C_CROUCH: u8 = 14;
pub const C_HIT: u8 = 15;
pub const C_OTHER: u8 = 16;

pub const C_SPX: u8 = 17;
pub const N_CLS: usize = 18;

pub const N_ACT: usize = 15;
pub const ACT_NAMES: [&str; N_ACT] = [
    "rien", "avance", "recule", "saut", "bouclier", "esquive", "grab", "attaque au sol", "aérien",
    "spécial neutre", "spécial côté", "up B", "bas B", "action au rebord", "s'accroupit",
];

pub const N_FEAT: usize = 12 + N_CLS + 9 + N_CLS + 2 + 3 * N_ACT + 1 + N_ACT + 1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Obs {
    pub x: f32, pub y: f32, pub vx: f32, pub vy: f32,
    pub cls: u8,
    pub mf: f32,
    pub grounded: bool,
    pub right: bool,
    pub can_act: bool,
    pub invuln: bool,
    pub hitstun: f32,
    pub lag: f32,
    pub pct: f32,
}

pub fn classe(name: &str) -> u8 {
    let n = name.replace('_', " ");
    let n = n.as_str();
    if let Some(h) = n.strip_prefix("statut 0x") {
        let Ok(v) = u32::from_str_radix(h.trim(), 16) else { return C_OTHER };
        return match v {
            0x0 | 0x2 | 0x5 | 0x6 | 0x9 | 0x15 | 0x16 | 0x17 => C_IDLE,
            0x1 | 0x3 | 0x4 | 0x7 | 0x8 | 0x13 | 0x14 => C_MOVE,
            0xa..=0xc => C_JUMP,
            0xd..=0xf => C_AIR,
            0x10 | 0x19 => C_SPH,
            0x11 | 0x12 => C_CROUCH,
            0x18 => C_AERIAL,
            0x1a => C_HIT,
            0x1b..=0x1e => C_SHIELD,
            0x1f..=0x23 => C_DODGE,
            0x27..=0x35 => C_GATK,
            0x36 => C_AERIAL,
            0x37..=0x3d => C_GRAB,
            0x43..=0x6f => C_HIT,
            0x77..=0x7c => C_LEDGE,
            v if v >= 0x1e0 => C_SPX,
            _ => C_OTHER,
        };
    }
    match n {
        "attente" | "vacille au bord" | "fin de marche" | "fin de marche arrière" | "demi-tour" | "demi-tour auto" | "demi-tour accroupi"
        | "relevé d'accroupi" | "atterrissage" => C_IDLE,
        "marche" | "marche arrière" | "dash" | "course" | "dash retourné" | "backdash" | "crouch dash"
        | "accroupi (rampe en avant)" | "accroupi (rampe en arrière)" => C_MOVE,
        "jumpsquat" | "saut" | "double saut" => C_JUMP,
        "chute" => C_AIR,
        "bouclier" => C_SHIELD,
        "esquive sur place" | "roll avant" | "roll arrière" | "airdodge" => C_DODGE,
        "grab" | "grab (tient)" | "lancer" | "gates of hell" => C_GRAB,
        "aerial" => C_AERIAL,
        "spécial neutre" => C_SPN,
        "spécial côté" => C_SPS,
        "up B" | "chute spéciale" => C_SPH,
        "bas B" | "heaven's door (prise)" | "heaven's door (plaqué)" => C_SPL,
        "attaque du rebord" | "relevé du rebord" => C_LEDGE,
        "accroupi" => C_CROUCH,
        "éjecté" | "touché" | "touché en l'air" | "lancé (grab)" | "attrapé" | "attrapé (Kazuya)" | "tech" | "tech roll" => C_HIT,
        "jab" | "ftilt" | "utilt" | "dtilt" | "dash attack" | "dsmash" | "dsmash (charge)" | "usmash" | "fsmash" | "EWGF" | "WGF"
        | "dragon uppercut" | "spinning demon" | "tombstone" | "crouch jab" | "crouch spin kick" | "demon god fist" | "left splits kick"
        | "uftilt" | "dftilt" | "dbtilt" | "btilt" | "ubtilt" | "10-hit combo" | "dtilt annulé" => C_GATK,
        _ => C_OTHER,
    }
}

pub fn action(prev: u8, o: &Obs, other: &Obs) -> Option<u8> {
    let c = o.cls;
    if c == prev { return None; }
    match c {
        C_MOVE => {

            let toward = other.x - o.x;
            let dir = if o.vx.abs() > 0.05 { o.vx } else if o.right { 1.0 } else { -1.0 };
            Some(if dir * toward >= 0.0 { 1 } else { 2 })
        }
        C_JUMP => Some(3),
        C_SHIELD => Some(4),
        C_DODGE => Some(5),
        C_GRAB => Some(6),
        C_GATK => Some(7),
        C_AERIAL => Some(8),
        C_SPN => Some(9),
        C_SPS => Some(10),
        C_SPH => if prev == C_SPX { None } else { Some(11) },
        C_SPL => Some(12),
        C_LEDGE => Some(13),
        C_CROUCH => Some(14),
        _ => None,
    }
}

pub fn sample_ok(o: &Obs) -> bool { o.can_act && o.cls != C_HIT }

#[derive(Clone, Copy, Debug, Default)]
pub struct Hist {
    pub init: bool,
    pub prev_k: u8,
    pub prev_o: u8,
    pub o_acts: [u8; 3],
    pub o_since: u32,
    pub k_act: u8,
    pub k_since: u32,
}

impl Hist {

    pub fn step(&mut self, k: &Obs, o: &Obs, dt: u32) -> Option<u8> {
        if !self.init {
            *self = Hist { init: true, prev_k: k.cls, prev_o: o.cls, o_since: 999, k_since: 999, ..Default::default() };
            return None;
        }
        self.o_since = self.o_since.saturating_add(dt);
        self.k_since = self.k_since.saturating_add(dt);
        let oa = action(self.prev_o, o, k);
        if let Some(a) = oa { self.o_acts = [a, self.o_acts[0], self.o_acts[1]]; self.o_since = 0; }
        if let Some(a) = action(self.prev_k, k, o) { self.k_act = a; self.k_since = 0; }
        self.prev_o = o.cls;
        self.prev_k = k.cls;
        oa
    }
}

pub fn features(k: &Obs, o: &Obs, h: &Hist) -> Vec<f32> {
    let mut f = Vec::with_capacity(N_FEAT);
    let b = |v: bool| if v { 1.0 } else { 0.0 };
    let one = |f: &mut Vec<f32>, n: usize, i: usize| { for j in 0..n { f.push(if j == i { 1.0 } else { 0.0 }); } };
    let o_faces = (k.x - o.x) * if o.right { 1.0 } else { -1.0 } >= 0.0;
    let k_faces = (o.x - k.x) * if k.right { 1.0 } else { -1.0 } >= 0.0;

    f.extend_from_slice(&[o.x / 100.0, o.y / 100.0, o.vx / 3.0, o.vy / 3.0, b(o.grounded), b(o_faces), b(o.can_act), b(o.invuln),
                          o.hitstun.min(60.0) / 30.0, o.lag.min(60.0) / 30.0, o.pct.min(200.0) / 150.0, o.mf.min(120.0) / 60.0]);
    one(&mut f, N_CLS, o.cls as usize);

    f.extend_from_slice(&[k.x / 100.0, k.y / 100.0, k.vx / 3.0, k.vy / 3.0, b(k.grounded), b(k_faces), b(k.can_act), b(k.invuln),
                          k.mf.min(120.0) / 60.0]);
    one(&mut f, N_CLS, k.cls as usize);

    f.push((o.x - k.x).abs().min(200.0) / 100.0);
    f.push((o.y - k.y).clamp(-150.0, 150.0) / 100.0);

    for a in h.o_acts { one(&mut f, N_ACT, a as usize); }
    f.push(h.o_since.min(240) as f32 / 120.0);
    one(&mut f, N_ACT, h.k_act as usize);
    f.push(h.k_since.min(240) as f32 / 120.0);
    debug_assert_eq!(f.len(), N_FEAT);
    f
}

pub fn parse_line(l: &str) -> Option<(u64, Obs, Obs)> {
    let mut parts = l.split('|');
    let a: Vec<&str> = parts.next()?.split_whitespace().collect();
    let o: Vec<&str> = parts.next()?.split_whitespace().collect();
    if a.len() < 9 || a[1] != "K" || o.len() < 10 || o[0] != "O" { return None; }
    let f: u64 = a[0].parse().ok()?;
    let fl = |s: &str, o: &mut Obs| {
        o.grounded = s.starts_with('g');
        o.right = s.contains('>');
        o.can_act = s.contains('c');
        o.invuln = s.contains('i');
    };
    let num = |s: &str| s.parse::<f32>().ok();
    let mut k = Obs { x: num(a[2])?, y: num(a[3])?, vx: num(a[4])?, vy: num(a[5])?, cls: classe(a[6]), mf: num(a[7])?, ..Default::default() };
    fl(a[8], &mut k);
    if a.len() > 9 { k.pct = num(a[9]).unwrap_or(0.0); }
    let mut p = Obs { x: num(o[1])?, y: num(o[2])?, vx: num(o[3])?, vy: num(o[4])?, cls: classe(o[5]), mf: num(o[6])?, ..Default::default() };
    p.hitstun = o[7].strip_prefix('h').and_then(num)?;
    p.lag = o[8].strip_prefix('l').and_then(num)?;
    fl(o[9], &mut p);
    p.pct = o.get(10).and_then(|s| num(s)).unwrap_or(0.0);
    Some((f, k, p))
}

#[derive(Clone, Debug, Default)]
pub struct Net {
    pub mean: Vec<f32>,
    pub std: Vec<f32>,

    pub layers: Vec<(usize, usize, Vec<f32>, Vec<f32>)>,

    pub markov: Vec<[f32; N_ACT]>,

    pub essais: Vec<(Vec<f32>, Vec<f32>)>,

    pub persos: Vec<(String, Vec<f32>)>,

    pub eta: f32,
    pub lam: f32,
}

impl Net {

    pub fn parse(txt: &str) -> Option<Net> {
        let mut net = Net::default();
        let mut lines = txt.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty());
        let head: Vec<&str> = lines.next()?.split_whitespace().collect();
        if head.len() < 4 || head[0] != "reseau" || head[2].parse::<usize>().ok()? != N_FEAT || head[3].parse::<usize>().ok()? != N_ACT { return None; }
        let nums = |l: &str| -> Option<Vec<f32>> { l.split_whitespace().skip(1).map(|s| s.parse::<f32>().ok()).collect() };
        net.mean = nums(lines.next()?)?;
        net.std = nums(lines.next()?)?;
        if net.mean.len() != N_FEAT || net.std.len() != N_FEAT { return None; }
        while let Some(l) = lines.next() {
            let t: Vec<&str> = l.split_whitespace().collect();
            match t.first() {
                Some(&"couche") => {
                    let (ni, no): (usize, usize) = (t.get(1)?.parse().ok()?, t.get(2)?.parse().ok()?);
                    let (mut w, mut b) = (Vec::with_capacity(ni * no), Vec::with_capacity(no));
                    for _ in 0..no {
                        let row: Vec<f32> = lines.next()?.split_whitespace().map(|s| s.parse::<f32>().ok()).collect::<Option<_>>()?;
                        if row.len() != ni + 1 { return None; }
                        b.push(row[0]);
                        w.extend_from_slice(&row[1..]);
                    }
                    net.layers.push((ni, no, w, b));
                }
                Some(&"markov") => {
                    let v: Vec<f32> = nums(l)?;
                    if v.len() != N_ACT { return None; }
                    let mut a = [0.0; N_ACT];
                    a.copy_from_slice(&v);
                    net.markov.push(a);
                }
                Some(&"perso") => {
                    let name = t.get(1)?.to_string();
                    let v: Vec<f32> = t[2..].iter().map(|s| s.parse::<f32>().ok()).collect::<Option<_>>()?;
                    net.persos.push((name, v));
                }
                Some(&"apprentissage") => {
                    net.eta = t.get(1)?.parse().ok()?;
                    net.lam = t.get(2)?.parse().ok()?;
                }
                Some(&"essai") => {
                    let v: Vec<f32> = nums(l)?;
                    if v.len() != N_FEAT + N_ACT { return None; }
                    net.essais.push((v[..N_FEAT].to_vec(), v[N_FEAT..].to_vec()));
                }
                _ => return None,
            }
        }
        let ok = !net.layers.is_empty() && net.layers[0].0 == N_FEAT && net.layers.last()?.1 == N_ACT
            && net.layers.windows(2).all(|w| w[0].1 == w[1].0) && net.markov.len() == N_CLS
            && net.persos.iter().all(|(_, v)| v.len() == (net.n_hidden() + 1) * N_ACT);
        if ok { Some(net) } else { None }
    }

    pub fn forward(&self, x: &[f32]) -> [f32; N_ACT] { softmax(&self.forward_parts(x).1) }

    pub fn forward_parts(&self, x: &[f32]) -> (Vec<f32>, [f32; N_ACT]) {
        let mut v: Vec<f32> = x.iter().zip(self.mean.iter().zip(self.std.iter())).map(|(x, (m, s))| (x - m) / s).collect();
        let mut hid = Vec::new();
        for (li, (ni, no, w, b)) in self.layers.iter().enumerate() {
            let last = li + 1 == self.layers.len();
            if last { hid = v.clone(); }
            let mut out = vec![0.0f32; *no];
            for j in 0..*no {
                let row = &w[j * ni..(j + 1) * ni];
                let mut s = b[j];
                for i in 0..*ni { s += row[i] * v[i]; }
                out[j] = if last || s > 0.0 { s } else { 0.0 };
            }
            v = out;
        }
        let mut z = [0.0f32; N_ACT];
        z.copy_from_slice(&v[..N_ACT]);
        (hid, z)
    }

    pub fn n_hidden(&self) -> usize { self.layers.last().map_or(0, |l| l.0) }
}

pub fn softmax(z: &[f32; N_ACT]) -> [f32; N_ACT] {
    let m = z.iter().cloned().fold(f32::MIN, f32::max);
    let mut p = [0.0f32; N_ACT];
    let mut s = 0.0;
    for j in 0..N_ACT { p[j] = (z[j] - m).exp(); s += p[j]; }
    for j in 0..N_ACT { p[j] /= s; }
    p
}

#[derive(Clone, Debug, Default)]
pub struct Corr {
    pub v: Vec<f32>,

    pub prior: Vec<f32>,
    pub n: u32,
}

impl Corr {
    pub fn zero(nh: usize) -> Self { Corr { v: vec![0.0; (nh + 1) * N_ACT], prior: vec![0.0; (nh + 1) * N_ACT], n: 0 } }
    pub fn add(&self, h: &[f32], z: &mut [f32; N_ACT]) {
        if self.v.len() != (h.len() + 1) * N_ACT { return; }
        for i in 0..=h.len() {
            let x = if i < h.len() { h[i] } else { 1.0 };
            if x == 0.0 { continue; }
            for a in 0..N_ACT { z[a] += x * self.v[i * N_ACT + a]; }
        }
    }

    pub fn learn(&mut self, h: &[f32], g: &[f32; N_ACT], eta: f32, lam: f32) {
        if self.v.len() != (h.len() + 1) * N_ACT { return; }
        for i in 0..=h.len() {
            let x = if i < h.len() { h[i] } else { 1.0 };
            for a in 0..N_ACT {
                let k = i * N_ACT + a;
                self.v[k] -= eta * (x * g[a] + lam * (self.v[k] - self.prior[k]));
            }
        }
        self.n += 1;
    }
    pub fn to_text(&self) -> String {
        format!("corr {} {}\n", self.n, self.v.iter().map(|x| format!("{:.5}", x)).collect::<Vec<_>>().join(" "))
    }
    pub fn from_text(t: &str, len: usize) -> Option<(u32, Vec<f32>)> {
        let l = t.lines().find(|l| l.starts_with("corr "))?;
        let mut it = l.split_whitespace().skip(1);
        let n: u32 = it.next()?.parse().ok()?;
        let v: Vec<f32> = it.map(|s| s.parse::<f32>().ok()).collect::<Option<_>>()?;
        if v.len() == len { Some((n, v)) } else { None }
    }
}

pub const POIDS: &str = include_str!("reseau_poids.txt");

fn argmax(p: &[f32]) -> usize { (0..p.len()).fold(0, |b, i| if p[i] > p[b] { i } else { b }) }

#[derive(Clone, Debug)]
struct Pending { f: u64, best: u8, reff: u8, sure: bool, hid: Vec<f32>, base: [f32; N_ACT], p: [f32; N_ACT] }

#[derive(Clone, Debug, Default)]
pub struct Live {
    pub net: Option<Net>,
    hist: Hist,
    last_f: u64,

    pub probs: Option<(u64, [f32; N_ACT])>,
    pending: std::collections::VecDeque<Pending>,

    pub score: [u32; 5],

    pub acts: [u32; 4],

    pub loss: [f32; 2],

    pub perso: String,
    pub mu: Corr,
    pub joueur: String,
    pub player: Corr,
    pub learn: bool,

    pub persist: bool,
    pub mu_rate: f32,
    mu_from: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Adv { Cpu, Partenaire(String), EnLigne }

const LEARNED: &str = "sd:/ultimate/kazuyabot/learned";

impl Live {
    pub fn new() -> Self { Live { net: Net::parse(POIDS), ..Default::default() } }

    pub fn reset(&mut self) {
        self.hist = Hist::default();
        self.pending.clear();
        self.probs = None;
        self.score = [0; 5];
        self.acts = [0; 4];
        self.loss = [0.0; 2];
    }

    pub fn set_opponent(&mut self, perso: &str, adv: Adv) -> Option<String> {
        let net = self.net.as_ref()?;
        let nh = net.n_hidden();
        let len = (nh + 1) * N_ACT;
        let joueur = match &adv { Adv::Partenaire(f) => f.clone(), Adv::EnLigne => "en ligne".to_string(), Adv::Cpu => String::new() };
        if self.perso == perso && self.joueur == joueur && self.mu.v.len() == len { return None; }
        if self.perso != perso || self.mu.v.len() != len {
            self.mu = Corr::zero(nh);
            self.mu_from = "aucune (perso jamais vu à l'entraînement : réseau universel seul)";
            if let Some((_, v)) = net.persos.iter().find(|(n, _)| n == perso) { self.mu.v = v.clone(); self.mu.prior = v.clone(); self.mu_from = "apprise sur PC"; }
            if let Some((n, v)) = std::fs::read_to_string(format!("{LEARNED}/reseau_perso_{perso}.txt")).ok().and_then(|t| Corr::from_text(&t, len)) {
                self.mu.v = v; self.mu.n = n; self.mu_from = "apprise sur PC puis en partie";
            }
        }
        self.perso = perso.to_string();
        self.joueur = joueur;
        self.learn = !matches!(adv, Adv::Cpu);
        self.persist = matches!(adv, Adv::Partenaire(_));
        self.mu_rate = if self.persist { 0.05 } else { 0.2 };
        self.player = Corr::zero(nh);
        if self.persist {
            if let Some((n, v)) = std::fs::read_to_string(format!("{LEARNED}/reseau_{}.txt", self.joueur)).ok().and_then(|t| Corr::from_text(&t, len)) {
                self.player.v = v; self.player.n = n;
            }
        }
        Some(format!("réseau : couche du perso {} : {} ({} exemples en partie) ; couche du joueur : {}", perso, self.mu_from, self.mu.n,
            match adv {
                Adv::Cpu => "aucune (CPU)".to_string(),
                Adv::EnLigne => "inconnu en ligne : à zéro, adaptation pendant le set (jamais gardée)".to_string(),
                Adv::Partenaire(_) => if self.player.n == 0 { "partenaire, nouvelle".to_string() } else { format!("partenaire, {} exemples appris", self.player.n) },
            }))
    }

    pub fn save(&self) {
        if !self.learn || self.player.n == 0 { return; }
        if self.persist { crate::log::write_async(format!("{LEARNED}/reseau_{}.txt", self.joueur), self.player.to_text()); }
        crate::log::write_async(format!("{LEARNED}/reseau_perso_{}.txt", self.perso), self.mu.to_text());
    }

    fn settle(&mut self, label: u8) {
        let Some(pd) = self.pending.pop_front() else { return };
        self.score[1] += 1;
        if pd.best == label { self.score[0] += 1; }
        if pd.reff == label { self.score[2] += 1; }
        if pd.sure { self.score[4] += 1; if pd.best == label { self.score[3] += 1; } }
        if pd.best != 0 { self.acts[1] += 1; if pd.best == label { self.acts[0] += 1; } }
        if label != 0 { self.acts[3] += 1; if pd.best == label { self.acts[2] += 1; } }
        let l = label as usize;
        self.loss[0] -= (softmax(&pd.base)[l] + 1e-9).ln();
        self.loss[1] -= (pd.p[l] + 1e-9).ln();

        if self.learn {
            let (eta, lam) = self.net.as_ref().map_or((0.0, 0.0), |n| (n.eta, n.lam));
            if eta <= 0.0 { return; }
            let mut z = pd.base;
            self.mu.add(&pd.hid, &mut z);
            self.player.add(&pd.hid, &mut z);
            let mut g = softmax(&z);
            g[l] -= 1.0;
            self.player.learn(&pd.hid, &g, eta, lam);
            self.mu.learn(&pd.hid, &g, eta * self.mu_rate, lam);
        }
    }

    pub fn tick(&mut self, f: u64, k: Obs, o: Obs) {
        if f % STEP != 0 { return; }
        let dt = f.saturating_sub(self.last_f);
        if self.last_f == 0 || dt == 0 || dt > 30 { self.hist = Hist::default(); self.pending.clear(); }
        self.last_f = f;
        let started = self.hist.step(&k, &o, dt as u32);

        while self.pending.front().map_or(false, |p| f > p.f + H) { self.settle(0); }
        if let Some(a) = started { while !self.pending.is_empty() { self.settle(a); } }
        let Some(net) = self.net.as_ref() else { return };
        if !sample_ok(&o) { return; }
        let (hid, base) = net.forward_parts(&features(&k, &o, &self.hist));
        let mut z = base;
        self.mu.add(&hid, &mut z);
        self.player.add(&hid, &mut z);
        let p = softmax(&z);
        let best = argmax(&p);
        let reff = argmax(&net.markov[o.cls as usize]);
        self.pending.push_back(Pending { f, best: best as u8, reff: reff as u8, sure: p[best] > 0.6, hid, base, p });
        self.probs = Some((f, p));
    }

    pub fn bilan(&self) -> Option<String> {
        let s = &self.score;
        if self.net.is_none() || s[1] < 30 { return None; }
        let pc = |a: u32, b: u32| if b == 0 { 0.0 } else { 100.0 * a as f32 / b as f32 };
        let n = s[1] as f32;
        Some(format!("réseau (prédit son action des 20 frames suivantes) : juste {:.0} % de {} prédictions (référence sans réseau {:.0} %) ; sûr à plus de 60 % : {:.0} % de {} ; ses actions vues venir : {:.0} % de {} ; quand il annonce une action : juste {:.0} % de {} | perte universel seul {:.3}, avec les couches perso ({}) et joueur {:.3} (plus bas = mieux ; {} et {} exemples appris)",
            pc(s[0], s[1]), s[1], pc(s[2], s[1]), pc(s[3], s[4]), s[4], pc(self.acts[2], self.acts[3]), self.acts[3], pc(self.acts[0], self.acts[1]), self.acts[1],
            self.loss[0] / n, self.perso, self.loss[1] / n, self.mu.n, self.player.n))
    }
}
