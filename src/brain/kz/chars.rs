
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tri { Y, N, D, U }
use Tri::*;

#[derive(Clone, Copy, Debug)]
pub struct CharRoutes {
    pub name: &'static str,

    pub escape: u32,
    pub dthrow_ewgf: Tri,
    pub tsunami_ewgf: Tri,
    pub nair_ewgf: Tri, pub nair_utilt: Tri, pub nair_cjab: Tri,

    pub trip_ewgf: Tri, pub trip_utilt: Tri,
    pub cjab_ewgf: Tri,

    pub dgf_fsmash: Tri, pub dgf_tipper: Tri,

    pub end_lowest: f32, pub end_low: f32, pub end_fullhop_max: f32, pub end_shorthop_max: f32,

    pub ewgf_block: i32, pub ewgf_block_trip: bool,

    pub du_ledge: Tri,
}
#[allow(clippy::too_many_arguments)]
const fn c(name: &'static str, escape: u32, dthrow_ewgf: Tri, tsunami_ewgf: Tri, nair_ewgf: Tri, nair_utilt: Tri, nair_cjab: Tri, trip_ewgf: Tri, trip_utilt: Tri,
           cjab_ewgf: Tri, dgf_fsmash: Tri, dgf_tipper: Tri, end_lowest: i32, end_low: i32, fh: i32, sh: i32, ewgf_block: i32, ewgf_block_trip: bool, du_ledge: Tri) -> CharRoutes {
    CharRoutes { name, escape, dthrow_ewgf, tsunami_ewgf, nair_ewgf, nair_utilt, nair_cjab, trip_ewgf, trip_utilt, cjab_ewgf, dgf_fsmash, dgf_tipper,
                 end_lowest: end_lowest as f32, end_low: end_low as f32, end_fullhop_max: fh as f32, end_shorthop_max: sh as f32, ewgf_block, ewgf_block_trip, du_ledge }
}

