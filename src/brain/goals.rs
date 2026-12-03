
use std::sync::atomic::{AtomicU32, Ordering};

pub const N: usize = 12;
pub const NAMES: [&str; N] = [
    "précision de l'EWGF (touchés / lancés)",
    "combos de 3 coups et plus (par minute)",
    "coups dans le vide (sur les coups lancés)",
    "neutral : dégâts infligés / reçus",
    "désavantage : dégâts encaissés par stock perdu",
    "kills (par stock perdu)",
    "combos de 2 coups et plus (par minute)",
    "techs réussis (sur les techs)",
    "grabs qui passent (sur les grabs tentés)",
    "ouvertures : coups qui touchent (par minute)",
    "désavantage : dégâts reçus par minute",
    "désavantage : choix défensifs punis (sur les choix)",
];

const TARGET: [f32; N] = [0.70, 1.0, 0.25, 1.5, 140.0, 1.2, 3.0, 0.8, 0.6, 12.0, 60.0, 0.30];
const HIGHER: [bool; N] = [true, true, false, true, true, true, true, true, true, true, false, false];

pub const FAMILIES: [(&str, &[usize]); 3] = [("neutral", &[0, 2, 3, 8, 9]), ("désavantage", &[4, 7, 10, 11]), ("combos / kills", &[1, 5, 6])];

pub static GOAL: AtomicU32 = AtomicU32::new(0);
pub fn active() -> Vec<usize> { let m = GOAL.load(Ordering::Relaxed); (0..N).filter(|i| m & (1 << i) != 0).collect() }
pub fn now() -> Option<usize> { active().first().copied() }
pub fn is(g: usize) -> bool { GOAL.load(Ordering::Relaxed) & (1 << g) != 0 }
pub const EWGF: usize = 0; pub const COMBO: usize = 1; pub const WHIFF: usize = 2;
pub const NEUTRAL: usize = 3; pub const DISADV: usize = 4; pub const KILLS: usize = 5;
pub const COMBO2: usize = 6; pub const TECH: usize = 7; pub const GRAB: usize = 8; pub const OPEN: usize = 9;
pub const HURT: usize = 10; pub const DEF: usize = 11;

const FILE: &str = "sd:/ultimate/kazuyabot/learned/objectifs.txt";

#[derive(Default, Clone, Copy)]
pub struct Measures { pub v: [f32; N], pub ok: [bool; N] }

pub struct Extra { pub combos2: u32, pub tech_ok: u32, pub tech_missed: u32, pub grab_tries: u32, pub grab_ok: u32, pub hits: u32,
                  pub def_tries: u32, pub def_punished: u32 }
pub fn measure(ewgf_hits: u32, ewgf_tries: u32, combos3: u32, minutes: f32, whiffs: u32, planned: u32,
               dealt: f32, taken: f32, kills: u32, deaths: u32, x: Extra) -> Measures {
    let mut m = Measures::default();
    let mut set = |i: usize, v: f32, ok: bool| { m.v[i] = v; m.ok[i] = ok; };
    set(EWGF, ewgf_hits as f32 / ewgf_tries.max(1) as f32, ewgf_tries >= 3);
    set(COMBO, combos3 as f32 / minutes.max(0.1), minutes >= 1.0);
    set(WHIFF, whiffs as f32 / planned.max(1) as f32, planned >= 10);
    set(NEUTRAL, dealt / taken.max(1.0), dealt + taken >= 60.0);
    set(DISADV, taken / deaths.max(1) as f32, deaths >= 1 || taken >= 100.0);
    set(KILLS, kills as f32 / deaths.max(1) as f32, kills + deaths >= 1);
    set(COMBO2, x.combos2 as f32 / minutes.max(0.1), minutes >= 1.0);
    set(TECH, x.tech_ok as f32 / (x.tech_ok + x.tech_missed).max(1) as f32, x.tech_ok + x.tech_missed >= 2);
    set(GRAB, x.grab_ok as f32 / x.grab_tries.max(1) as f32, x.grab_tries >= 2);
    set(OPEN, x.hits as f32 / minutes.max(0.1), minutes >= 1.0);
    set(HURT, taken / minutes.max(0.1), minutes >= 1.0);
    set(DEF, x.def_punished as f32 / x.def_tries.max(1) as f32, x.def_tries >= 4);
    m
}

fn score_t(i: usize, v: f32, t: f32) -> f32 {
    if HIGHER[i] { v / t } else if v <= 0.0 { 2.0 } else { t / v }
}

pub struct History { pub rows: Vec<(usize, Measures)> }
impl History {
    pub fn load() -> Self {
        let mut rows = Vec::new();
        if let Ok(t) = std::fs::read_to_string(FILE) {
            for l in t.lines() {
                let p: Vec<&str> = l.split(';').collect();
                if p.len() != 1 + 2 * N { continue; }
                let g = p[0].parse::<usize>().unwrap_or(255);
                let mut m = Measures::default();
                for i in 0..N { m.v[i] = p[1 + 2 * i].parse().unwrap_or(0.0); m.ok[i] = p[2 + 2 * i] == "1"; }
                rows.push((g, m));
            }
        }
        if rows.len() > 60 { rows.drain(..rows.len() - 60); }
        History { rows }
    }
    fn save(&self) {
        let mut s = String::new();
        for (g, m) in &self.rows {
            s.push_str(&g.to_string());
            for i in 0..N { s.push_str(&format!(";{:.3};{}", m.v[i], if m.ok[i] { 1 } else { 0 })); }
            s.push('\n');
        }
        crate::log::write_async(FILE.to_string(), s);
    }