pub const CHARS: &[CharRoutes] = &[
    c("mario", 3, Y, Y, Y, Y, Y, D, N, Y, Y, N, 14, 25, 48, 50, 3, false, Y),
    c("donkey", 4, Y, Y, Y, Y, Y, Y, Y, Y, Y, D, 22, 32, 60, 62, -1, true, N),
    c("link", 3, Y, D, Y, Y, Y, N, N, Y, Y, N, 15, 26, 51, 52, 2, false, Y),
    c("samus", 3, Y, D, Y, Y, Y, Y, N, Y, Y, N, 16, 26, 52, 54, 2, false, Y),
    c("samusd", 3, Y, D, Y, Y, Y, Y, N, Y, Y, N, 16, 26, 52, 54, 2, false, Y),
    c("yoshi", 1, N, N, D, Y, Y, Y, Y, D, Y, N, 18, 26, 51, 52, 2, false, D),
    c("kirby", 3, N, D, N, D, D, N, N, N, Y, N, 10, 20, 41, 43, 5, false, Y),
    c("fox", 2, Y, Y, Y, Y, Y, Y, N, D, N, N, 13, 19, 40, 42, 5, false, Y),
    c("pikachu", 2, N, N, D, D, D, D, Y, D, Y, D, 10, 20, 41, 43, 5, false, Y),
    c("luigi", 1, Y, N, Y, Y, Y, Y, N, Y, Y, N, 16, 25, 48, 50, 3, false, Y),
    c("ness", 3, N, D, Y, Y, Y, Y, Y, D, Y, Y, 13, 23, 47, 49, 3, false, Y),
    c("captain", 3, Y, Y, Y, Y, Y, N, N, Y, N, N, 15, 27, 51, 52, 2, false, D),
    c("purin", 1, N, D, N, N, N, Y, N, N, Y, N, 18, 22, 36, 38, 6, false, Y),
    c("peach", 3, Y, D, Y, Y, Y, N, N, D, Y, Y, 15, 25, 45, 47, 4, false, Y),
    c("daisy", 3, Y, D, Y, Y, Y, N, N, D, Y, Y, 15, 25, 45, 47, 4, false, Y),
    c("bowser", 4, Y, Y, Y, Y, Y, Y, Y, Y, Y, N, 22, 32, 62, 65, -1, true, Y),
    c("iceclimber", 3, N, Y, Y, Y, Y, D, N, Y, Y, D, 14, 24, 46, 48, 3, false, Y),
    c("sheik", 2, Y, N, Y, Y, Y, Y, N, D, Y, N, 16, 21, 40, 42, 5, false, Y),
    c("zelda", 3, Y, D, Y, Y, Y, N, N, Y, D, N, 12, 21, 43, 45, 4, false, D),
    c("mariod", 3, Y, Y, Y, Y, Y, D, D, Y, Y, N, 14, 25, 48, 50, 3, false, Y),
    c("pichu", 2, N, N, D, Y, Y, Y, Y, D, N, N, 11, 19, 34, 36, 7, false, Y),
    c("falco", 2, Y, N, Y, Y, Y, Y, N, Y, Y, N, 15, 23, 42, 44, 4, false, Y),
    c("marth", 1, Y, N, Y, Y, Y, N, N, Y, Y, N, 12, 23, 45, 47, 3, false, D),
    c("lucina", 1, Y, N, Y, Y, Y, N, N, Y, Y, N, 12, 23, 45, 47, 3, false, D),
    c("younglink", 2, Y, N, Y, Y, Y, N, N, D, D, N, 12, 21, 44, 46, 4, false, Y),
    c("ganon", 4, Y, Y, Y, Y, Y, N, N, Y, Y, N, 22, 32, 56, 58, 1, false, N),
    c("mewtwo", 3, Y, Y, Y, Y, Y, D, D, Y, Y, D, 14, 24, 42, 43, 5, false, Y),
    c("roy", 3, Y, Y, Y, Y, Y, N, N, Y, Y, N, 14, 24, 47, 49, 3, false, D),
    c("chrom", 3, Y, Y, Y, Y, Y, N, N, Y, Y, N, 14, 24, 47, 49, 3, false, D),
    c("gamewatch", 3, Y, Y, N, Y, Y, Y, N, D, Y, N, 9, 18, 39, 41, 5, false, Y),
    c("metaknight", 2, N, N, Y, Y, Y, N, N, Y, Y, N, 13, 23, 41, 43, 5, false, Y),
    c("pit", 3, Y, Y, Y, Y, Y, N, N, Y, Y, N, 14, 24, 48, 49, 3, false, N),
    c("pitb", 3, Y, Y, Y, Y, Y, N, N, Y, Y, N, 14, 24, 48, 49, 3, false, N),
    c("szerosuit", 2, Y, N, Y, Y, Y, N, N, Y, Y, N, 10, 21, 41, 43, 5, false, Y),
    c("wario", 3, Y, Y, Y, Y, Y, N, D, D, Y, N, 16, 26, 52, 54, 2, false, N),
    c("snake", 1, Y, N, Y, Y, Y, N, N, Y, Y, N, 16, 26, 52, 53, 2, false, N),
    c("ike", 4, Y, D, Y, Y, Y, N, N, Y, Y, N, 16, 26, 52, 54, 2, false, N),
    c("squirtle", 1, N, N, D, D, Y, Y, D, N, Y, N, 17, 22, 39, 41, 5, false, Y),
    c("ivysaur", 1, Y, N, Y, Y, Y, Y, Y, Y, Y, N, 14, 24, 50, 52, 3, false, Y),
    c("charizard", 1, Y, N, D, D, Y, Y, Y, D, Y, D, 18, 28, 56, 57, 1, false, D),
    c("diddy", 2, N, N, Y, Y, Y, Y, N, D, Y, D, 17, 25, 45, 47, 3, false, N),
    c("lucas", 3, N, D, Y, Y, Y, Y, D, D, Y, Y, 13, 23, 47, 49, 3, false, Y),
    c("sonic", 2, N, N, Y, Y, Y, N, N, Y, D, D, 12, 22, 44, 45, 4, false, N),
    c("dedede", 4, Y, Y, Y, Y, Y, Y, Y, Y, Y, N, 20, 30, 60, 62, -1, true, Y),
    c("olimar", 2, N, D, D, D, Y, Y, D, D, Y, Y, 10, 20, 41, 43, 5, false, Y),
    c("lucario", 3, N, D, D, Y, Y, N, N, D, Y, N, 14, 24, 46, 48, 3, false, Y),
    c("rob", 3, N, Y, Y, Y, Y, Y, Y, Y, Y, N, 16, 26, 52, 53, 2, false, D),
    c("toonlink", 2, Y, N, D, D, Y, Y, Y, D, D, Y, 17, 26, 46, 47, 3, false, Y),
    c("wolf", 2, Y, N, D, D, Y, D, N, D, N, N, 17, 27, 46, 48, 3, false, N),
    c("villager", 1, N, D, D, D, Y, Y, Y, D, D, N, 13, 23, 46, 48, 3, false, Y),
    c("megaman", 3, Y, Y, Y, Y, Y, D, D, Y, N, N, 15, 25, 50, 52, 2, false, Y),
    c("wiifit", 1, Y, D, Y, Y, Y, N, D, Y, D, D, 14, 24, 48, 49, 3, false, D),
    c("rosalina", 3, Y, D, Y, Y, Y, D, N, Y, D, Y, 12, 22, 42, 44, 4, false, Y),
    c("littlemac", 1, Y, N, Y, Y, Y, N, N, Y, N, N, 12, 22, 44, 46, 4, false, Y),
    c("greninja", 2, Y, N, N, D, Y, N, N, N, D, Y, 17, 25, 44, 46, 4, false, N),
    c("miibrawler", 2, Y, D, Y, Y, Y, Y, Y, Y, Y, N, 13, 23, 47, 49, 3, false, Y),
    c("miisword", 3, Y, Y, Y, Y, Y, D, Y, Y, Y, N, 17, 27, 49, 51, 2, false, Y),
    c("miigunner", 3, Y, Y, Y, Y, Y, Y, D, Y, Y, N, 18, 28, 51, 52, 2, false, Y),
    c("palutena", 3, Y, D, Y, Y, Y, Y, N, Y, D, N, 17, 27, 46, 47, 3, false, N),
    c("pacman", 1, Y, Y, Y, Y, Y, N, N, Y, Y, N, 14, 24, 47, 49, 3, false, Y),
    c("robin", 1, Y, D, Y, Y, Y, N, N, Y, Y, N, 14, 24, 47, 49, 3, false, Y),
    c("shulk", 3, Y, D, Y, Y, Y, N, N, Y, Y, N, 15, 25, 48, 50, 3, false, Y),
    c("bowserjr", 3, Y, Y, Y, Y, Y, Y, Y, Y, Y, D, 24, 34, 53, 55, 2, false, Y),
    c("duckhunt", 1, Y, N, N, N, Y, N, N, D, Y, N, 12, 22, 44, 45, 4, false, Y),
    c("ryu", 1, Y, D, Y, Y, Y, N, N, Y, Y, N, 15, 25, 50, 52, 2, false, Y),
    c("ken", 1, Y, D, Y, Y, Y, N, N, Y, Y, N, 15, 25, 50, 52, 2, false, Y),
    c("cloud", 3, Y, Y, Y, Y, Y, N, N, Y, Y, N, 15, 25, 49, 51, 2, false, N),
    c("corrin", 3, Y, D, Y, Y, Y, N, N, D, Y, N, 15, 25, 48, 50, 3, false, N),
    c("bayonetta", 1, Y, N, Y, Y, Y, N, N, Y, Y, N, 11, 21, 42, 43, 4, false, Y),
    c("inkling", 3, Y, Y, D, Y, Y, N, D, D, Y, N, 13, 23, 47, 49, 3, false, Y),
    c("ridley", 3, Y, Y, Y, Y, Y, N, N, Y, Y, D, 16, 26, 52, 54, 2, false, N),
    c("simon", 3, Y, Y, Y, Y, Y, N, N, Y, D, D, 16, 26, 52, 54, 2, false, N),
    c("richter", 3, Y, Y, Y, Y, Y, N, N, Y, D, D, 16, 26, 52, 54, 2, false, N),
    c("krool", 4, Y, Y, Y, Y, Y, Y, Y, Y, Y, N, 22, 32, 62, 64, -1, true, N),
    c("isabelle", 3, N, D, D, Y, Y, Y, Y, D, D, N, 12, 22, 44, 46, 4, false, Y),
    c("incineroar", 3, Y, Y, Y, Y, Y, Y, N, Y, Y, D, 18, 28, 56, 57, 1, false, N),
    c("plant", 3, N, Y, Y, Y, Y, Y, Y, Y, Y, Y, 17, 27, 54, 56, 1, false, Y),
    c("joker", 3, Y, D, Y, Y, Y, N, N, Y, Y, N, 18, 28, 46, 48, 3, false, D),
    c("hero", 3, Y, Y, Y, Y, Y, N, N, Y, Y, N, 19, 29, 50, 51, 2, false, Y),
    c("banjo", 1, Y, Y, Y, Y, Y, Y, N, Y, D, D, 16, 26, 52, 53, 2, false, D),
    c("terry", 3, Y, Y, Y, Y, Y, N, N, Y, Y, N, 16, 26, 52, 54, 2, false, Y),
    c("byleth", 3, Y, Y, Y, Y, Y, N, N, Y, D, N, 14, 24, 48, 50, 3, false, N),
    c("minmin", 3, Y, D, D, Y, Y, N, N, D, Y, N, 15, 25, 51, 52, 2, false, Y),
    c("steve", 1, N, D, Y, Y, Y, Y, N, Y, Y, D, 17, 27, 46, 48, 3, false, N),
    c("sephiroth", 3, N, Y, Y, Y, Y, N, N, Y, Y, N, 17, 27, 41, 43, 5, false, N),
    c("pyra", 3, Y, Y, Y, Y, Y, N, N, Y, Y, N, 16, 26, 48, 50, 3, false, N),
    c("mythra", 2, Y, N, Y, Y, Y, N, N, Y, Y, N, 15, 25, 46, 48, 3, false, Y),
    c("kazuya", 3, Y, Y, D, Y, Y, N, N, Y, Y, N, 17, 27, 54, 56, 1, false, Y),
    c("sora", 3, Y, D, Y, Y, Y, N, N, Y, Y, N, 15, 25, 43, 45, 4, false, N),
];

pub fn of(name: &str) -> Option<&'static CharRoutes> { CHARS.iter().find(|r| r.name == name) }

pub fn cjab_via_tsunami(name: &str) -> bool { of(name).map_or(false, |r| r.cjab_ewgf != Y && r.tsunami_ewgf == Y) }

pub fn link_factor(name: &str, prev: crate::brain::kz::data::K, next: crate::brain::kz::data::K) -> f32 {
    use crate::brain::kz::data::K;
    let Some(r) = of(name) else { return 1.0 };
    let t = match (prev, next) {
        (K::Grab, K::Ewgf) => r.dthrow_ewgf,
        (K::DFtilt1, K::Ewgf) => r.tsunami_ewgf,
        (K::Nair, K::Ewgf) => r.nair_ewgf,
        (K::Nair, K::Utilt1) => r.nair_utilt,
        (K::Nair, K::CrouchJab) => r.nair_cjab,
        (K::DBtilt, K::Ewgf) => r.trip_ewgf,
        (K::DBtilt, K::Utilt1) => r.trip_utilt,
        (K::CrouchJab, K::Ewgf) => r.cjab_ewgf,
        (K::Dgf, K::Fsmash) => r.dgf_fsmash,
        _ => U,
    };
    match t { N => 0.0, D => 0.6, _ => 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::kz::data::K;
    #[test] fn wario_goes_through_the_tsunami() {
        assert!(cjab_via_tsunami("wario"), "Wario : crouch jab > EWGF dépend, tsunami > EWGF marche");
        assert!(!cjab_via_tsunami("terry") && !cjab_via_tsunami("mario"), "Terry, Mario : crouch jab > EWGF direct");
        assert!(!cjab_via_tsunami("pikachu"), "Pikachu : ni l'un ni l'autre");
        assert_eq!(link_factor("wario", K::CrouchJab, K::Ewgf), 0.6);
        assert_eq!(link_factor("kirby", K::Grab, K::Ewgf), 0.0);
        assert_eq!(link_factor("terry", K::Nair, K::Ewgf), 1.0);
        assert_eq!(link_factor("inconnu", K::Nair, K::Ewgf), 1.0);
    }
    #[test] fn every_known_fighter_of_the_bot_has_a_row() {
        let missing: Vec<&str> = ["banjo","bayonetta","bowser","bowserjr","byleth","captain","charizard","chrom","cloud","corrin","daisy","dedede","diddy","donkey","duckhunt","falco","fox","gamewatch","ganon","greninja","hero","ike","incineroar","inkling","isabelle","ivysaur","joker","kazuya","ken","kirby","krool","link","littlemac","lucario","lucas","lucina","luigi","mario","mariod","marth","megaman","metaknight","mewtwo","miibrawler","miigunner","miisword","minmin","mythra","ness","olimar","pacman","palutena","peach","pichu","pikachu","pit","pitb","plant","purin","pyra","richter","ridley","rob","robin","rosalina","roy","ryu","samus","samusd","sephiroth","sheik","shulk","simon","snake","sonic","sora","squirtle","steve","szerosuit","terry","toonlink","villager","wario","wiifit","wolf","yoshi","younglink","zelda"]
            .into_iter().filter(|n| of(n).is_none()).collect();
        assert!(missing.is_empty(), "persos sans ligne : {:?}", missing);
    }
}