    pub fn target(&self, i: usize) -> f32 {
        let v: Vec<f32> = self.rows.iter().rev().filter(|r| r.1.ok[i]).take(30).map(|r| r.1.v[i]).collect();
        let best = v.windows(4).map(|w| w.iter().sum::<f32>() / 4.0)
            .fold(None, |b: Option<f32>, x| Some(match b { None => x, Some(b) => if HIGHER[i] { b.max(x) } else { b.min(x) } }));
        match best {
            Some(b) if HIGHER[i] => TARGET[i].max(b * 1.10),
            Some(b) => TARGET[i].min(b * 0.90),
            None => TARGET[i],
        }
    }

    pub fn avg(&self, i: usize) -> Option<f32> {
        let v: Vec<f32> = self.rows.iter().rev().filter(|r| r.1.ok[i]).take(8).map(|r| r.1.v[i]).collect();
        (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32)
    }

    pub fn choose(&self) -> u32 {
        let mut mask = 0u32;
        for (_, fam) in FAMILIES.iter() {
            let mut sc: Vec<(usize, f32)> = fam.iter().map(|&i| (i, self.avg(i).map_or(0.5, |v| score_t(i, v, self.target(i))))).collect();
            sc.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

            let last: Vec<usize> = self.rows.iter().rev().take(3).map(|r| r.0).collect();
            let g = if last.len() == 3 && last.iter().all(|m| m & (1 << sc[0].0) != 0) && sc.len() > 1 { sc[1].0 } else { sc[0].0 };
            mask |= 1 << g;
        }
        mask
    }
}

pub fn start_match() {
    let h = History::load();
    let mask = h.choose();
    GOAL.store(mask, Ordering::Relaxed);
    for g in active() {
        let fam = FAMILIES.iter().find(|f| f.1.contains(&g)).map_or("", |f| f.0);
        let avg = h.avg(g).map_or("pas encore mesuré".to_string(), |v| format!("moyenne récente {}", fmt(g, v)));
        crate::log!("[kazuyabot] OBJECTIF DE LA PARTIE ({}) : {} ({}, cible {}) : {}", fam, NAMES[g], avg, fmt(g, h.target(g)), how(g));
    }
}

pub fn end_match(m: Measures, keep: bool) {
    let mask = GOAL.load(Ordering::Relaxed);
    if mask == 0 { return; }
    let mut h = History::load();
    for g in active() {
    let before = h.avg(g);
    let res = if !m.ok[g] { "pas assez de matière pour le mesurer".to_string() } else {
        let v = m.v[g];
        let better = before.map(|b| if HIGHER[g] { v > b } else { v < b });
        let tg = h.target(g);
        format!("{} (avant {}, cible {}) -> {}", fmt(g, v), before.map_or("-".into(), |b| fmt(g, b)), fmt(g, tg),
                match (score_t(g, v, tg) >= 1.0, better) { (true, _) => "OBJECTIF ATTEINT", (false, Some(true)) => "en progrès", (false, Some(false)) => "pas mieux : on retravaille ça", _ => "première mesure" })
    };
    crate::log!("[kazuyabot] BILAN DE L'OBJECTIF : {} : {}", NAMES[g], res);
    }

    let all: Vec<String> = (0..N).filter(|i| m.ok[*i]).map(|i| {
        let tr = h.avg(i).map_or("", |b| if (m.v[i] > b) == HIGHER[i] && (m.v[i] - b).abs() > 1e-3 { " ↑" } else if (m.v[i] - b).abs() <= 1e-3 { " =" } else { " ↓" });
        format!("{} {}{} (cible {})", short(i), fmt(i, m.v[i]), tr, fmt(i, h.target(i)))
    }).collect();
    crate::log!("[kazuyabot]     toutes les mesures : {}", all.join(" | "));
    if keep { h.rows.push((mask as usize, m)); h.save(); }
    else { crate::log!("[kazuyabot]     (partie en ligne : ce bilan n'entre pas dans l'historique des objectifs hors ligne)"); }
    GOAL.store(0, Ordering::Relaxed);
}

fn short(i: usize) -> &'static str { ["EWGF", "combos 3+/min", "dans le vide", "dégâts donnés/reçus", "encaissé/stock", "kills/stock",
                                      "combos 2+/min", "techs", "grabs", "touches/min", "dégâts reçus/min", "défenses punies"][i] }
fn fmt(i: usize, v: f32) -> String {
    match i { EWGF | WHIFF | TECH | GRAB | DEF => format!("{:.0} %", v * 100.0), DISADV | HURT => format!("{:.0} %", v), _ => format!("{:.2}", v) }
}

fn how(g: usize) -> &'static str {
    match g {
        EWGF => "EWGF en neutral seulement quand la chance de toucher dépasse 60 %, le reste du temps CDC pour se placer",
        COMBO => "les entrées de combo (crouch jab, EWGF, dftilt) valent plus, les coups isolés moins",
        WHIFF => "il engage seulement quand la chance de toucher est haute (plus de patience au contact)",
        NEUTRAL => "les coups laggy (grab, smashs, dash attack...) valent beaucoup moins en neutral",
        DISADV => "en désavantage : esquive sur place > punition chaque fois qu'elle passe, retours au rebord variés et bas",
        KILLS => "les coups qui tuent valent plus à l'engagement",
        COMBO2 => "les entrées de combo valent plus, les coups isolés moins",
        TECH => "noté à chaque partie (le tech est déjà réglé au plus juste)",
        GRAB => "le grab seulement quand il a de vraies chances de passer",
        OPEN => "plus d'engagements au contact (EWGF / crouch jab), moins d'attente",
        HURT => "moins de risques : coups laggy pénalisés, esquive sur place > punition plus souvent",
        DEF => "choix défensifs : ceux qui se font punir pèsent encore moins",
        _ => "",
    }
}
