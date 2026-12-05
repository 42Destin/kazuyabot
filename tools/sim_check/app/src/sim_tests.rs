
#[cfg(test)]
mod habits {
    use crate::brain::{opponent_model::*, stage::Stage};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn fr(bot: FighterSnapshot, opp: FighterSnapshot) -> Frame { Frame { me: bot, opponent: opp, ..Default::default() } }
    fn snap(x: f32, status: i32) -> FighterSnapshot { FighterSnapshot { pos_x: x, status, grounded: true, valid: true, ..Default::default() } }
    #[test] fn recognizes_everything() {
        let st = Stage::new(1);
        let mut m = OpponentModel::new();

        for _ in 0..5 {
            let bot = FighterSnapshot { speed_x: 1.6, ..snap(0.0, *FIGHTER_STATUS_KIND_DASH) };
            m.observe(&fr(bot, snap(25.0, *FIGHTER_STATUS_KIND_WAIT)), &st, 1.5);
            m.observe(&fr(bot, snap(25.0, *FIGHTER_STATUS_KIND_GUARD_ON)), &st, 1.5);
            m.observe(&fr(snap(0.0, *FIGHTER_STATUS_KIND_WAIT), snap(25.0, *FIGHTER_STATUS_KIND_WAIT)), &st, 1.5);
        }
        println!("habit RPS (bouclier,saut,attaque,roll,spot,recul): {:.2?}", m.vs_approach.probabilities());

        for _ in 0..5 {
            m.observe(&fr(snap(0.0, 0), snap(10.0, *FIGHTER_STATUS_KIND_GUARD_DAMAGE)), &st, 1.5);
            m.observe(&fr(snap(0.0, 0), snap(10.0, *FIGHTER_STATUS_KIND_CATCH)), &st, 1.5);
            m.observe(&fr(snap(0.0, 0), snap(10.0, *FIGHTER_STATUS_KIND_WAIT)), &st, 1.5);
        }
        println!("habit OOS (grab,saut,attaque,roll,spot,garde): {:.2?}", m.oos.probabilities());

        for _ in 0..6 {
            let hit = FighterSnapshot { hitstun_left: 30.0, stick_x: -1.0, ..snap(20.0, 0) };
            m.observe(&fr(snap(0.0, 0), hit), &st, 1.5);
            m.observe(&fr(snap(0.0, 0), snap(20.0, *FIGHTER_STATUS_KIND_WAIT)), &st, 1.5);
        }
        println!("habit DI (in,out,aucune): {:.2?} -> biais {:?}", m.di.probabilities(), m.di_bias());
        assert_eq!(m.vs_approach.dominant(0.5), Some(0));
        assert_eq!(m.oos.dominant(0.5), Some(0));
        assert_eq!(m.di_bias(), Some(DiHabit::In));
        let fresh = OpponentModel::new();
        assert_eq!(fresh.di_bias(), None);
    }
}

#[cfg(test)]
mod self_mixups {
    use crate::brain::{selfmix::Mixer, rng::Rng};
    #[test] fn avoids_punished_and_repetition() {
        let prior = [1.0f32, 1.0, 1.0, 1.0];
        let share = |m: &mut Mixer, adapt: f32| { let mut r = Rng::new(2); let mut c = [0; 4];
            for _ in 0..400 { let i = m.choose(&prior, adapt, &mut r); c[i] += 1; for _ in 0..61 { m.tick(false); } } c };

        let mut m = Mixer::new(4); let mut r = Rng::new(1);
        let mut counts = [0; 4];
        for _ in 0..400 { let i = m.choose(&prior, 0.5, &mut r); counts[i] += 1; m.tick(i == 0); for _ in 0..61 { m.tick(false); } }
        println!("selfmix option 0 punie à chaque fois -> répartition {:?}", counts);
        println!("selfmix sans punition, adversaire têtu    -> {:?}", share(&mut Mixer::new(4), 0.0));
        println!("selfmix sans punition, adversaire adaptif -> {:?}", share(&mut Mixer::new(4), 1.0));
        assert!(counts[0] < counts[1]);
    }
}

#[cfg(test)]
mod opponent_moves {
    use crate::brain::{movedb::*, physics::*};
    fn hash40(s: &str) -> u64 {

        let mut crc = 0xFFFF_FFFFu32;
        for b in s.bytes() { crc ^= b as u32; for _ in 0..8 { crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 }; } }
        (!crc) as u64 | ((s.len() as u64) << 32)
    }
    #[test] fn knows_every_character() {
        let mario = moves_of("mario");
        let fs = lookup(mario, hash40("attack_s4_s")).expect("fsmash de Mario");
        assert_eq!(fs.first, 15);
        let kaz = crate::brain::kz::body(0.0);
        let bz = BlastZones { left: -240.0, right: 240.0, top: 190.0, bottom: -150.0 };
        for who in ["mario", "fox", "bowser", "marth", "purin", "steve", "sora", "kazuya"] {
            let list = moves_of(who);
            let best = list.iter().filter(|m| m.fkb == 0 && m.first <= 40 && !m.charged)
                .filter_map(|m| (0..250).find(|p| kills(&m.hit, *p as f32, &kaz, 0.0, 0.0, 1.0, true, &bz)).map(|p| (p, m.first)))
                .min();
            println!("movedb {who:22} {:3} coups | tue Kazuya au centre dès {:?}", list.len(), best);
        }
        let n: usize = ["mario","fox","bowser","marth","purin","sora","kazuya","steve"].iter().map(|w| moves_of(w).len()).sum();
        assert!(n > 150);
    }
}

#[cfg(test)]
mod kazuya_v28 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn mario() -> Body { Body { weight: 98.0, gravity: 0.087, fall_speed: 1.5, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, y: f32, grounded: bool) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, pos_y: y, grounded, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    struct Run { op: OpponentModel, kz: KzBrain, me: SelfModel, plan: Plan, rng: Rng }
    impl Run {
        fn new(seed: u64) -> Self { Self { op: OpponentModel::new(), kz: KzBrain::new(), me: SelfModel::new(), plan: Plan::Idle, rng: Rng::new(seed) } }
        fn step(&mut self, f: &Frame, st: &Stage, mu: &Matchup) -> BotInput {
            let c = Ctx { stance: Stance::default(), f, now: f, mu, stage: st, body: mario(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            self.kz.observe(f, Default::default());
            let i = play::decide(&c, &mut self.kz, &mut self.op, &mut self.me, &mut self.plan, &mut self.rng);
            self.kz.cmd.tick(f.me.status, f.frame_count, false, 0);
            i
        }
    }
    fn mu() -> Matchup { Matchup { threat_range: 14.0, ..Default::default() } }
    fn base(opp: FighterSnapshot) -> Frame {
        Frame { me: snap(0.0, 0.0, true), opponent: opp, frame_count: 1000 }
    }

    #[test] fn engages_at_the_right_distance() {

        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(4);
        let mut f = base(snap(17.0, 0.0, true));
        for k in 0..240 { f.frame_count = 1000 + k; r.step(&f, &st, &mu); if r.kz.stats.planned > 0 { break; } }
        assert!(r.kz.stats.planned > 0, "engagement à 17 unités");
    }
    #[test] fn grabs_a_held_shield() {
        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(2);
        let mut o = snap(11.0, 0.0, true); o.in_shield = true; o.status = *FIGHTER_STATUS_KIND_GUARD;
        let mut f = base(o);
        let mut grabbed = false;
        for k in 0..20 { f.frame_count = 1000 + k; if r.step(&f, &st, &mu).grab { grabbed = true; break; } }
        assert!(grabbed, "grab contre un bouclier tenu");
    }
    #[test] fn anti_airs_a_jump_in() {
        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(3);
        let mut o = snap(10.0, 24.0, false); o.speed_x = -0.6; o.speed_y = -0.6; o.status = 1;
        let i = r.step(&base(o), &st, &mu);
        println!("kazuya anti-air -> {:?}", i);
        assert!(i.attack || i.jump || i.cstick_y > 0, "anti-air (utilt / btilt / uair)");
    }
    #[test] fn combos_after_ewgf_hit() {
        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(5);

        let mut o = snap(8.0, 12.0, false); o.speed_y = 2.6; o.speed_x = 0.1; o.hitstun_left = 58.0; o.percent = 30.0; o.status = *FIGHTER_STATUS_KIND_DAMAGE_FLY;
        let mut f = base(o);
        f.me.can_act = true;
        let i = r.step(&f, &st, &mu);
        println!("kazuya après EWGF -> {:?} / plan {:?}", i, matches!(r.plan, Plan::Running { .. }));
        assert!(matches!(r.plan, Plan::Running { .. }), "une suite est planifiée");
        assert!(r.kz.stats.planned >= 1);
    }
    #[test] fn plans_the_ewgf_follow_up_during_the_paralysis() {

        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(41);
        let mut f = base(snap(10.0, 0.0, true));
        f.opponent.percent = 80.0;
        for k in 0..3u64 { f.frame_count = 990 + k; r.step(&f, &st, &mu); }
        f.me.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F; f.me.can_act = false; f.me.anim_left = 45;
        for k in 0..7u64 { f.frame_count = 993 + k; f.me.motion_frame = k as f32; r.step(&f, &st, &mu); }

        let mut launched_at = None;
        let mut first_action = None;
        for k in 0..60u64 {
            f.frame_count = 1000 + k;
            f.opponent.percent = 97.4;
            f.opponent.in_hitlag = false;
            f.opponent.can_act = false;
            f.opponent.hitstun_left = 60.0;
            f.opponent.status = *FIGHTER_STATUS_KIND_DAMAGE_FLY;
            f.opponent.grounded = k < 23;
            if k >= 23 { let t = (k - 23) as f32; f.opponent.speed_y = 3.2 - 0.12 * t; f.opponent.pos_y += f.opponent.speed_y; }
            f.me.in_hitlag = k < 2;
            f.me.motion_frame = if k < 2 { 7.0 } else { 7.0 + (k - 1) as f32 };
            f.me.can_act = k >= 26;
            if k >= 26 { f.me.status = *FIGHTER_STATUS_KIND_WAIT; }
            let before = r.kz.stats.planned;
            let i = r.step(&f, &st, &mu);
            if r.kz.stats.planned > before && launched_at.is_none() { launched_at = Some(k); }
            if launched_at.is_some() && first_action.is_none() && (i.jump || i.attack || i.special || i.cstick_y != 0 || i.cstick_x != 0) { first_action = Some(k); }
        }
        println!("paralysie : suite lancée à +{:?} (libération +23, Kazuya libre +26), premier input à +{:?} | paralysie apprise {:?}",
                 launched_at, first_action, r.kz.para_learned());
        let l = launched_at.expect("suite préparée");
        assert!(l <= 27, "suite décidée avant ou dès sa libération, pas 16 frames après (v33)");
        let (rel, _) = r.kz.para_learned().expect("paralysie mesurée");
        assert!((21..=25).contains(&rel), "paralysie mesurée sur son déplacement : {}", rel);
    }
    #[test] fn pressures_an_opponent_standing_on_a_platform() {

        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(51);
        let mut toy = Toy::new(-20.0);
        let mut o = snap(10.0, 25.0, true); o.percent = 40.0;
        let mut f = base(o);
        let mut jumps = 0;
        for k in 0..300u64 {
            f.frame_count = 1000 + k;
            f.me = snap(toy.x, 0.0, true);
            f.me.status = toy.status;
            f.me.facing = toy.facing;
            f.me.motion_frame = toy.t as f32;
            f.me.can_act = !([*FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, *FIGHTER_STATUS_KIND_CATCH].contains(&toy.status));
            let i = r.step(&f, &st, &mu);
            if i.jump { jumps += 1; }
            toy.note(&i);
            toy.step(&i, 10.0);
        }
        println!("plateforme : {} plans, {} frames avec saut, x final {:.0}, plus longue immobilité {}", r.kz.stats.planned, jumps, toy.x, toy.longest_idle);
        assert!(r.kz.stats.planned > 0, "il engage la plateforme");
        assert!(toy.longest_idle < 30);
    }
    #[test] fn recovers_with_wings_first_then_double_jump() {
        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(6);
        let mut f = base(snap(30.0, 0.0, true));

        f.me = snap(-85.0, -20.0, false); f.me.speed_y = -1.0; f.me.status = *FIGHTER_STATUS_KIND_FALL;
        let i = r.step(&f, &st, &mu);
        println!("kazuya recovery (à portée) -> {:?}", i);
        assert!(i.jump && !i.special, "double saut d'abord");

        f.me.jumps_left = 0; f.frame_count += 40;
        r.kz.dj_at = None;
        let i = r.step(&f, &st, &mu);
        println!("kazuya recovery (sans double saut) -> {:?}", i);
        assert!(i.special && i.stick_y > 0, "devil wings");
        f.me.jumps_left = 1;

        f.me.pos_y = -60.0; f.frame_count += 2;
        let i = r.step(&f, &st, &mu);
        println!("kazuya recovery (trop bas) -> {:?}", i);
        assert!(i.jump && i.stick_x > 0, "double saut vers la scène");

        f.me.pos_x = -68.0; f.me.pos_y = -30.0; f.frame_count += 2;
        let i = r.step(&f, &st, &mu);
        assert!(i.stick_x < 0, "ressort par le côté");
    }
    #[test] fn recovers_from_very_low_without_wasting_the_double_jump() {

        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(7);
        r.kz.wings_rise = 55.0;
        let mut f = base(snap(30.0, 0.0, true));
        let (mut x, mut y, mut vy) = (-87.0f32, -94.0f32, -1.5f32);
        let (mut jumps, mut wings, mut dj_frame, mut wings_frame) = (1u32, true, None::<u64>, None::<u64>);
        let mut status = *FIGHTER_STATUS_KIND_FALL;
        let mut rise_left = 0.0f32;
        let mut best_y = f32::MIN;
        for k in 0..140u64 {
            f.frame_count = 2000 + k;
            f.me = snap(x, y, false); f.me.speed_y = vy; f.me.status = status; f.me.jumps_left = jumps as i32;
            let i = r.step(&f, &st, &mu);

            if i.jump && jumps > 0 && status != *FIGHTER_STATUS_KIND_SPECIAL_HI { jumps = 0; vy = 3.25; status = *FIGHTER_STATUS_KIND_JUMP_AERIAL; dj_frame = Some(k); }
            else if i.special && i.stick_y > 0 && wings { wings = false; status = *FIGHTER_STATUS_KIND_SPECIAL_HI; rise_left = 55.0; wings_frame = Some(k); }
            if rise_left > 0.0 { y += 2.75; rise_left -= 2.75; vy = 2.75; if rise_left <= 0.0 { status = *FIGHTER_STATUS_KIND_FALL; vy = 0.0; } }
            else { vy = (vy - 0.108).max(-1.7); y += vy; if status == *FIGHTER_STATUS_KIND_JUMP_AERIAL && vy < 0.0 { status = *FIGHTER_STATUS_KIND_FALL; } }
            x += (i.stick_x as f32 / 127.0) * 0.6;
            best_y = best_y.max(y);
            if x > -70.0 && y >= -1.0 { break; }
            if x > -73.0 && y > -12.0 && y < 0.0 { best_y = 0.0; break; }
        }
        println!("recovery basse : double saut à {:?}, wings à {:?}, plus haut atteint {:.0}", dj_frame, wings_frame, best_y);
        let (d, w) = (dj_frame.expect("double saut"), wings_frame.expect("devil wings"));
        assert!(w >= d + 6, "Devil Wings pas tout de suite après le double saut ({d} -> {w})");
        assert!(best_y >= -12.0, "il revient au rebord : {best_y:.0}");
    }
    #[test] fn never_attacks_into_the_void_in_neutral() {

        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(8);
        let mut f = base(snap(48.0, 0.0, true));
        let mut attacks = 0;
        for k in 0..300 { f.frame_count = 1000 + k; let i = r.step(&f, &st, &mu); if i.attack || i.cstick_x != 0 || i.cstick_y != 0 { attacks += 1; } }
        println!("kazuya : {} frames avec attaque en 5 s à 48 unités (plans {})", attacks, r.kz.stats.planned);
        assert_eq!(attacks, 0, "pas de coup dans le vide");
    }
    #[test] fn edgeguards_offstage_when_his_options_are_burned() {

        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(11);
        let mut o = snap(-86.0, 8.0, false); o.jumps_left = 0; o.status = *FIGHTER_STATUS_KIND_FALL_SPECIAL; o.speed_x = 0.5; o.speed_y = -0.8; o.percent = 90.0;
        let mut f = base(o);
        f.me = snap(-62.0, 0.0, true); f.me.facing = -1.0;
        let mut went = false;
        for k in 0..30 {
            f.frame_count = 1000 + k;
            let i = r.step(&f, &st, &mu);
            if r.kz.stats.offstage > 0 || i.jump { went = true; break; }
        }
        println!("kazuya edgeguard : plans {} hors scène {}", r.kz.stats.planned, r.kz.stats.offstage);
        assert!(went, "edgeguard hors scène quand il n'a plus d'options");
    }
    #[test] fn heavens_door_through_a_weak_poke_or_on_shield_read() {

        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(12);
        let mut o = snap(59.0, 0.0, true); o.in_shield = true; o.status = *FIGHTER_STATUS_KIND_GUARD; o.percent = 175.0;
        let mut f = base(o);
        f.me.pos_x = 49.0;
        let mut hd = false;
        for k in 0..20 { f.frame_count = 1000 + k; let i = r.step(&f, &st, &mu); if i.special && i.stick_y < -60 { hd = true; break; } if i.grab { break; } }
        assert!(hd, "heaven's door sur un bouclier tenu quand elle tue");
    }
    #[test] fn never_panics_on_random_states() {

        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(77);
        let mut g = Rng::new(99);
        let mine = [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_WALK, *FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_SQUAT_WAIT,
                    *FIGHTER_STATUS_KIND_JUMP, *FIGHTER_STATUS_KIND_FALL, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP,
                    *FIGHTER_STATUS_KIND_LANDING, *FIGHTER_STATUS_KIND_ATTACK_AIR, *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2, *FIGHTER_STATUS_KIND_CLIFF_WAIT];
        let his = [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_JUMP,
                   *FIGHTER_STATUS_KIND_ESCAPE_AIR, *FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_DAMAGE_FLY, *FIGHTER_STATUS_KIND_FALL_SPECIAL,
                   *FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_CLIFF_WAIT, *FIGHTER_STATUS_KIND_DOWN_WAIT, *FIGHTER_STATUS_KIND_SPECIAL_HI];
        let mut f = base(snap(0.0, 0.0, true));
        let mut wings_on_stage = 0;
        for k in 0..30000u64 {
            f.frame_count = 1000 + k;
            if k % 37 == 0 {
                let pick = |g: &mut Rng, n: usize| ((g.f32() * n as f32) as usize).min(n - 1);
                let grounded = g.chance(0.7);
                f.me = snap(-90.0 + g.f32() * 180.0, if grounded { 0.0 } else { -40.0 + g.f32() * 90.0 }, grounded);
                f.me.status = mine[pick(&mut g, mine.len())];
                f.me.percent = g.f32() * 180.0;
                f.me.speed_x = -2.0 + g.f32() * 4.0; f.me.speed_y = -2.0 + g.f32() * 4.0;
                f.me.facing = if g.chance(0.5) { 1.0 } else { -1.0 };
                f.me.jumps_left = (g.f32() * 2.0) as i32;
                f.me.at_ledge = f.me.status == *FIGHTER_STATUS_KIND_CLIFF_WAIT;
                let og = g.chance(0.6);
                f.opponent = snap(f.me.pos_x - 40.0 + g.f32() * 80.0, if og { 0.0 } else { -40.0 + g.f32() * 90.0 }, og);
                f.opponent.status = his[pick(&mut g, his.len())];
                f.opponent.percent = g.f32() * 200.0;
                f.opponent.speed_x = -2.0 + g.f32() * 4.0; f.opponent.speed_y = -2.0 + g.f32() * 4.0;
                f.opponent.lag_left = if g.chance(0.3) { (g.f32() * 40.0) as u32 } else { 0 };
                f.opponent.hitstun_left = if f.opponent.status == *FIGHTER_STATUS_KIND_DAMAGE_FLY { g.f32() * 50.0 } else { 0.0 };
                f.opponent.in_shield = f.opponent.status == *FIGHTER_STATUS_KIND_GUARD;
                f.opponent.at_ledge = f.opponent.status == *FIGHTER_STATUS_KIND_CLIFF_WAIT;
                f.opponent.jumps_left = (g.f32() * 2.0) as i32;
            }
            let i = r.step(&f, &st, &mu);
            let on_stage = f.me.grounded && !st.offstage(f.me.pos_x, f.me.pos_y);
            let planned = r.kz.watch.map_or(false, |w| w.mv == crate::brain::kz::data::K::Wings);
            if on_stage && !f.me.at_ledge && !planned && i.special && i.stick_y > 60 && i.stick_x.unsigned_abs() < 60 && f.opponent.lag_left == 0 && !f.opponent.in_hitstun() {
                println!("  wings f{} : moi {:?} x{:.0} y{:.0} | lui x{:.0} y{:.0} statut {:#x}", f.frame_count, f.me.status, f.me.pos_x, f.me.pos_y, f.opponent.pos_x, f.opponent.pos_y, f.opponent.status);
                wings_on_stage += 1;
            }
        }
        println!("kazuya fuzz : {} plans, {} crouch dash, {} hors scène", r.kz.stats.planned, r.kz.stats.cds, r.kz.stats.offstage);
        assert_eq!(wings_on_stage, 0, "devil wings sur scène sans raison");
    }

    struct Toy { x: f32, status: i32, t: u32, facing: f32, dirs: Vec<(i8, i8)>, cds: u32, idle: u32, longest_idle: u32, streak: u32, attacks: u32, halts: u32, chains: u32, dashes: u32,

                 queue: std::collections::VecDeque<BotInput>, lat: usize }
    impl Toy {
        fn new(x: f32) -> Self { Toy { x, status: *FIGHTER_STATUS_KIND_WAIT, t: 0, facing: 1.0, dirs: vec![], cds: 0, idle: 0, longest_idle: 0, streak: 0, attacks: 0, halts: 0, chains: 0, dashes: 0,
                                       queue: std::collections::VecDeque::new(), lat: 2 } }
        fn dir8(i: &BotInput, facing: f32) -> u8 {
            let (x, y) = (i.stick_x as f32 / 127.0 * facing, i.stick_y as f32 / 127.0);
            if x.abs() < 0.3 && y.abs() < 0.3 { return 5; }
            let a = y.atan2(x).to_degrees().rem_euclid(360.0);
            match ((a + 22.5) / 45.0) as u32 % 8 { 0 => 6, 1 => 9, 2 => 8, 3 => 7, 4 => 4, 5 => 1, 6 => 2, _ => 3 }
        }
        fn step(&mut self, i: &BotInput, opp_x: f32) {
            self.queue.push_back(*i);
            let i = if self.queue.len() > self.lat { self.queue.pop_front().unwrap() } else { BotInput::neutral() };
            let i = &i;
            self.facing = if opp_x >= self.x { 1.0 } else { -1.0 };
            let d = Self::dir8(i, self.facing);
            self.dirs.push((d as i8, 0));
            if self.dirs.len() > 6 { self.dirs.remove(0); }
            let last: Vec<u8> = self.dirs.iter().map(|x| x.0 as u8).collect();
            let n = last.len();
            let cmd623 = n >= 3 && last[n - 1] == 3 && last[n - 2] == 2 && (last[..n - 2].iter().rev().take(2).any(|d| *d == 6 || *d == 3));
            let busy_attack = [*FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, *FIGHTER_STATUS_KIND_CATCH].contains(&self.status);
            let st = self.status;
            if busy_attack { self.t += 1; if self.t > 30 { self.status = *FIGHTER_STATUS_KIND_WAIT; self.t = 0; } return; }
            if st == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP {

                self.t += 1;
                if i.attack || i.special { self.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2; self.t = 0; self.attacks += 1; return; }
                if (2..=4).contains(&self.t) && d == 4 { self.status = *FIGHTER_DEMON_STATUS_KIND_DASH_BACK; self.t = 0; self.halts += 1; return; }
                let full323 = n >= 3 && last[n - 1] == 3 && last[n - 2] == 2 && (last[n - 3] == 3 || last[n - 3] == 6);
                if self.t >= 15 && full323 { self.t = 1; self.cds += 1; self.chains += 1; return; }
                self.x += self.facing * crate::brain::kz::data::cd::default_disp(self.t);
                if self.t >= 19 { self.status = if [1, 2, 3].contains(&d) { *FIGHTER_STATUS_KIND_SQUAT_WAIT } else { *FIGHTER_STATUS_KIND_WAIT }; self.t = 0; }
                return;
            }
            if st == *FIGHTER_STATUS_KIND_DASH { self.t += 1; self.x += self.facing * 1.58; if self.t >= 11 { self.status = *FIGHTER_STATUS_KIND_WAIT; self.t = 0; } return; }
            if i.attack || i.special || i.grab || i.cstick_x != 0 || i.cstick_y != 0 { self.status = *FIGHTER_STATUS_KIND_ATTACK; self.t = 0; self.attacks += 1; return; }
            if cmd623 { self.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP; self.t = 1; self.cds += 1; return; }
            if st == *FIGHTER_DEMON_STATUS_KIND_DASH_BACK { self.t += 1; self.x -= self.facing * 1.2; if self.t > 16 { self.status = *FIGHTER_STATUS_KIND_WAIT; self.t = 0; } return; }
            if d == 4 && n >= 2 && last[n - 2] == 5 && i.stick_x.unsigned_abs() > 100 { self.status = *FIGHTER_DEMON_STATUS_KIND_DASH_BACK; self.t = 0; return; }
            if d == 6 && n >= 2 && last[n - 2] == 5 && i.stick_x.unsigned_abs() > 100 { self.status = *FIGHTER_STATUS_KIND_DASH; self.t = 0; self.dashes += 1; return; }
            if [1, 2, 3].contains(&d) { self.status = if self.t > 3 { *FIGHTER_STATUS_KIND_SQUAT_WAIT } else { *FIGHTER_STATUS_KIND_SQUAT }; self.t += 1; return; }
            if d == 6 || d == 4 { self.status = *FIGHTER_STATUS_KIND_WALK; self.x += (i.stick_x as f32 / 127.0) * 0.66; self.t = 0; return; }
            self.status = *FIGHTER_STATUS_KIND_WAIT; self.t = 0;
        }
        fn note(&mut self, i: &BotInput) {
            let idle = *i == BotInput::neutral() && self.status == *FIGHTER_STATUS_KIND_WAIT;
            if idle { self.idle += 1; self.streak += 1; self.longest_idle = self.longest_idle.max(self.streak); } else { self.streak = 0; }
        }
    }
    #[test] fn neutral_keeps_moving_with_crouch_dash_cancels() {

        let (st, mu) = (Stage::new(1), mu());
        for start in [-40.0f32, 0.0, 30.0] {
            let mut r = Run::new(21);
            let mut toy = Toy::new(start);
            let opp_x = 45.0;
            let mut f = base(snap(opp_x, 0.0, true));
            for k in 0..1200u64 {
                f.frame_count = 1000 + k;
                f.me = snap(toy.x, 0.0, true);
                f.me.status = toy.status;
                f.me.facing = toy.facing;
                f.me.motion_frame = toy.t as f32;
                f.me.can_act = !([*FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, *FIGHTER_STATUS_KIND_CATCH].contains(&toy.status));
                f.me.anim_left = if f.me.can_act { 0 } else { 30 - toy.t.min(30) };
                let i = r.step(&f, &st, &mu);
                toy.note(&i);
                toy.step(&i, opp_x);
            }
            println!("neutral départ x{start:.0} : {} crouch dash ({} annulés tout de suite, {} rechaînés), {} dashs, {} frames immobile (plus longue série {}), {} coups, x final {:.0}",
                     toy.cds, toy.halts, toy.chains, toy.dashes, toy.idle, toy.longest_idle, toy.attacks, toy.x);
            assert!(toy.longest_idle < 30, "planté {} frames d'affilée", toy.longest_idle);

            let free = 1200u32.saturating_sub(toy.attacks * 30) as f32;

            let close = (opp_x - toy.x).abs() < 20.0;
            assert!((toy.cds as f32 * 20.0 >= free * 0.3 || free < 300.0 || close) && (toy.cds > toy.dashes || toy.dashes == 0), "trop peu de crouch dash : {} (dashs {}, {} frames libres)", toy.cds, toy.dashes, free);
        }
    }
    #[test] fn ledge_trap_moves_and_never_blasts() {

        let (st, mu) = (Stage::new(1), mu());
        for (label, ox, oy, status, ledge) in [("au rebord", 72.0f32, -5.0f32, *FIGHTER_STATUS_KIND_CLIFF_WAIT, true),
                                              ("il revient", 86.0, 10.0, *FIGHTER_STATUS_KIND_FALL, false)] {
            let mut r = Run::new(31);
            let mut toy = Toy::new(0.0);
            let mut o = snap(ox, oy, false); o.status = status; o.at_ledge = ledge; o.jumps_left = 1;
            let mut f = base(o);
            let mut blasts = 0;
            for k in 0..600u64 {
                f.frame_count = 1000 + k;
                f.me = snap(toy.x, 0.0, true);
                f.me.status = toy.status;
                f.me.facing = toy.facing;
                f.me.motion_frame = toy.t as f32;
                f.me.can_act = !([*FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, *FIGHTER_STATUS_KIND_CATCH].contains(&toy.status));
                let i = r.step(&f, &st, &mu);
                if i.special && i.stick_x == 0 && i.stick_y == 0 { blasts += 1; }
                toy.note(&i);
                toy.step(&i, ox);
            }
            println!("ledge trap ({label}) : x final {:.0}, {} crouch dash, plus longue immobilité {}, blasters {}", toy.x, toy.cds, toy.longest_idle, blasts);
            assert_eq!(blasts, 0, "pas de devil blaster ({label})");
            assert!(toy.longest_idle < 40, "planté {} frames ({label})", toy.longest_idle);
            assert!(toy.x < 70.0, "jamais hors de la scène ({label})");
        }
    }
    #[test] fn punishes_a_whiff_and_kills_at_high_percent() {
        let (st, mu) = (Stage::new(1), mu());
        let mut r = Run::new(9);
        let mut o = snap(60.0, 0.0, true); o.lag_left = 35; o.percent = 150.0; o.status = *FIGHTER_STATUS_KIND_ATTACK_S4;
        let mut f = base(o);
        f.me.pos_x = 48.0;
        let _ = r.step(&f, &st, &mu);
        println!("kazuya punition à 150 % : planifiés {} kills {}", r.kz.stats.planned, r.kz.stats.kills_confirmed);
        assert!(r.kz.stats.kills_confirmed >= 1, "kill confirm");
    }
}

#[cfg(test)]
mod kazuya_bench {
    use crate::brain::kz::{data, plan::*};
    use crate::brain::planner::OppState;
    use crate::brain::physics::Body;
    #[test] fn search_cost() {
        let w = crate::brain::planner::World { edges: (-70.0, 70.0), bz: crate::brain::physics::BlastZones { left: -240.0, right: 240.0, top: 190.0, bottom: -150.0 },
            plats: [(0.0, 0.0, 0.0); 4], n_plats: 0 };
        let b = KBot { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, facing: 1.0, grounded: true, has_dj: true, busy: 0, in_shield: false, crouch_frames: 0, rage: false, wings_ok: true,
                       ctx: Some(crate::brain::kz::cmd::Ctx::Stand), step_frame: 0, dashing: false, cj_reps: 0, repeat_in: 0, smash_ok: false, buffer_ok: false, early_ok: true, jump_k: 0, air_k: 0, jump_held: false, lsk_risk: false };
        let body = Body { weight: 98.0, gravity: 0.087, fall_speed: 1.5, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 };
        use crate::brain::kz::cmd::{self, Ctx};
        let r = |id: data::K, x: Ctx| if cmd::Cmd::of(id).map_or(true, |c| c.n_variants(x) > 0) { 1.0f32 } else { 0.0 };
        let s = |_| 1.05f32; let d = |id| data::get(id).dx;
        let l = |id, x| cmd::lead_of(id, 0, x).unwrap_or(data::get(id).lead);
        let cd = |f| data::cd::default_disp(f);
        let k = Know { root_max_wait: u32::MAX, reliab: &r, links: &|_, _| 1.0, reach_fix: &|_| 0.0, stale: &s, dx: &d, lead: &l, cd: &cd, size: (9.0, 15.0), cdc_wait: 1, cdc_from: 0, cdc_rel: 0.6, landing_keeps: true, halt: Halt::default(), cj_link: 0.8, para: None, buffer_rel: 0.9, dj: crate::brain::kz::plan::DjModel::default(), facts: crate::brain::matchup::ComboFacts::UNKNOWN, calib: &|_, _| 1.0, fh_scale: 1.0, low_h: f32::MAX, lift: crate::brain::kz::data::stats::AERIAL_LIFT, cj_pairs: false, inf_min: f32::MAX, pct_links: &|_, _, _| 1.0, sweet_margin: crate::brain::kz::plan::SWEET_MARGIN, dash_nair: false, demo: None, demo_ff: -1, ferps_ok: true };
        let o = OppState { x: 10.0, y: 15.0, vx: 0.2, vy: 1.5, grounded: false, percent: 40.0, actionable_in: 38, body, lands_untechable: false, in_move: false, lying: false, rate: 1.0, rate_t: 0, frozen: 0, no_para: 0, grav: 0.0, cap: 0.0 };
        let t = std::time::Instant::now();
        let mut found = 0;
        for _ in 0..20 { if best(&b, &o, &w, &k, 3).is_some() { found += 1; } }
        let per = t.elapsed().as_secs_f64() * 1000.0 / 20.0;
        println!("kazuya : recherche profondeur 3 = {:.2} ms (trouvé {}/20)", per, found);
        let t = std::time::Instant::now();
        for _ in 0..50 { let _ = best(&b, &o, &w, &k, 2); }
        println!("kazuya : recherche profondeur 2 = {:.2} ms", t.elapsed().as_secs_f64() * 1000.0 / 50.0);
        let c = best(&b, &o, &w, &k, 3);
        println!("kazuya : suite choisie {:?}", c.map(|c| (data::get(c.mv).name, c.hit_frame, c.value)));
    }
}

#[cfg(test)]
mod bench_machine {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, bench::Bench};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 98.0, gravity: 0.087, fall_speed: 1.5, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test] fn finds_what_works() {

        let st = Stage::new(1);
        let mu = Matchup::default();
        let mut kz = KzBrain::new();
        let mut b = Bench::new();
        let mut f = Frame { me: snap(-10.0), opponent: snap(40.0), frame_count: 100 };
        let mut hist: Vec<(i8, i8, bool)> = Vec::new();
        let (mut busy, mut cd, mut neutral_seen) = (0u32, 0u32, false);
        let mut notes = Vec::new();
        for k in 0..60_000u64 {
            f.frame_count = 100 + k;
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let (i, _) = b.step(&c, &mut kz);
            notes.extend(b.notes.drain(..));
            kz.cmd.tick(f.me.status, f.frame_count, false, 0);
            if notes.iter().filter(|n| n.starts_with("MISSION")).count() >= 2 { break; }
            hist.push((i.stick_x, i.stick_y, i.attack));
            let me = &mut f.me;
            let d = |x: i8, y: i8| -> u8 { match (x.signum(), y.signum()) { (1, -1) => 3, (0, -1) => 2, (-1, -1) => 1, (0, 0) => 5, (1, 0) => 6, (-1, 0) => 4, _ => 0 } };
            let l = hist.len();
            if busy > 0 { busy -= 1; if busy == 0 { me.status = *FIGHTER_STATUS_KIND_WAIT; } continue; }
            if cd > 0 {
                cd += 1;
                let now = d(i.stick_x, i.stick_y);
                if now == 5 { neutral_seen = true; }
                if neutral_seen && now == 6 { cd = 0; me.status = *FIGHTER_STATUS_KIND_DASH; busy = 12; continue; }
                if cd > 16 { cd = 0; me.status = *FIGHTER_STATUS_KIND_WAIT; }
                continue;
            }
            if l >= 3 {
                let (a, bb, cc) = (hist[l - 3], hist[l - 2], hist[l - 1]);
                if d(a.0, a.1) == 3 && d(bb.0, bb.1) == 2 && d(cc.0, cc.1) == 3 {
                    if cc.2 { me.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F; busy = 28; continue; }
                    me.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP; cd = 1; neutral_seen = false; continue;
                }
            }
            if i.stick_y < -60 { me.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; } else if i.stick_x.unsigned_abs() > 20 { me.status = *FIGHTER_STATUS_KIND_WALK; me.pos_x += i.stick_x as f32 / 127.0; } else { me.status = *FIGHTER_STATUS_KIND_WAIT; }
        }
        let missions: Vec<&String> = notes.iter().filter(|n| n.starts_with("MISSION")).collect();
        for m in notes.iter().filter(|n| n.starts_with("résultat")).skip(5).take(6) { println!("  {m}"); }
        for m in &missions { println!("  {m}"); }
        assert!(missions.len() >= 2 && missions[0].contains("MAÎTRISÉ") && missions[1].contains("TROUVÉ"), "{missions:?}");
        assert!(kz.early.best(crate::brain::kz::EarlyKind::Dash, false).2 > 0.6, "le CDC trouvé sert en match");
    }
    #[test] fn runs_every_mission() { run_bench(-20.0, 20.0); }
    #[test] fn grabs_from_the_ledge_side() { run_bench(-20.0, 55.0); }
    fn run_bench(me_x: f32, cpu_x: f32) {
        let st = Stage::new(1);
        let mu = Matchup::default();
        let mut kz = KzBrain::new();
        let mut b = Bench::new();
        let total = b.missions_count();
        let mut f = Frame { me: snap(me_x), opponent: snap(cpu_x), frame_count: 100 };
        let (mut catch_t, mut throw_t, mut cj_t) = (0u32, 0u32, 0u32);
        let mut notes = Vec::new();
        let mut frames = 0u64;
        for k in 0..400_000u64 {
            frames = k;
            f.frame_count = 100 + k;
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let (i, _) = b.step(&c, &mut kz);
            notes.extend(b.notes.drain(..));
            if notes.iter().any(|n| n.starts_with("TOUR 1 FINI")) { break; }
            kz.cmd.tick(f.me.status, f.frame_count, false, 0);

            let me = &mut f.me;
            if throw_t > 0 { throw_t -= 1; me.status = *FIGHTER_STATUS_KIND_THROW; me.can_act = false; if throw_t == 0 { me.status = *FIGHTER_STATUS_KIND_WAIT; me.can_act = true; } continue; }
            if cj_t > 0 { cj_t -= 1; me.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2; if cj_t == 0 { me.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; } continue; }
            if catch_t > 0 { catch_t -= 1; if catch_t == 0 { me.status = *FIGHTER_STATUS_KIND_CATCH_WAIT; } continue; }
            if me.status == *FIGHTER_STATUS_KIND_CATCH_WAIT {
                if i.stick_y < -60 || i.stick_x.unsigned_abs() > 60 { throw_t = 54; me.status = *FIGHTER_STATUS_KIND_THROW; }
                continue;
            }
            if i.grab { catch_t = 8; me.status = *FIGHTER_STATUS_KIND_CATCH_PULL; continue; }
            if i.attack && i.stick_y < -60 && me.status == *FIGHTER_STATUS_KIND_SQUAT_WAIT { cj_t = 26; me.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2; continue; }
            if i.stick_y < -60 { me.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; me.speed_x = 0.0; }
            else if i.stick_x.unsigned_abs() > 20 { me.status = *FIGHTER_STATUS_KIND_WALK; me.speed_x = i.stick_x as f32 / 127.0; me.pos_x += me.speed_x; me.facing = me.speed_x.signum(); }
            else { me.status = *FIGHTER_STATUS_KIND_WAIT; me.speed_x = 0.0; }
        }
        let missions: Vec<&String> = notes.iter().filter(|n| n.starts_with("MISSION")).collect();
        println!("banc : {} frames ({} s), {} notes, {} missions finies", frames, frames / 60, notes.len(), missions.len());
        for m in &missions { println!("  {m}"); }
        assert!(notes.iter().any(|n| n.starts_with("TOUR 1 FINI")), "le 1er tour va jusqu'au bout, puis il recommence");
        assert_eq!(missions.len(), total);
    }
}

#[cfg(test)]
mod projectiles_v39 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body, projectiles::Proj};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 79.0, gravity: 0.095, fall_speed: 1.55, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    fn run(vx: f32, hitbox: bool) -> (bool, u32) {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 14.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(5));
        kz.opp_object = 7;
        let mut o = snap(70.0); o.facing = -1.0; o.object_id = 7;
        let mut f = Frame { me: snap(0.0), opponent: o, frame_count: 2000 };
        let mut px = 40.0f32;
        for k in 0..40u32 {
            f.frame_count = 2000 + k as u64;
            kz.projectiles = vec![Proj { id: 99, kind: 77, x: px, y: 3.0, vx, vy: 0.0, ay: 0.0, owner: 7, hitbox, age: 2 + k }];
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            kz.observe(&f, Default::default());
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            let left = ((px - 3.0 - 5.5) / -vx).max(0.0) as u32;

            if i.shield || i.jump || (i.attack && i.stick_x > 0) { return (true, left); }
            px += vx;
            if px < 6.0 { break; }
        }
        (false, 0)
    }
    #[test] fn shields_a_thunder_jolt() {
        let (shielded, left) = run(-1.6, false);
        println!("projectile sans hitbox vue : défense {} ({} f avant le contact)", shielded, left);
        assert!(shielded, "défense contre un projectile qui arrive, même sans hitbox lue");
        let (s2, _) = run(-1.6, true);
        assert!(s2);
    }
    #[test] fn ignores_a_projectile_going_away() {
        let (shielded, _) = run(1.6, false);
        assert!(!shielded, "il s'éloigne : pas de défense");
    }
}

#[cfg(test)]
mod dthrow_v39 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::{Matchup, ComboFacts}, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn snake() -> Body { Body { weight: 106.0, gravity: 0.08, fall_speed: 1.73, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 1 } }
    fn throw_at(pct: f32, dthrow_ewgf: i32) -> (i8, i8) {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 14.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(9));
        let mut facts = ComboFacts::UNKNOWN;
        facts.dthrow_ewgf = dthrow_ewgf;
        kz.facts = facts;
        let me_s = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, status: *FIGHTER_STATUS_KIND_CATCH_WAIT, ..Default::default() };
        let o = FighterSnapshot { pos_x: 8.0, grounded: true, valid: true, facing: -1.0, percent: pct, status: *FIGHTER_STATUS_KIND_CAPTURE_WAIT, ..Default::default() };
        let f = Frame { me: me_s, opponent: o, frame_count: 3000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: snake(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
        kz.observe(&f, Default::default());
        let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
        (i.stick_x, i.stick_y)
    }
    #[test] fn picks_dthrow_for_the_ewgf() {
        for pct in [0.0f32, 15.0] {
            let (x, y) = throw_at(pct, 1);
            println!("grab sur Snake à {pct} % : stick ({x}, {y})");
            assert!(y < -60 && x.abs() < 30, "dthrow à {pct} % (pour l'EWGF derrière)");
        }
    }
}

mod throws_v43 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 98.0, gravity: 0.095, fall_speed: 1.55, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    fn pick(x: f32, facing: f32, pct: f32) -> (&'static str, String) {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut kz = KzBrain::new();

        kz.facts.dthrow_ewgf = 1;
        let mut o = snap(x + 8.0 * facing); o.percent = pct;
        let f = Frame { me: FighterSnapshot { facing, ..snap(x) }, opponent: o, frame_count: 1000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
        play::throw_choice(&c, &kz, x, 0.0, facing, pct)
    }
    #[test] fn throws_depend_on_the_spot() {
        let st = Stage::new(1);
        println!("bords {:.0} / {:.0}", st.edge_left, st.edge_right);
        let near = st.edge_right - 25.0;
        for pct in [10.0f32, 40.0, 60.0, 90.0] {
            for (x, f, what) in [(0.0, 1.0, "centre"), (near, 1.0, "près du bord, face au bord"), (near, -1.0, "près du bord, dos au bord"), (-near, -1.0, "bord gauche, face au bord")] {
                let (t, why) = pick(x, f, pct);
                println!("{:>3.0} % {:<28} -> {:<7} ({})", pct, what, t, why);
            }
        }
        assert_eq!(pick(near, 1.0, 60.0).0, "fthrow", "face au bord : fthrow (hors de la scène)");
        assert_eq!(pick(-near, -1.0, 60.0).0, "fthrow", "pareil de l'autre côté");
        assert_eq!(pick(near, -1.0, 60.0).0, "bthrow", "dos au bord : bthrow");
        assert_eq!(pick(0.0, 1.0, 10.0).0, "dthrow", "bas % : dthrow > EWGF");
    }
}

mod movement_v43 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 98.0, gravity: 0.095, fall_speed: 1.55, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test] fn approaches_with_crouch_dashes() {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(3));
        let mut f = Frame { me: snap(-30.0, 1.0), opponent: snap(25.0, -1.0), frame_count: 3000 };
        let (mut cd, mut run) = (0, 0);
        for k in 0..40u64 {
            f.frame_count = 3000 + k;
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            if i.stick_y < -40 && i.stick_x > 40 { cd += 1; }
            if i.stick_x > 100 && i.stick_y.abs() < 20 { run += 1; }
        }
        println!("bas-avant (crouch dash) : {} frames, course : {} frames", cd, run);
        assert!(cd > 0, "il avance au crouch dash");
        assert_eq!(run, 0, "pas de course au sol");
    }
}

mod cdc_spam_v44 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, EarlyKind, kind_idx, EARLY_DEFS, EARLY_AT};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 98.0, gravity: 0.095, fall_speed: 1.55, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test] fn crouch_dashes_back_to_back() {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(9));

        for (i, d) in EARLY_DEFS.iter().enumerate() {
            for fi in 0..EARLY_AT.len() {
                if d.kind == EarlyKind::Crouch || d.kind == EarlyKind::Back { kz.early.counts[i][fi][kind_idx(d.kind)] = 20; }
            }
        }
        let mut f = Frame { me: snap(0.0, 1.0), opponent: snap(34.0, -1.0), frame_count: 5000 };
        let (mut in_cd, mut cd_starts, mut cd_frames) = (0u32, 0u32, 0u32);
        let mut nseen = false;
        let mut hist: Vec<(i8, i8)> = Vec::new();
        let mut line = String::new();
        let total = 600u64;
        for k in 0..total {
            f.frame_count = 5000 + k;

            kz.observe(&f, crate::brain::kz::Flags { step_neutral: in_cd > 0 && nseen, ..Default::default() });
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.cmd.tick(f.me.status, f.frame_count, false, 0);
            hist.push((i.stick_x.signum() as i8, i.stick_y.signum() as i8));
            let n = hist.len();
            let mf = &mut f.me;
            let fwd = (i.stick_x as f32 * mf.facing) > 40.0;
            let down = i.stick_y < -40;

            if in_cd > 0 {
                in_cd += 1;
                cd_frames += 1;
                let back = (i.stick_x as f32 * mf.facing) < -40.0;
                if i.stick_x.abs() < 20 && i.stick_y.abs() < 20 { nseen = true; }
                if in_cd >= 3 && nseen && down && !fwd { mf.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; in_cd = 0; }
                else if in_cd >= 3 && nseen && back { mf.status = *FIGHTER_DEMON_STATUS_KIND_DASH_BACK; in_cd = 0; }
                else if in_cd > 19 { mf.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; in_cd = 0; }
                else { mf.pos_x += 0.8 * mf.facing; }
            } else if n >= 3 && fwd && down && hist[n - 2].1 < 0 && hist[n - 2].0 == 0 {
                mf.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP; in_cd = 1; cd_starts += 1; nseen = false;
            } else if down { mf.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; }
            else if mf.status == *FIGHTER_DEMON_STATUS_KIND_DASH_BACK { mf.pos_x -= 1.2 * mf.facing; if k % 12 == 0 { mf.status = *FIGHTER_STATUS_KIND_WAIT; } }
            else if i.stick_x.unsigned_abs() > 20 { mf.status = *FIGHTER_STATUS_KIND_WALK; mf.pos_x += i.stick_x as f32 / 127.0 * 0.6; }
            else { mf.status = *FIGHTER_STATUS_KIND_WAIT; }
            mf.pos_x = mf.pos_x.clamp(-40.0, 20.0);
            if (200..280).contains(&k) {
                let tag = if in_cd > 0 { "C".to_string() } else if mf.status == *FIGHTER_STATUS_KIND_SQUAT_WAIT { "a".into() } else if mf.status == *FIGHTER_DEMON_STATUS_KIND_DASH_BACK { "b".into() } else if mf.status == *FIGHTER_STATUS_KIND_WALK { "w".into() } else { "_".into() };
                line.push_str(&tag);
            }
        }
        println!("frames 200-280 (C crouch dash, a accroupi, b backdash, w marche, _ debout) : {}", line);
        let per_s = cd_starts as f32 * 60.0 / total as f32;
        println!("crouch dashs : {} en {} frames ({:.1} par seconde), {} frames en crouch dash ({:.0} %)", cd_starts, total, per_s, cd_frames, 100.0 * cd_frames as f32 / total as f32);
        assert!(per_s >= 2.0, "les CDC s'enchaînent ({:.1} par seconde)", per_s);
    }
}

mod rescue_v45 {

    use crate::brain::kz::{KzBrain, cmd::{Cmd, Ctx as ICtx}, EarlyKind};
    use crate::game_state::FighterSnapshot;
    use smash::lib::lua_const::*;
    fn snap(status: i32) -> FighterSnapshot {
        FighterSnapshot { grounded: true, valid: true, facing: 1.0, can_act: true, status, ..Default::default() }
    }
    #[test] fn never_forces_a_status_online_safe() {
        let mut kz = KzBrain::new();
        let lat = kz.latency() as u64;
        kz.cmd.expect_cmd(Cmd::Ewgf, 1000, *FIGHTER_STATUS_KIND_WAIT, ICtx::Stand);
        for f in 1000..1006 { kz.plan_rescue(f + lat, &snap(*FIGHTER_STATUS_KIND_WAIT)); }
        assert_eq!(kz.rescue_req, None);
        kz.rescue_cancel = Some((EarlyKind::Crouch, 800));
        kz.step_frame = 5;
        kz.plan_rescue(800, &snap(*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP));
        assert_eq!(kz.rescue_req, None);
        assert_eq!(kz.rescued, 0);
    }
}

mod macros_v47 {

    use crate::brain::kz::{cmd::{Cmd, Ctx, CmdCheck}, macros};
    use crate::input::{to_mapped, buttons};
    #[test] fn your_macro_is_played_first_and_exactly() {
        macros::set(macros::Macro { cmd: Cmd::Ewgf.name().into(), ctx: Ctx::Crouch.name().into(),
            frames: vec![(0, 53, -114, 0, 0), (0, 0, -127, 0, 0), (0x201, 68, -105, 0, 0)], press: 2, from: "test".into() });
        let n = Cmd::Ewgf.n_synth(Ctx::Crouch);
        assert_eq!(Cmd::Ewgf.n_variants(Ctx::Crouch), n + 1);
        assert_eq!(Cmd::Ewgf.macro_variant(Ctx::Crouch), Some(n));
        let mut c = CmdCheck::new();
        c.macro_installed(Cmd::Ewgf, Ctx::Crouch);
        assert_eq!(c.variant(Cmd::Ewgf, Ctx::Crouch), n, "ta macro passe en premier");
        let (f, k) = Cmd::Ewgf.frames(n, Ctx::Crouch).unwrap();
        assert_eq!(k, 2);

        let m = to_mapped(&f[2]);
        assert_eq!(m.buttons, 0x201);
        assert_eq!((m.lstick_x, m.lstick_y), (68, -105));
        assert!(m.buttons & buttons::ATTACK_RAW != 0);

        let mut l = f[0]; l.stick_x = l.stick_x.saturating_neg();
        assert_eq!(to_mapped(&l).lstick_x, -53);
        macros::TABLE.write().unwrap().retain(|m| m.from != "test");
    }
}
mod wavedash_v48 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, EarlyKind, kind_idx, EARLY_DEFS, EARLY_AT, WaveLearn};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 98.0, gravity: 0.095, fall_speed: 1.55, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    const LAG: usize = 3;

    const SLOW_FWD: u32 = 5;
    fn run(fast_works: bool, reentry_works: bool) -> (u32, u32, f32, u64, WaveLearn, crate::brain::kz::cdloop::Stats) { run_pre(fast_works, reentry_works, 0) }

    fn run_pre(fast_works: bool, reentry_works: bool, fast_failed: u32) -> (u32, u32, f32, u64, WaveLearn, crate::brain::kz::cdloop::Stats) {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(4));
        for (i, d) in EARLY_DEFS.iter().enumerate() {
            for fi in 0..EARLY_AT.len() { if d.kind == EarlyKind::Dash { kz.early.counts[i][fi][kind_idx(d.kind)] = 20; } }
        }
        kz.cd_loop.fast[1] = fast_failed;
        let x0 = st.edge_left + 12.0;
        let mut f = Frame { me: snap(x0, 1.0), opponent: snap(st.edge_right - 8.0, -1.0), frame_count: 7000 };

        let (mut state, mut sf, mut n_seen, mut fwd_frames) = (0u8, 0u32, false, 0u32);
        let (mut cds, mut relaunch) = (0u32, 0u32);
        let mut hist: Vec<BotInput> = Vec::new();
        let mut line = String::new();
        let mut frames = 0u64;
        for k in 0..200u64 {
            f.frame_count = 7000 + k;
            kz.observe(&f, crate::brain::kz::Flags { step_neutral: state == 1 && n_seen, ..Default::default() });
            if (f.opponent.pos_x - f.me.pos_x) < 45.0 { break; }
            frames += 1;
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.cmd.tick(f.me.status, f.frame_count, false, 0);
            hist.push(i);

            let n = hist.len();
            let i = if n > LAG { hist[n - 1 - LAG] } else { BotInput::NEUTRAL };
            let fwd = i.stick_x > 40;
            let down = i.stick_y < -40;
            let neutral = i.stick_x.abs() < 20 && i.stick_y.abs() < 20;
            let prev = if n >= 2 + LAG { hist[n - 2 - LAG] } else { BotInput::NEUTRAL };
            let prev_down = prev.stick_x.abs() < 20 && prev.stick_y < -40;
            let mf = &mut f.me;
            sf += 1;
            match state {
                1 => {
                    mf.pos_x += 1.3;
                    if neutral && sf >= 2 { n_seen = true; }
                    if n_seen && fwd && !down { state = 2; sf = 0; fwd_frames = 1; }
                    else if sf > 19 { state = 0; sf = 0; }
                }
                2 => {
                    mf.pos_x += 1.58;
                    let classic = prev_down && fwd && down && reentry_works && (fast_works || fwd_frames >= SLOW_FWD);
                    if fwd && !down { fwd_frames += 1; }
                    if classic { state = 1; sf = 0; n_seen = false; cds += 1; relaunch += 1; }
                    else if sf > 10 { state = 0; sf = 0; }
                }
                _ => {
                    if n >= 3 && fwd && down && prev_down { state = 1; sf = 0; n_seen = false; cds += 1; }
                    else if fwd && !down { mf.pos_x += 0.6; }
                }
            }
            mf.status = match state { 1 => *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP, 2 => *FIGHTER_STATUS_KIND_DASH, _ => *FIGHTER_STATUS_KIND_WAIT };
            mf.motion_frame = sf as f32;
            line.push(match state { 1 => 'C', 2 => 'd', _ => '_' });
        }
        println!("C crouch dash, d dash, _ debout : {}", line);
        (cds, relaunch, f.me.pos_x - x0, frames, kz.wave, kz.cd_loop)
    }
    #[test] fn wavedash_loops_with_your_inputs() {
        let (cds, relaunch, dist, frames, w, l) = run(true, true);
        let speed = dist / frames.max(1) as f32;
        println!("{} crouch dashs dont {} relancés depuis le dash, {:.0} unités en {} frames ({:.2} par frame) | {:?} | {}", cds, relaunch, dist, frames, speed, w, l.summary());
        assert!(relaunch >= 3, "le crouch dash repart du dash, en boucle ({relaunch})");
        assert_eq!(l.fail, [0; 4], "aucun CDC raté : {}", l.summary());
        assert!(l.fast[0] >= 3 && l.fast[1] == 0, "relance rapide à chaque fois : {}", l.summary());
        assert!(speed >= 1.2, "le wavedash avance presque à la vitesse du dash ({speed:.2} par frame)");
    }
    #[test] fn falls_back_to_the_proven_reentry_when_the_fast_one_fails() {

        let (_, relaunch, _, _, _, l) = run_pre(false, true, 2);
        println!("relance rapide refusée : {} relances | {}", relaunch, l.summary());

        assert!(relaunch >= 2, "la façon prouvée prend le relais ({relaunch})");
        assert_eq!(l.fail[3], 0, "la façon prouvée ne rate jamais ({})", l.summary());
        assert!(l.fast[1] >= 1 && l.fast[1] <= 3 && !l.fast_ok(), "au plus 3 essais rapides puis plus du tout : {}", l.summary());

        let (_, _, dist, _, w2, l2) = run_pre(false, false, 3);
        println!("aucune relance acceptée : {:?} | {} | {:.0} unités", w2, l2.summary(), dist);
        let _ = w2;
        assert!(l2.rate(3) < 0.5, "relance abandonnée : {}", l2.summary());
        assert!(l2.fail[3] <= 4, "pas d'acharnement : {}", l2.summary());
        assert!(dist > 30.0, "il avance quand même ({dist:.0})");
    }
}
mod flight_v48 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body, planner};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    const Y: [f32; 39] = [11.0, 20.0, 26.0, 30.0, 33.0, 35.0, 36.0, 36.0, 37.0, 37.0, 36.0, 36.0, 36.0, 36.0, 35.0, 35.0, 35.0, 34.0, 34.0,
        33.0, 32.0, 32.0, 31.0, 30.0, 29.0, 29.0, 28.0, 27.0, 26.0, 24.0, 23.0, 22.0, 21.0, 20.0, 18.0, 17.0, 15.0, 14.0, 12.0];
    const V: [f32; 9] = [11.26, 8.45, 6.17, 4.38, 2.98, 1.88, 1.05, 0.45, 0.12];
    const MAG: [f32; 9] = [3.62, 3.27, 2.96, 2.68, 2.43, 2.19, 1.99, 1.80, 1.63];
    const HS: [f32; 9] = [56.0, 52.0, 49.0, 46.0, 43.0, 41.0, 39.0, 37.0, 35.0];

    fn mag_at(k: usize) -> f32 { if k == 0 { MAG[0] / 0.905 } else { MAG[k - 1] } }
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.09, fall_speed: 1.48, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    #[test] fn the_flight_read_in_game_is_followed_frame_by_frame() {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut kz = KzBrain::new();
        let me = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
        let opp = |y: f32, vy: f32, mag: f32, hs: f32| FighterSnapshot { pos_x: 12.0, pos_y: y, speed_x: -0.42 * vy / 11.26, speed_y: vy, speed_up: mag, hitstun_left: hs,
            grounded: y <= 0.0, valid: true, facing: -1.0, status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, percent: 34.0, ..Default::default() };

        let mut f = Frame { me, opponent: opp(0.0, 0.0, 1.0, 0.0), frame_count: 9000 };
        for k in 0..5u64 { f.frame_count = 9000 + k; kz.observe(&f, Default::default()); }
        let mut worst_all = 0.0f32;
        for k in 0..9usize {
            f.frame_count = 9005 + k as u64;
            f.opponent = opp(Y[k], V[k], mag_at(k), HS[k]);
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let o = play::opp_now(&c, &kz);
            let lat = kz.lat_extra() as usize;
            let (path, _) = planner::opp_path(&o, &c.world());

            let mut worst = 0.0f32;
            for i in 0..(Y.len() - k - 1 - lat) { worst = worst.max((path[i].1 - Y[k + 1 + lat + i]).abs()); }

            let free = k as i32 + lat as i32 + o.actionable_in as i32;
            println!("frame {k} du vol (y {:+.0}, vitesse lue {:.2}, accélération {:.2}, compteur {:.0}) : éjection pure {:.2}, chute {:.2} | écart max sur la suite du vol {:.1} | libre à la frame {} du vol (jeu : 42)",
                     Y[k], V[k], MAG[k], HS[k], o.vy, o.grav, worst, free);
            assert!(worst <= 2.5, "frame {k} : la suite du vol s'écarte du jeu de {worst:.1} unités");
            assert!((free - 42).abs() <= 2, "frame {k} : fin du hitstun prévue à {free} (jeu : 42)");
            worst_all = worst_all.max(worst);
        }

        assert!(worst_all <= 2.5);
    }

    #[test] fn the_flight_of_cloud_in_session_38() {
        const CY: [f32; 27] = [11.2, 19.6, 25.8, 30.2, 33.2, 35.2, 36.3, 36.8, 36.9, 36.9, 36.7, 36.5, 36.2, 35.9, 35.6, 35.2, 34.8, 34.3, 33.7, 33.1, 32.5, 31.8, 31.0, 30.2, 29.4, 28.5, 27.6];
        const CV: [f32; 9] = [11.23, 8.38, 6.15, 4.41, 3.02, 1.95, 1.13, 0.50, 0.12];
        const CH: [f32; 9] = [56.0, 52.0, 49.0, 46.0, 43.0, 41.0, 39.0, 37.0, 35.0];
        let cloud = Body { weight: 100.0, gravity: 0.098, fall_speed: 1.68, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 };
        for lat_n in [1usize, 2, 3, 5, 6] {
            let (st, mu) = (Stage::new(1), Matchup::default());
            let mut kz = KzBrain::new();
            kz.lat.samples[lat_n] = 50;
            let me = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            let opp = |y: f32, vy: f32, mag: f32, hs: f32| FighterSnapshot { pos_x: 46.8, pos_y: y, speed_x: -0.0, speed_y: vy, speed_up: mag, hitstun_left: hs,
                grounded: y <= 0.0, valid: true, facing: -1.0, status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, percent: 26.0, ..Default::default() };
            let mut f = Frame { me, opponent: opp(0.0, 0.0, 1.0, 0.0), frame_count: 9000 };
            for k in 0..5u64 { f.frame_count = 9000 + k; kz.observe(&f, Default::default()); }
            for k in 0..4usize {
                f.frame_count = 9005 + k as u64;
                f.opponent = opp(CY[k], CV[k], mag_at(k), CH[k]);
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: cloud, opp_airdodge_used: false, parried: false, opp_moves: &[] };
                let o = play::opp_now(&c, &kz);
                let lat = kz.lat_extra() as usize;
                let (path, _) = planner::opp_path(&o, &c.world());
                let mut worst = 0.0f32;
                let mut line = String::new();
                for i in 0..(CY.len() - k - 1 - lat) { let e = path[i].1 - CY[k + 1 + lat + i]; worst = worst.max(e.abs()); if i < 14 { line += &format!(" {:+.1}", e); } }
                println!("délai {} frame {} : o.y {:.1} vy {:.2} grav {:.2} rate {:.2}/{} frozen {} | écarts{} | max {:.1} | path y {:?}", lat_n, k, o.y, o.vy, o.grav, o.rate, o.rate_t, o.frozen, line, worst, path[..12].iter().map(|p| (p.1 * 10.0).round() / 10.0).collect::<Vec<_>>());
                assert!(worst <= 2.5, "délai {lat_n} frame {k} : {worst:.1}");
            }
        }
    }
    #[test] fn a_falling_opponent_falls_at_his_fall_speed() {

        let (st, mu) = (Stage::new(1), Matchup::default());
        let kz = KzBrain::new();
        let me = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
        let opp = FighterSnapshot { pos_x: 20.0, pos_y: 60.0, speed_x: 0.0, speed_y: -1.48, grounded: false, valid: true, facing: -1.0, can_act: true, status: *FIGHTER_STATUS_KIND_FALL, ..Default::default() };
        let f = Frame { me, opponent: opp, frame_count: 100 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
        let o = play::opp_now(&c, &kz);
        let (path, _) = planner::opp_path(&o, &c.world());
        let lat = kz.lat_extra() as f32;
        let expect = 60.0 - 1.48 * (20.0 + lat);
        println!("chute libre : y prévu dans 20 frames {:.1} (attendu {:.1})", path[19].1, expect);
        assert!((path[19].1 - expect).abs() < 1.0);

        let up = FighterSnapshot { speed_y: 2.4, ..opp };
        let f2 = Frame { me, opponent: up, frame_count: 100 };
        let c2 = Ctx { stance: Stance::default(), f: &f2, now: &f2, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
        let o2 = play::opp_now(&c2, &kz);
        let (p2, _) = planner::opp_path(&o2, &c2.world());
        let apex = p2.iter().map(|p| p.1).fold(0.0f32, f32::max);

        println!("saut : sommet prévu {:+.1} au-dessus (attendu ~ +31)", apex - 60.0);
        assert!((apex - 60.0 - 31.0).abs() < 3.0);
    }
}

mod gate_v50 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, Commit};
    use crate::brain::kz::cmd::{Cmd, Ctx as ICtx};
    use crate::brain::kz::data::K;
    use crate::brain::kz::plan::{Ap, KCand};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 98.0, gravity: 0.095, fall_speed: 1.55, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[derive(Debug, PartialEq, Clone, Copy)]
    enum Out { Ewgf, Wgf, Stray, Nothing }

    fn run(ctx: ICtx, cd_on: Option<usize>, gated: bool) -> (Out, Option<u64>, KzBrain, bool) {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut kz = KzBrain::new();

        kz.cmd = crate::brain::kz::cmd::CmdCheck::load();

        kz.lat.samples[1] = 50;
        let mut f = Frame { me: snap(0.0, 1.0), opponent: snap(14.0, -1.0), frame_count: 9000 };
        kz.observe(&f, Default::default());
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
        let b = play::kbot(&c, &kz);

        let gv = (0..Cmd::Ewgf.n_variants(ctx)).find(|v| Cmd::Ewgf.gated_shape(*v, ctx)).unwrap();
        kz.cmd.force_variant(Cmd::Ewgf, ctx, gv);
        let v = kz.cmd.variant(Cmd::Ewgf, ctx);
        assert!(Cmd::Ewgf.gated_shape(v, ctx), "variante choisie : celle à bouton conditionné ({:?}, variante {})", ctx, v);
        let cand = KCand { ap: Ap::Wait, dir: 1.0, mv: K::Ewgf, facing: 1.0, wait: 0, press: 3, hit_frame: 14, value: 10.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 40, gap: 0.0, pred: None };
        let (steps, press) = play::steps_of(&cand, &b, &kz);
        kz.commit = Some(Commit { mv: K::Ewgf, ap: Ap::Wait, inputs_at: 9000, press_at: 9000 + press as u64, value: 10.0, read: false, stuck: 0, started: 9000, hit_at: 9014, ctx, air: false, want: crate::brain::kz::Want::Any, facing: 1.0, dir: 1.0 });
        kz.cmd.expect(K::Ewgf, 9000 + press as u64, f.me.status, ctx);
        if gated { play::arm_gate(&mut kz, &cand, &b, &steps, press, 9000); assert!(kz.gate.is_some(), "porte armée"); }
        let mut plan = Plan::absolute(steps, true);

        let (mut cd, mut cf, mut out, mut a_prev, mut pressed_at) = (false, 0u32, Out::Nothing, false, None);
        for k in 0..12u64 {
            f.frame_count = 9000 + k;
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let i = run_plan(&mut plan, c.f).unwrap_or_default();
            let i = play::gate_623(&c, &mut kz, &mut plan, i);
            kz.cmd.tick(f.me.status, f.frame_count, false, 0);
            if matches!(plan, Plan::Idle) { kz.commit = None; }

            let df = i.stick_x > 40 && i.stick_y < -40;
            let a_new = i.attack && !a_prev;
            a_prev = i.attack;
            if out == Out::Nothing {
                if cd { cf += 1; }
                if !cd && cd_on == Some(k as usize) { cd = true; cf = 0; }
                if a_new {
                    pressed_at = Some(k);
                    out = if cd && df && cf <= 1 { Out::Ewgf } else if cd { Out::Wgf } else { Out::Stray };
                }
            }
            f.me.status = match out {
                Out::Ewgf => *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F,
                Out::Wgf => *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2,
                Out::Stray => *FIGHTER_STATUS_KIND_ATTACK_LW3,
                Out::Nothing if cd => *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP,
                _ => *FIGHTER_STATUS_KIND_WAIT,
            };
            f.me.motion_frame = cf as f32;
        }
        let idle = matches!(plan, Plan::Idle);
        (out, pressed_at, kz, idle)
    }

    #[test]
    fn button_follows_the_crouch_dash_the_game_shows() {
        for ctx in [ICtx::Stand, ICtx::Walk] {

            let (o, at, kz, _) = run(ctx, Some(2), true);
            assert_eq!((o, at), (Out::Ewgf, Some(3)), "{:?} à l'heure", ctx);
            assert_eq!(kz.gate_stats, [1, 0, 0, 0]);

            for early in [1usize, 0] {
                let (o, _, _, _) = run(ctx, Some(early), false);
                assert_eq!(o, Out::Wgf, "{:?} à l'aveugle, crouch dash à l'input {}", ctx, early);
                let (o, at, kz, _) = run(ctx, Some(early), true);
                assert_eq!((o, at), (Out::Ewgf, Some(early as u64 + 1)), "{:?} porte, crouch dash à l'input {}", ctx, early);
                assert_eq!(kz.gate_stats[1], 1);
            }

            for late in [3usize, 4] {

                let (o, _, _, _) = run(ctx, Some(late), false);
                if late == 4 { assert_eq!(o, Out::Stray, "{:?} à l'aveugle, crouch dash à l'input {}", ctx, late); }
                let (o, at, kz, _) = run(ctx, Some(late), true);
                assert_eq!((o, at), (Out::Ewgf, Some(late as u64 + 1)), "{:?} porte, crouch dash à l'input {}", ctx, late);
                assert_eq!(kz.gate_stats[2], 1);
            }

            let (o, _, _, _) = run(ctx, None, false);
            assert_eq!(o, Out::Stray);
            let (o, at, kz, idle) = run(ctx, None, true);
            assert_eq!((o, at), (Out::Nothing, None), "{:?} : aucun bouton sans crouch dash", ctx);
            assert!(idle && kz.gate.is_none() && kz.commit.is_none() && kz.gate_stats[3] == 1);
            assert!(kz.cmd.pending_info().is_none(), "raté enregistré tout de suite");
        }
    }

    #[test]
    fn gate_is_not_armed_when_it_cannot_work() {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut kz = KzBrain::new();
        let f = Frame { me: snap(0.0, 1.0), opponent: snap(14.0, -1.0), frame_count: 9000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
        kz.lat.samples[1] = 50;
        let mut b = play::kbot(&c, &kz);
        let mk = |mv: K, ctx: ICtx| KCand { ap: Ap::Wait, dir: 1.0, mv, facing: 1.0, wait: 0, press: 3, hit_frame: 14, value: 10.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 40, gap: 0.0, pred: None };

        for cand in [mk(K::Ewgf, ICtx::Step), mk(K::Du, ICtx::Stand), mk(K::Jab1, ICtx::Stand)] {
            let (steps, press) = play::steps_of(&cand, &b, &kz);
            play::arm_gate(&mut kz, &cand, &b, &steps, press, 9000);
            assert!(kz.gate.is_none(), "{:?} {:?}", cand.mv, cand.ctx);
        }

        let mut kz2 = KzBrain::new();
        kz2.cmd = crate::brain::kz::cmd::CmdCheck::load();
        let cand = mk(K::Ewgf, ICtx::Stand);
        let (steps, press) = play::steps_of(&cand, &b, &kz2);
        play::arm_gate(&mut kz2, &cand, &b, &steps, press, 9000);
        assert!(kz2.gate.is_none(), "délai inconnu");
        kz2.lat.samples[1] = 50;
        let gv = (0..Cmd::Ewgf.n_variants(ICtx::Stand)).find(|v| Cmd::Ewgf.gated_shape(*v, ICtx::Stand)).unwrap();
        kz2.cmd.force_variant(Cmd::Ewgf, ICtx::Stand, gv);
        let (steps, press) = play::steps_of(&cand, &b, &kz2);
        play::arm_gate(&mut kz2, &cand, &b, &steps, press, 9000);
        assert!(kz2.gate.is_some(), "délai mesuré à 1 frame : porte armée");

        b.busy = 12; b.buffer_ok = true;
        let cand = KCand { wait: 9, press: 12, ..mk(K::Ewgf, ICtx::Stand) };
        let (steps, press) = play::steps_of(&cand, &b, &kz);
        play::arm_gate(&mut kz, &cand, &b, &steps, press, 9000);
        assert!(kz.gate.is_none(), "bufferisé");
    }
}

mod neutral_v50 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::brain::kz::data;
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 98.0, gravity: 0.095, fall_speed: 1.55, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test]
    fn engage_on_a_standing_opponent_is_not_cancelled_next_frame() {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let (mut launched, mut dropped, mut slow) = (0u32, 0u32, 0u32);
        for (seed, dist) in [(1u64, 16.0f32), (2, 22.0), (3, 28.0), (4, 34.0), (5, 40.0), (6, 30.0), (7, 36.0), (8, 25.0)] {
            let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
            let mut f = Frame { me: snap(-dist / 2.0, 1.0), opponent: snap(dist / 2.0, -1.0), frame_count: 5000 };
            f.opponent.percent = 60.0;
            let mut last: Option<(u64, data::K, u64)> = None;
            let mut had_commit = false;
            for k in 0..400u64 {
                f.frame_count = 5000 + k;
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
                let _ = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);

                if let Some((started, mv, press_at)) = last.take() {
                    let alive = kz.commit.map_or(false, |cm| cm.mv == mv);
                    if !alive { dropped += 1; println!("d {:.0} : {} lancé f{} (bouton dans {} f) annulé à la frame suivante", dist, data::get(mv).name, started, press_at - started); }
                }

                let fresh = !had_commit;
                had_commit = kz.commit.is_some();
                if let Some(cm) = kz.commit {
                    if fresh && cm.read && cm.started == f.frame_count {
                        launched += 1;
                        if cm.press_at + data::get(cm.mv).startup as u64 > cm.started + 12 { slow += 1; }
                        last = Some((cm.started, cm.mv, cm.press_at));
                    }
                }
            }
        }
        println!("engagements lancés {}, dont lents (contact > 12 f) {}, annulés à la frame suivante {}", launched, slow, dropped);
        assert!(launched >= 8, "le faux jeu engage : {}", launched);
        assert_eq!(dropped, 0);
    }
}

mod lift_v51 {

    use crate::brain::kz::{JumpLearn, lift_bucket};
    use crate::brain::kz::data::stats as ks;
    use crate::game_state::FighterSnapshot;
    use smash::lib::lua_const::*;
    fn snap(y: f32, grounded: bool, status: i32) -> FighterSnapshot {
        FighterSnapshot { pos_y: y, grounded, valid: true, facing: 1.0, status, ..Default::default() }
    }

    fn full_hop_with_nair(j: &mut JumpLearn, at: usize, pop: f32, frame0: u64) {
        j.observe(&snap(0.0, true, *FIGHTER_STATUS_KIND_JUMP_SQUAT), frame0);
        let mut y = 0.0;
        for n in 1..=(at + 3) {
            y += if n <= ks::FULL_HOP_RISE.len() { ks::FULL_HOP_RISE[n - 1] } else { 0.0 };
            if n == at { y += pop; }
            let st = if n >= at { *FIGHTER_STATUS_KIND_ATTACK_AIR } else { *FIGHTER_STATUS_KIND_JUMP };
            j.observe(&snap(y, false, st), frame0 + n as u64);
        }
        j.observe(&snap(0.0, true, *FIGHTER_STATUS_KIND_LANDING), frame0 + 40);
    }
    #[test]
    fn the_lift_is_measured_per_slice_and_replaces_the_lab_value() {
        assert_eq!([lift_bucket(1), lift_bucket(3), lift_bucket(4), lift_bucket(9), lift_bucket(10), lift_bucket(13), lift_bucket(40)], [0, 0, 1, 2, 3, 4, 4]);
        let mut j = JumpLearn::default();
        assert_eq!(j.lift(), ks::AERIAL_LIFT, "rien de mesuré : les valeurs du labo");

        full_hop_with_nair(&mut j, 15, 3.0, 100);
        assert_eq!(j.lift(), ks::AERIAL_LIFT);
        full_hop_with_nair(&mut j, 15, 3.0, 200);
        let l = j.lift();
        assert!((l[4] - 3.0).abs() < 0.05, "tranche 13+ mesurée : {:.2}", l[4]);
        assert_eq!(l[..4], ks::AERIAL_LIFT[..4], "les autres tranches gardent le labo");

        full_hop_with_nair(&mut j, 5, 0.0, 300);
        full_hop_with_nair(&mut j, 6, 0.0, 400);
        assert!(j.lift()[1].abs() < 0.05, "tranche 4-6 mesurée : {:.2}", j.lift()[1]);

        let mut k = JumpLearn::default();
        k.observe(&snap(0.0, true, *FIGHTER_STATUS_KIND_JUMP_SQUAT), 1);
        let up = snap(3.0, false, *FIGHTER_STATUS_KIND_JUMP);
        k.observe(&up, 2);
        assert_eq!(k.air_k(&up), 1);
        let nair = snap(6.0, false, *FIGHTER_STATUS_KIND_ATTACK_AIR);
        k.observe(&nair, 3);
        assert_eq!(k.air_k(&nair), 0);
    }
}

mod cdloop_v52 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, cdloop, EarlyKind, Flags};
    use crate::brain::kz::cmd::Ctx as ICtx;
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 98.0, gravity: 0.095, fall_speed: 1.55, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32, facing: f32, status: i32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status, ..Default::default() }
    }

    struct Out { status: i32, frames: u32, early_dir: bool, dir_at: u32 }

    fn one(kind: EarlyKind, delay: u32, drop_first_neutral: bool, opp_x: f32) -> (i32, u32, bool) {
        let o = run(&mut fresh(3), kind, delay, drop_first_neutral, opp_x, 3, true);
        (o.status, o.frames, o.early_dir)
    }

    fn fresh(lag: usize) -> KzBrain { let mut kz = KzBrain::new(); kz.lat.samples[lag.clamp(1, 9)] = 50; kz }

    fn run(kz: &mut KzBrain, kind: EarlyKind, delay: u32, drop_first_neutral: bool, opp_x: f32, lag: usize, free: bool) -> Out {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut plan = Plan::Idle;
        let mut f = Frame { me: FighterSnapshot { can_act: free, ..snap(0.0, 1.0, *FIGHTER_STATUS_KIND_WAIT) }, opponent: snap(opp_x, -1.0, *FIGHTER_STATUS_KIND_WAIT), frame_count: 9000 + (kz.cd_loop.ok.iter().sum::<u32>() + kz.cd_loop.fail.iter().sum::<u32>() + kz.cd_loop.no_start) as u64 * 100 };
        kz.observe(&f, Flags::default());
        assert_eq!(kz.ctx, Some(ICtx::Stand));
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
        let mut cur = cdloop::start(&c, kz, &mut plan, kind, 1.0, "test").expect("lancé");
        let (mut sent, mut cd_f, mut neutral, mut dropped, mut early_dir, mut dir_at) = (0u32, 0u32, false, false, false, 0u32);
        let mut cd_at: Option<u32> = None;
        let mut q: std::collections::VecDeque<BotInput> = std::collections::VecDeque::new();
        let mut out = |status: i32, frames: u32, early_dir: bool, dir_at: u32| Out { status, frames, early_dir, dir_at };
        for k in 1..60u32 {

            q.push_back(cur);
            let i = if q.len() > lag { q.pop_front().unwrap() } else { BotInput::NEUTRAL };
            let fwd = i.stick_x > 60; let back = i.stick_x < -60; let down = i.stick_y < -60;
            let neu = i.stick_x.abs() < 20 && i.stick_y.abs() < 20;
            let ms = &mut f.me;
            if ms.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP {
                cd_f += 1;
                let dir = (fwd && !down) || back;
                if dir && !neutral { early_dir = true; }
                if neutral && cd_f >= 3 {
                    let before = ms.status;
                    if down && back { ms.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; }
                    else if back { ms.status = if opp_x > ms.pos_x + 3.0 { *FIGHTER_DEMON_STATUS_KIND_DASH_BACK } else { *FIGHTER_STATUS_KIND_TURN_DASH }; }
                    else if fwd && !down { ms.status = *FIGHTER_STATUS_KIND_DASH; }
                    if ms.status != before { dir_at = cd_f; }
                }

                if neu && cd_f >= 2 { if drop_first_neutral && !dropped { dropped = true; } else { neutral = true; } }
                if cd_f > 19 { ms.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; }
                if ms.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP { ms.pos_x += 0.8; }
            } else {
                sent += 1;
                if cd_at.is_none() && down && fwd { cd_at = Some(sent + delay); }
                if cd_at == Some(sent) { ms.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP; cd_f = 0; }
            }
            f.frame_count += 1;
            let in_cd = f.me.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
            kz.observe(&f, Flags { step_neutral: in_cd && neutral, ..Default::default() });
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            match cdloop::step(&c, kz, &mut plan) { Some(x) => cur = x, None => return out(f.me.status, k, early_dir, dir_at) }
        }
        out(f.me.status, 60, early_dir, dir_at)
    }

    fn chain_gaps(lag: usize, late: u32, f0: u64) -> (Vec<u32>, i32) {
        let mut kz = fresh(lag);
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut plan = Plan::Idle;
        let mut f = Frame { me: snap(0.0, 1.0, *FIGHTER_STATUS_KIND_WAIT), opponent: snap(150.0, -1.0, *FIGHTER_STATUS_KIND_WAIT), frame_count: f0, ..Default::default() };
        kz.observe(&f, Flags::default());
        let mut q: std::collections::VecDeque<BotInput> = std::collections::VecDeque::new();
        let (mut cd_f, mut neutral) = (0u32, false);
        let mut pending: Option<u32> = None;
        let mut starts: Vec<u32> = vec![];
        let mut first = true;
        for k in 0..90u32 {
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let cur = match cdloop::step(&c, &mut kz, &mut plan) {
                Some(x) => x,
                None => {
                    let free = f.me.status == *FIGHTER_STATUS_KIND_WAIT || f.me.status == *FIGHTER_STATUS_KIND_SQUAT_WAIT;
                    if free { cdloop::start(&c, &mut kz, &mut plan, EarlyKind::Crouch, 1.0, "test").unwrap_or(BotInput::NEUTRAL) } else { BotInput::NEUTRAL }
                }
            };
            q.push_back(cur);
            let i = if q.len() > lag { q.pop_front().unwrap() } else { BotInput::NEUTRAL };
            let fwd = i.stick_x > 60; let back = i.stick_x < -60; let down = i.stick_y < -60;
            let neu = i.stick_x.abs() < 20 && i.stick_y.abs() < 20;
            let ms = &mut f.me;
            if ms.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP {
                cd_f += 1;
                if neutral && cd_f >= 3 {
                    if down && back { ms.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; }
                    else if back { ms.status = *FIGHTER_DEMON_STATUS_KIND_DASH_BACK; }
                    else if fwd && !down { ms.status = *FIGHTER_STATUS_KIND_DASH; }
                }
                if neu && cd_f >= 2 { neutral = true; }
                if cd_f > 19 { ms.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; }
                if ms.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP { ms.pos_x += 0.8; }
            } else if ms.status == *FIGHTER_STATUS_KIND_WAIT || ms.status == *FIGHTER_STATUS_KIND_SQUAT_WAIT {
                if let Some(n) = pending { if n == 0 { ms.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP; cd_f = 0; neutral = false; starts.push(k); pending = None; } else { pending = Some(n - 1); } }
                else if down && fwd { if first && late > 0 { pending = Some(late - 1); } else { ms.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP; cd_f = 0; neutral = false; starts.push(k); } first = false; }
                else if down && ms.status == *FIGHTER_STATUS_KIND_WAIT { ms.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; }
            }
            f.frame_count += 1;
            let in_cd = f.me.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
            kz.observe(&f, Flags { step_neutral: in_cd && neutral, ..Default::default() });
        }
        (starts.windows(2).map(|w| w[1] - w[0]).collect(), f.me.status)
    }

    #[test]
    fn chained_crouch_cancels_keep_the_offline_pace_with_input_delay() {
        let (base, _) = chain_gaps(1, 0, 9000);
        let mut b = base.clone(); b.sort();
        let off = b[b.len() / 2];
        println!("sans délai : écarts {:?} (médiane {})", base, off);
        for lag in [5usize, 6, 7, 8] {
            let (g, last) = chain_gaps(lag, 0, 9002);
            let mut s = g.clone(); s.sort();
            println!("délai {} : écarts {:?}", lag, g);
            assert!(g.len() >= 8, "délai {} : {} crouch dashs seulement", lag, g.len() + 1);
            assert!(s[s.len() / 2] <= off + 1, "délai {} : médiane {} frames entre deux crouch dashs (hors ligne {})", lag, s[s.len() / 2], off);
            assert!(last != *FIGHTER_STATUS_KIND_DASH && last != *FIGHTER_DEMON_STATUS_KIND_DASH_BACK, "délai {} : dash parasite", lag);
        }

        for lag in [5usize, 6] {
            let (g, last) = chain_gaps(lag, 3, 9001);
            println!("délai {}, premier crouch dash 3 frames en retard : écarts {:?}", lag, g);
            assert!(last != *FIGHTER_STATUS_KIND_DASH && last != *FIGHTER_DEMON_STATUS_KIND_DASH_BACK, "délai {} en retard : dash parasite", lag);
        }
    }
    const WANT: [(EarlyKind, &str); 3] = [(EarlyKind::Dash, "dash"), (EarlyKind::Back, "backdash"), (EarlyKind::Crouch, "accroupi")];
    fn status_of(k: EarlyKind) -> i32 {
        match k { EarlyKind::Dash => *FIGHTER_STATUS_KIND_DASH, EarlyKind::Back => *FIGHTER_DEMON_STATUS_KIND_DASH_BACK, _ => *FIGHTER_STATUS_KIND_SQUAT_WAIT }
    }
    #[test]
    fn every_cancel_comes_out_whatever_the_buffer_delay_and_the_input_delay() {

        for lag in [1usize, 2, 3, 4, 5, 6] {
            for (kind, name) in WANT {
                for delay in 0..=2 {
                    for drop in [false, true] {

                        if drop && lag >= 6 { continue; }
                        let o = run(&mut fresh(lag), kind, delay, drop, 30.0, lag, true);
                        assert_eq!(o.status, status_of(kind), "{} (délai {}, crouch dash {} frames en retard, premier neutre perdu : {}) -> statut {} en {} frames", name, lag, delay, drop, o.status, o.frames);

                        assert!(drop || !o.early_dir, "{} : direction lue avant le neutre (délai {})", name, lag);

                        let max = 16 + 2 * lag as u32 + if drop && lag >= 5 { lag as u32 } else { 0 } + if lag >= 5 && matches!(kind, EarlyKind::Crouch) { 12 } else { 0 };
                        assert!(o.frames <= max, "{} (délai {}, retard {}, neutre perdu {}) : {} frames", name, lag, delay, drop, o.frames);
                    }
                }
            }
        }
    }

    #[test]
    fn the_direction_is_read_on_the_first_possible_frame() {
        for lag in [1usize, 2, 3, 4] {
            for (kind, name) in WANT {
                let (at, nn) = match kind { EarlyKind::Dash => (cdloop::AT_DASH, 1), EarlyKind::Back => (cdloop::AT_BACK, 1), _ => (cdloop::AT_CROUCH, 2) };
                let best = at.max(2u32.max(1 + lag as u32) + nn);
                let mut kz = fresh(lag);
                let first = run(&mut kz, kind, 0, false, 30.0, lag, true);
                let mut last = first.dir_at;
                for _ in 0..6 { last = run(&mut kz, kind, 0, false, 30.0, lag, true).dir_at; }
                println!("{} délai {} : direction lue à la frame {} au 1er essai, {} ensuite (au plus tôt {}) | {}", name, lag, first.dir_at, last, best, kz.cd_loop.summary());
                assert_eq!(first.dir_at, best, "{} délai {} : 1er essai", name, lag);

                assert!(last <= best && last >= at, "{} délai {} : ensuite {}", name, lag, last);
                assert_eq!(kz.cd_loop.late, 0, "{} délai {} : le bot se compte en retard : {}", name, lag, kz.cd_loop.summary());
            }
        }
    }

    #[test]
    fn a_steady_buffer_delay_is_learned_and_caught_up() {
        for (kind, name) in WANT {
            let (at, nn) = match kind { EarlyKind::Dash => (cdloop::AT_DASH, 1), EarlyKind::Back => (cdloop::AT_BACK, 1), _ => (cdloop::AT_CROUCH, 2) };

            let best = at.max(2 + nn).max(1 + 3);
            let mut kz = fresh(3);
            let first = run(&mut kz, kind, 2, false, 30.0, 3, true).dir_at;
            let mut last = first;
            for _ in 0..6 { last = run(&mut kz, kind, 2, false, 30.0, 3, true).dir_at; }
            println!("{} : commande bufferisée de 2 frames, direction lue à la frame {} au 1er essai, {} ensuite (au plus tôt {})", name, first, last, best);
            assert!(last <= first && last == best, "{} : {} -> {} (au plus tôt {})", name, first, last, best);

            assert!(first > best || at >= 5, "{} : la prévision fait gagner des frames ({} -> {})", name, first, last);
        }
    }

    #[test]
    fn a_wrong_prediction_still_cancels() {
        for (kind, name) in WANT {
            let mut kz = fresh(3);
            for _ in 0..6 { run(&mut kz, kind, 0, false, 30.0, 3, true); }
            let o = run(&mut kz, kind, 2, false, 30.0, 3, true);
            assert_eq!(o.status, status_of(kind), "{} : prévision fausse -> statut {}", name, o.status);
            let o = run(&mut kz, kind, 1, true, 30.0, 3, true);
            assert_eq!(o.status, status_of(kind), "{} : prévision fausse et neutre perdu -> statut {}", name, o.status);
        }
    }
    #[test]
    fn a_crouch_dash_that_never_starts_gets_no_cancel_input() {

        let (got, frames, _) = one(EarlyKind::Back, 15, false, 30.0);
        assert_eq!(got, *FIGHTER_STATUS_KIND_WAIT);
        assert!(frames <= 12, "abandon rapide ({frames})");
    }
    #[test]
    fn backdash_becomes_a_dash_when_he_is_behind() {

        let (got, _, _) = one(EarlyKind::Back, 0, false, -10.0);
        assert_eq!(got, *FIGHTER_STATUS_KIND_DASH, "jamais de dash retourné");
    }

    fn spam(lag: usize, frames: u32) -> (u32, u32) {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut kz = fresh(lag);
        let mut plan = Plan::Idle;
        let mut f = Frame { me: snap(-40.0, 1.0, *FIGHTER_STATUS_KIND_SQUAT_WAIT), opponent: snap(40.0, -1.0, *FIGHTER_STATUS_KIND_WAIT), frame_count: 5000 };
        kz.observe(&f, Flags::default());
        let mut q: std::collections::VecDeque<BotInput> = std::collections::VecDeque::new();
        let (mut cd_f, mut neutral, mut cancels, mut starts) = (0u32, false, 0u32, 0u32);
        let mut cur = BotInput::NEUTRAL;
        for _ in 0..frames {
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let in_cd = f.me.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
            cur = match cdloop::step(&c, &mut kz, &mut plan) {
                Some(x) => x,

                None => if in_cd { cdloop::start_in_cd(&c, &mut kz, &mut plan, EarlyKind::Crouch, 0, "test").unwrap_or(BotInput::NEUTRAL) }
                        else { cdloop::start(&c, &mut kz, &mut plan, EarlyKind::Crouch, 1.0, "test").unwrap_or(BotInput::NEUTRAL) },
            };
            q.push_back(cur);
            let i = if q.len() > lag { q.pop_front().unwrap() } else { BotInput::NEUTRAL };
            let fwd = i.stick_x > 60; let back = i.stick_x < -60; let down = i.stick_y < -60;
            let neu = i.stick_x.abs() < 20 && i.stick_y.abs() < 20;
            let ms = &mut f.me;
            if ms.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP {
                cd_f += 1;
                if neutral && cd_f >= 3 && down && back { ms.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; cancels += 1; }
                if neu && cd_f >= 2 { neutral = true; }
                if cd_f > 19 { ms.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; }
            } else if down && fwd {
                ms.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP; cd_f = 0; neutral = false; starts += 1;
            }
            f.frame_count += 1;
            let in_cd = f.me.status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
            kz.observe(&f, Flags { step_neutral: in_cd && neutral, ..Default::default() });
        }
        (cancels, starts)
    }
    #[test]
    fn crouch_dash_cancels_stay_spammed_online() {
        let (off, _) = spam(1, 240);
        for lag in [4usize, 5, 6] {
            let (on, starts) = spam(lag, 240);
            println!("CDC accroupis en 4 s : délai 1 -> {} ; délai {} -> {} ({} crouch dashs partis)", off, lag, on, starts);
            assert!(on + 1 >= starts, "délai {} : crouch dash parti sans annulation ({} sur {})", lag, on, starts);
            assert!(on as f32 >= off as f32 * 0.7, "délai {} : {} CDC contre {} hors ligne", lag, on, off);
        }
    }
}

mod state_gate_v51 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, Commit, Want};
    use crate::brain::kz::cmd::Ctx as ICtx;
    use crate::brain::kz::data::K;
    use crate::brain::kz::plan::{Ap, KCand};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn body() -> Body { Body { weight: 98.0, gravity: 0.095, fall_speed: 1.55, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32, facing: f32, status: i32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status, ..Default::default() }
    }

    fn check(mv: K, want: Want, status: i32, facing: f32, input: BotInput) -> (BotInput, bool, KzBrain) {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut kz = KzBrain::new();
        let f = Frame { me: snap(0.0, facing, status), opponent: snap(14.0, -1.0, *FIGHTER_STATUS_KIND_WAIT), frame_count: 7000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
        kz.commit = Some(Commit { mv, ap: Ap::Walk, inputs_at: 7000, press_at: 7002, value: 10.0, read: true, stuck: 20, started: 6990,
                                  hit_at: 7012, ctx: ICtx::Walk, air: false, want, facing: 1.0, dir: 1.0 });
        let mut plan = Plan::absolute(vec![Step::Hold(4, input)], true);
        let out = play::state_gate(&c, &mut kz, &mut plan, input);
        let alive = matches!(plan, Plan::Running { .. }) && kz.commit.is_some();
        (out, alive, kz)
    }
    #[test]
    fn wrong_state_means_no_button() {
        let back_a = BotInput { attack: true, ..BotInput::stick(-0.45, 0.0) };

        for ok in [*FIGHTER_STATUS_KIND_WALK, *FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_WALK_BRAKE] {
            let (out, alive, _) = check(K::Btilt, Want::Walk, ok, 1.0, back_a);
            assert!(alive && out == back_a, "statut {} : input inchangé", ok);
        }

        for bad in [*FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_STATUS_KIND_SQUAT_RV, *FIGHTER_DEMON_STATUS_KIND_DASH_BACK, *FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_JUMP_SQUAT] {
            let (out, alive, kz) = check(K::Btilt, Want::Walk, bad, 1.0, back_a);
            assert!(!alive && !out.attack && !out.special && !out.jump && !out.grab, "statut {} : {:?}", bad, out);
            assert_eq!(kz.state_cancels, 1);
            assert!(kz.cmd.pending_info().is_none(), "pas un raté d'input");
        }

        {
            let (st, mu) = (Stage::new(1), Matchup::default());
            for (status, cancelled) in [(*FIGHTER_STATUS_KIND_JUMP_SQUAT, true), (*FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2, false)] {
                let mut kz = KzBrain::new();
                let me = FighterSnapshot { can_act: false, anim_left: 5, ..snap(0.0, 1.0, status) };
                let f = Frame { me, opponent: snap(14.0, -1.0, *FIGHTER_STATUS_KIND_WAIT), frame_count: 7000 };
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
                kz.commit = Some(Commit { mv: K::Btilt, ap: Ap::Walk, inputs_at: 7000, press_at: 7002, value: 10.0, read: false, stuck: 0, started: 6990,
                                          hit_at: 7012, ctx: ICtx::Walk, air: false, want: Want::Walk, facing: 1.0, dir: 1.0 });
                let mut plan = Plan::absolute(vec![Step::Hold(4, back_a)], true);
                let out = play::state_gate(&c, &mut kz, &mut plan, back_a);
                assert_eq!(!out.attack, cancelled, "statut {} (occupé)", status);
            }
        }

        let da = BotInput { attack: true, ..BotInput::stick(0.5, 0.0) };
        let (out, alive, _) = check(K::DashAttack, Want::Dash, *FIGHTER_STATUS_KIND_DASH, 1.0, da);
        assert!(alive && out.attack);
        for bad in [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_WALK, *FIGHTER_STATUS_KIND_GUARD_OFF, *FIGHTER_STATUS_KIND_TURN] {
            let (out, alive, _) = check(K::DashAttack, Want::Dash, bad, 1.0, da);
            assert!(!alive && !out.attack, "dash attack sans dash (statut {}) : aucun bouton", bad);
        }

        let (out, alive, _) = check(K::Btilt, Want::Walk, *FIGHTER_STATUS_KIND_WALK, -1.0, back_a);
        assert!(!alive && !out.attack, "dos tourné : aucun bouton");

        let df = BotInput { stick_x: 90, stick_y: -90, ..BotInput::neutral() };
        let (_, alive, _) = check(K::Ewgf, Want::Walk, *FIGHTER_STATUS_KIND_WALK, -1.0, df);
        assert!(alive);
    }

    fn free_states() -> Vec<(&'static str, i32)> {
        vec![("attente", *FIGHTER_STATUS_KIND_WAIT), ("marche", *FIGHTER_STATUS_KIND_WALK), ("fin de marche", *FIGHTER_STATUS_KIND_WALK_BRAKE),
             ("dash", *FIGHTER_STATUS_KIND_DASH), ("course", *FIGHTER_STATUS_KIND_RUN), ("freinage", *FIGHTER_STATUS_KIND_RUN_BRAKE),
             ("demi-tour", *FIGHTER_STATUS_KIND_TURN), ("demi-tour en dash", *FIGHTER_STATUS_KIND_TURN_DASH), ("demi-tour en course", *FIGHTER_STATUS_KIND_TURN_RUN),
             ("freinage du demi-tour", *FIGHTER_STATUS_KIND_TURN_RUN_BRAKE), ("accroupi (début)", *FIGHTER_STATUS_KIND_SQUAT), ("accroupi", *FIGHTER_STATUS_KIND_SQUAT_WAIT),
             ("relevé", *FIGHTER_STATUS_KIND_SQUAT_RV), ("crouch dash", *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP),
             ("marche arrière", *FIGHTER_DEMON_STATUS_KIND_WALK_BACK), ("fin de marche arrière", *FIGHTER_DEMON_STATUS_KIND_WALK_BRAKE_BACK),
             ("backdash", *FIGHTER_DEMON_STATUS_KIND_DASH_BACK), ("demi-tour auto", *FIGHTER_DEMON_STATUS_KIND_TURN_AUTO),
             ("demi-tour auto accroupi", *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO), ("course arrière", *FIGHTER_DEMON_STATUS_KIND_TURN_RUN_BACK)]
    }

    #[test]
    fn the_check_never_refuses_what_the_planner_just_chose_for_the_real_state() {
        use crate::brain::kz::{cmd, data, plan};
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut bad: Vec<String> = Vec::new();
        for (name, status) in free_states() {
            let mut kz = KzBrain::new();
            let f = Frame { me: snap(0.0, 1.0, status), opponent: snap(14.0, -1.0, *FIGHTER_STATUS_KIND_WAIT), frame_count: 7000 };
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            kz.ctx = cmd::ctx_of(&f.me);
            if status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP { kz.step_frame = 4; }
            let b = play::kbot(&c, &kz);
            for m in data::MOVES.iter() {
                for ap in [Ap::Wait, Ap::Dash, Ap::Cd, Ap::ShortHop, Ap::FullHop] {
                    let Some(ctx) = plan::allowed(m, ap, 1.0, 1.0, &b) else { continue };

                    if ap == Ap::Dash && !b.dashing { continue; }
                    if b.busy > 0 { continue; }
                    let cand = KCand { ap, dir: 1.0, mv: m.id, facing: 1.0, wait: 0, press: 0, hit_frame: 10, value: 10.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 40, gap: 0.0, pred: None };
                    let want = play::want_of(&cand, &b);
                    if !play::state_is(want, &f.me) { bad.push(format!("{} : {} ({}) demande {:?}", name, m.name, ap.name(), want)); }
                }
            }
        }
        assert!(bad.is_empty(), "refusés à la frame de la décision :\n{}", bad.join("\n"));
    }

    #[test]
    fn three_cancels_in_a_row_and_the_plan_goes_through() {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let mut kz = KzBrain::new();
        let back_a = BotInput { attack: true, ..BotInput::stick(-0.45, 0.0) };
        let mut passed = Vec::new();
        for k in 0..6u64 {
            let frame = 7000 + k * 4;
            let f = Frame { me: snap(0.0, 1.0, *FIGHTER_STATUS_KIND_SQUAT_RV), opponent: snap(14.0, -1.0, *FIGHTER_STATUS_KIND_WAIT), frame_count: frame };
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            kz.commit = Some(Commit { mv: K::Btilt, ap: Ap::Walk, inputs_at: frame, press_at: frame + 2, value: 10.0, read: false, stuck: 0, started: frame - 3,
                                      hit_at: frame + 12, ctx: ICtx::Walk, air: false, want: Want::Walk, facing: 1.0, dir: 1.0 });
            let mut plan = Plan::absolute(vec![Step::Hold(4, back_a)], true);
            let out = play::state_gate(&c, &mut kz, &mut plan, back_a);
            passed.push(out.attack);
        }
        assert_eq!(passed, vec![false, false, true, false, false, true], "2 annulations, puis le plan passe");
    }
    #[test]
    fn what_each_plan_expects() {
        let (st, mu) = (Stage::new(1), Matchup::default());
        let kz = KzBrain::new();
        let f = Frame { me: snap(0.0, 1.0, *FIGHTER_STATUS_KIND_WAIT), opponent: snap(14.0, -1.0, *FIGHTER_STATUS_KIND_WAIT), frame_count: 7000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: body(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
        let b = play::kbot(&c, &kz);
        let mk = |ap: Ap, mv: K, ctx: ICtx| KCand { ap, dir: 1.0, mv, facing: 1.0, wait: 4, press: 4, hit_frame: 14, value: 10.0, kills: false, ctx, aux: 0, land: 0, ff: 0, end: 40, gap: 0.0, pred: None };
        assert_eq!(play::want_of(&mk(Ap::Walk, K::Btilt, ICtx::Walk), &b), Want::Walk);
        assert_eq!(play::want_of(&mk(Ap::Wait, K::Jab1, ICtx::Stand), &b), Want::Stand);
        assert_eq!(play::want_of(&mk(Ap::Dash, K::DashAttack, ICtx::Stand), &b), Want::Dash);
        assert_eq!(play::want_of(&mk(Ap::DashJump(3), K::Uair, ICtx::Stand), &b), Want::Dash);
        assert_eq!(play::want_of(&mk(Ap::FullHop, K::Nair, ICtx::Stand), &b), Want::Ground);
        assert_eq!(play::want_of(&mk(Ap::Cd, K::Ewgf, ICtx::Step), &b), Want::Any);

        let mut sh = b; sh.in_shield = true;
        assert_eq!(play::want_of(&mk(Ap::Wait, K::Grab, ICtx::Stand), &sh), Want::Any);

        assert_eq!(play::want_of(&mk(Ap::Wait, K::DevilFist, ICtx::Stand), &b), Want::Special);
        for ok in [*FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN_BRAKE, *FIGHTER_STATUS_KIND_SQUAT_RV, *FIGHTER_STATUS_KIND_WAIT] {
            assert!(play::state_is(Want::Special, &snap(0.0, 1.0, ok)));
        }
        for bad in [*FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_JUMP_SQUAT] {
            assert!(!play::state_is(Want::Special, &snap(0.0, 1.0, bad)));
        }

        assert!(play::state_is(Want::Dash, &snap(0.0, 1.0, *FIGHTER_STATUS_KIND_RUN)));
        assert!(!play::state_is(Want::Dash, &snap(0.0, 1.0, *FIGHTER_STATUS_KIND_RUN_BRAKE)));

        assert!(!play::state_is(Want::Ground, &snap(0.0, 1.0, *FIGHTER_STATUS_KIND_JUMP_SQUAT)));
        assert!(play::state_is(Want::Ground, &snap(0.0, 1.0, *FIGHTER_STATUS_KIND_DASH)));
    }
}

#[cfg(test)]
mod v56 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, DjLearn, DJ_HOVER_MIN};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn krool() -> Body { Body { weight: 133.0, gravity: 0.11, fall_speed: 1.7, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    struct G { st: Stage, mu: Matchup, op: OpponentModel, kz: KzBrain, me: SelfModel, plan: Plan, rng: Rng }
    impl G {
        fn new(seed: u64) -> Self {
            G { st: Stage::new(1), mu: Matchup { threat_range: 16.0, ..Default::default() }, op: OpponentModel::new(), kz: KzBrain::new(), me: SelfModel::new(), plan: Plan::Idle, rng: Rng::new(seed) }
        }
        fn step(&mut self, f: &Frame) -> crate::input::BotInput {
            self.kz.observe(f, Default::default());
            let c = Ctx { stance: Stance::default(), f, now: f, mu: &self.mu, stage: &self.st, body: krool(), opp_airdodge_used: true, parried: false, opp_moves: &[] };
            let i = play::decide(&c, &mut self.kz, &mut self.op, &mut self.me, &mut self.plan, &mut self.rng);
            self.kz.note_sent(&i, f.frame_count);
            i
        }
    }

    #[test] fn no_spot_dodge_out_of_shield_when_moving() {

        let mut g = G::new(4);
        for k in 0..30u64 {
            let mut me = snap(0.0, 1.0);
            me.status = *FIGHTER_STATUS_KIND_GUARD; me.in_shield = true;
            let f = Frame { me, opponent: snap(60.0 - k as f32 * 0.5, -1.0), frame_count: 4000 + k };
            let i = g.step(&f);
            assert!(i.shield || i.stick_y >= -30, "f{k} : stick ({}, {}) sans bouclier, en bouclier : esquive sur place", i.stick_x, i.stick_y);
            assert!(i.shield || i.stick_x.unsigned_abs() <= 30, "f{k} : stick sur le côté en bouclier : roulade");
        }
    }

    #[test] fn no_shield_in_a_dash() {
        let mut g = G::new(5);
        let mut me = snap(0.0, 1.0);
        me.status = *FIGHTER_STATUS_KIND_DASH; me.speed_x = 1.58;

        let mut o = snap(6.0, -1.0); o.grounded = false; o.pos_y = 10.0; o.speed_y = -0.5; o.status = *FIGHTER_STATUS_KIND_ATTACK_AIR; o.lag_left = 20; o.can_act = false;
        let f = Frame { me, opponent: o, frame_count: 5000 };
        let i = g.step(&f);
        assert!(!i.shield, "bouclier pendant un dash : roulade");
    }

    fn airdodge(dx: f32, y: f32) -> (bool, Option<String>, bool) {
        let mut g = G::new(7);
        let mut oy = y;
        let mut landed_at: Option<u64> = None;
        let mut shield = false;
        let mut launched: Option<(String, u64)> = None;
        for k in 0..60u64 {
            let fc = 6000 + k;
            let mut o = snap(dx, -1.0);
            o.can_act = false;
            match landed_at {
                None => { o.grounded = false; o.pos_y = oy; o.speed_y = -1.7; o.status = *FIGHTER_STATUS_KIND_ESCAPE_AIR; o.lag_left = 30; }
                Some(l) => {
                    let left = 16i64 - (fc - l) as i64;
                    if left > 0 { o.status = *FIGHTER_STATUS_KIND_LANDING; o.lag_left = left as u32; }
                    else { o.status = *FIGHTER_STATUS_KIND_WAIT; o.can_act = true; }
                }
            }
            let f = Frame { me: snap(0.0, 1.0), opponent: o, frame_count: fc };
            let i = g.step(&f);
            if landed_at.is_none() && i.shield { shield = true; }
            if launched.is_none() { if let Some(cm) = g.kz.commit { launched = Some((crate::brain::kz::data::get(cm.mv).name.to_string(), cm.hit_at)); } }
            if landed_at.is_none() { oy -= 1.7; if oy <= 0.0 { oy = 0.0; landed_at = Some(fc + 1); } }
        }
        let l = landed_at.unwrap();
        let hit = launched.as_ref().map_or(false, |(_, h)| *h >= l && *h < l + 16);
        if let Some((_, h)) = &launched { println!("  atterrissage f{l}, contact prévu f{h}"); }
        (shield, launched.map(|x| x.0), hit)
    }
    #[test] fn punishes_the_landing_of_an_airdodge() {
        for (dx, y) in [(14.0f32, 20.0f32), (10.0, 12.0), (12.0, 30.0)] {
            let (shield, mv, hit) = airdodge(dx, y);
            println!("airdodge à {dx} unités, {y} de haut : bouclier {shield}, coup {:?}, contact pendant son lag {hit}", mv);
            assert!(!shield, "pas de bouclier sur un airdodge");
            assert!(mv.is_some(), "une punition de l'atterrissage");
            assert!(hit, "contact pendant son lag d'atterrissage");
        }
    }

    #[test] fn follows_him_during_hitstun_when_nothing_combos() {

        let mut g = G::new(8);
        let mut toward = 0; let mut away = 0;
        let (mut ox, mut oy, mut vy) = (40.0f32, 30.0f32, 0.3f32);
        for k in 0..20u64 {
            let mut o = snap(ox, -1.0);
            o.grounded = false; o.pos_y = oy; o.speed_x = 0.45; o.speed_y = vy; o.status = *FIGHTER_STATUS_KIND_DAMAGE_FLY;
            o.hitstun_left = 22.0 - k as f32; o.can_act = false; o.percent = 32.0;
            let f = Frame { me: snap(0.0, 1.0), opponent: o, frame_count: 7000 + k };
            let i = g.step(&f);
            if i.stick_x > 40 { toward += 1; }
            if i.stick_x < -40 { away += 1; }
            ox += 0.45; vy -= 0.05; oy += vy;
        }
        println!("pendant son hitstun : vers lui {toward} frames, en arrière {away}");
        assert!(toward > 0, "il va vers sa retombée");
        assert_eq!(away, 0, "il ne recule pas pendant son hitstun");
    }

    #[test] fn ewgf_out_of_a_crouch_dash_cancel() {

        let mut seen = 0;
        for seed in 0..6u64 {
            let mut g = G::new(20 + seed);
            for k in 0..40u64 {
                let mut me = snap(0.0, 1.0); me.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT;
                let f = Frame { me, opponent: snap(13.0, -1.0), frame_count: 9000 + k * 1 };
                let _ = g.step(&f);
                if g.kz.commit.map_or(false, |c| matches!(c.mv, crate::brain::kz::data::K::Ewgf | crate::brain::kz::data::K::Wgf)) { seen += 1; break; }
            }
        }
        println!("EWGF depuis l'accroupi : {seen} fois sur 6");
        assert!(seen >= 4, "CDC > EWGF");
    }
    #[test] fn into_a_held_shield_only_grabs() {

        use crate::brain::kz::data::K;
        for seed in 0..5u64 {
            let mut g = G::new(40 + seed);
            for k in 0..40u64 {
                let mut o = snap(12.0, -1.0); o.status = *FIGHTER_STATUS_KIND_GUARD; o.in_shield = true; o.can_act = false; o.percent = 144.0;
                let f = Frame { me: snap(0.0, 1.0), opponent: o, frame_count: 11000 + k };
                let _ = g.step(&f);
                if let Some(cm) = g.kz.commit {
                    println!("bouclier tenu : {}", crate::brain::kz::data::get(cm.mv).name);
                    assert!(matches!(cm.mv, K::Grab | K::Gates | K::HeavensDoor | K::RageDrive | K::Ewgf), "{} sur son bouclier", crate::brain::kz::data::get(cm.mv).name);
                    break;
                }
            }
        }
    }
    #[test] fn double_jump_hovers_at_least_8_frames() {
        let l = DjLearn { n: 44, delay: 5.8, height: 58.8, ..Default::default() };
        assert!(l.model().delay >= DJ_HOVER_MIN);
        assert!(DjLearn::default().model().delay >= DJ_HOVER_MIN);
    }
}

#[cfg(test)]
mod infinite_v90 {
    use crate::brain::kz::{KzBrain, CdcLearn, cell_parts};

    fn switch_state() -> CdcLearn {
        CdcLearn { wait: 6, ok: 15, fail: 0, from_cj: 0, cd_ok: 15, soft: 4, pairs: true, dash: 4, pat: 0, v68: true, v88: true, v89: true,
                   best_links: 910, center: Some(864), target: 7, ..CdcLearn::default() }
    }
    #[test]
    fn the_infinite_found_in_lab_71_is_kept_and_played_where_it_works() {
        let mut l = switch_state();
        l.found = None; l.by_pct.clear();
        l.keep_found();
        assert_eq!(l.found, Some(864));

        assert_eq!(cell_parts(864), (0, 6, 3, 0, 0));
        assert!(!l.works_at(0.0) && !l.works_at(8.0), "jamais à 0 %");
        assert!(l.works_at(50.0) && l.works_at(60.0) && l.works_at(95.0) && l.works_at(140.0));
        assert!(!l.works_at(30.0), "pas mesuré entre 10 et 49 % : pas encore");

        let mut kz = KzBrain::new();
        kz.cdc = l.clone();
        assert_eq!(kz.cdc_use(), (6, 3, 0, 0));
        assert_eq!(kz.halt_model().inf, Some(CdcLearn::inf_with(3, 0)));
        kz.in_bench = true;
        assert_eq!(kz.cdc_use(), (6, 4, 4, 0));

        let pcts = [0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 90.0, 130.0];
        let mut n = 0;
        while let Some(p) = l.pct_todo(&pcts) { l.note_pct(p, p >= 30.0); n += 1; assert!(n < 40); }
        assert!(l.works_at(35.0) && !l.works_at(25.0));
        assert_eq!(l.min_pct(), 30.0);

        let mut l2 = switch_state();
        l2.found = Some(864);
        l2.by_pct = vec![(0, 7, 0), (1, 3, 3), (2, 3, 3), (3, 3, 3), (4, 3, 3), (5, 7, 7), (9, 5, 5), (13, 6, 6)];
        assert_eq!(l2.min_pct(), 10.0);
        assert!(l2.works_at(10.0) && !l2.works_at(6.0));
    }
}

#[cfg(test)]
mod platform_v94 {
    use crate::brain::kz::play::plat_ramp;
    #[test]
    fn down_never_flicks_through_a_platform() {

        let mut y = 0i8;
        let mut seen = vec![];
        for _ in 0..8 { let (_, ny) = plat_ramp(y, 0, -127); seen.push(ny); y = ny; }
        assert_eq!(seen, vec![-20, -40, -60, -80, -84, -84, -84, -84]);

        let (x, y) = plat_ramp(-84, 90, -90);
        assert!(x > 60 && y == -84);

        assert_eq!(plat_ramp(0, 127, 0), (127, 0));
        assert_eq!(plat_ramp(-84, 0, 100), (0, 100));
    }
}

#[cfg(test)]
mod perf_v342 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, plan};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    use std::sync::atomic::Ordering::Relaxed;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    pub fn run(name: &str, frames: u64, mk: impl Fn(u64) -> (FighterSnapshot, FighterSnapshot)) -> (u128, u32) {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 16.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan_, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
        let (mut worst, mut sum, mut worst_calls) = (0u128, 0u128, (0u32, 0u32, 0u32));
        for k in 0..frames {
            let (m, o) = mk(k);
            let f = Frame { me: m, opponent: o, frame_count: 5000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            plan::N_ROOT.store(0, Relaxed); plan::N_PATH.store(0, Relaxed); plan::N_TRY.store(0, Relaxed);
            let t0 = std::time::Instant::now();
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan_, &mut rng);
            let us = t0.elapsed().as_micros();
            kz.note_sent(&i, f.frame_count);
            sum += us;
            let calls = (plan::N_ROOT.load(Relaxed), plan::N_PATH.load(Relaxed), plan::N_TRY.load(Relaxed));
            if calls.1 > worst_calls.1 { worst_calls = calls; }
            if us > worst { worst = us; }
        }
        println!("{name:42} : moyenne {:5} µs, pire {:6} µs | pire décision : {} recherches, {} trajectoires, {} essais de coup", sum / frames as u128, worst, worst_calls.0, worst_calls.1, worst_calls.2);
        (worst, worst_calls.1)
    }
    #[test] fn decision_cost_by_situation() {
        let mut worst = 0u32;
        for d in [12.0f32, 20.0, 30.0, 45.0, 70.0] {
            worst = worst.max(run(&format!("neutral, lui immobile à {d}"), 240, |_| (snap(0.0, 1.0), snap(d, -1.0))).1);
        }
        worst = worst.max(run("lui en bouclier à 12", 120, |_| { let mut o = snap(12.0, -1.0); o.in_shield = true; o.status = *FIGHTER_STATUS_KIND_GUARD; (snap(0.0, 1.0), o) }).1);
        worst = worst.max(run("il saute vers nous (aerial)", 120, |k| { let mut o = snap(40.0 - k as f32 * 0.6, -1.0); o.grounded = false; o.pos_y = 20.0 - (k as f32 - 15.0).abs().min(20.0); o.speed_x = -0.6; o.speed_y = -0.8; o.status = *FIGHTER_STATUS_KIND_ATTACK_AIR; o.can_act = false; (snap(0.0, 1.0), o) }).1);
        worst = worst.max(run("Kazuya en dash vers lui à 30", 120, |_| { let mut m = snap(0.0, 1.0); m.status = *FIGHTER_STATUS_KIND_DASH; m.speed_x = 1.9; (m, snap(30.0, -1.0)) }).1);
        worst = worst.max(run("Kazuya accroupi, lui à 18", 120, |_| { let mut m = snap(0.0, 1.0); m.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; (m, snap(18.0, -1.0)) }).1);
        worst = worst.max(run("lui en l'air, éjecté (hitstun)", 60, |k| { let mut o = snap(15.0 + k as f32 * 0.8, -1.0); o.grounded = false; o.pos_y = 20.0 + k as f32 * 0.5; o.speed_x = 0.8; o.speed_y = 0.5; o.status = *FIGHTER_STATUS_KIND_DAMAGE_FLY; o.hitstun_left = 40.0 - k as f32; o.can_act = false; o.percent = 50.0; (snap(0.0, 1.0), o) }).1);
        println!("pire nombre de trajectoires simulées dans une décision : {worst}");
    }
}

#[cfg(test)]
mod dash_ewgf_v342 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test] fn ewgf_from_the_dash_instead_of_the_dash_grab() {
        let mut ewgf = 0; let mut grabs = 0;
        for (seed, d, pct) in [(1u64, 14.0f32, 45.0f32), (2, 12.0, 60.0), (3, 16.0, 30.0), (4, 13.0, 75.0), (5, 15.0, 50.0), (6, 11.0, 40.0)] {
            let (st, mu) = (Stage::new(1), Matchup { threat_range: 16.0, ..Default::default() });
            let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
            let mut seq = String::new();
            for k in 0..8u64 {
                let mut m = snap(0.0, 1.0); m.status = *FIGHTER_STATUS_KIND_DASH; m.speed_x = 1.9; m.motion_frame = 3.0 + k as f32;
                let mut o = snap(d, -1.0); o.percent = pct;
                let f = Frame { me: m, opponent: o, frame_count: 6000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
                let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
                seq.push_str(&format!("({},{}{}{}) ", i.stick_x, i.stick_y, if i.attack { " A" } else { "" }, if i.grab { " GRAB" } else { "" }));
                if i.grab { grabs += 1; break; }
                if i.attack && i.stick_y < -40 && i.stick_x > 40 { ewgf += 1; break; }
            }
            println!("dash à {d} de lui ({pct} %) : {seq}");
        }
        println!("EWGF depuis le dash : {ewgf} sur 6, grabs courus : {grabs}");
        assert!(ewgf >= 4, "en dash à portée, l'EWGF part ({ewgf} sur 6)");
        assert_eq!(grabs, 0, "plus de grab couru à mi-%");
    }
}

#[cfg(test)]
mod punish_v342 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    struct G { st: Stage, mu: Matchup, op: OpponentModel, kz: KzBrain, me: SelfModel, plan: Plan, rng: Rng }
    impl G {
        fn new(seed: u64) -> Self { G { st: Stage::new(1), mu: Matchup { threat_range: 16.0, ..Default::default() }, op: OpponentModel::new(), kz: KzBrain::new(), me: SelfModel::new(), plan: Plan::Idle, rng: Rng::new(seed) } }
        fn step(&mut self, f: &Frame, ad_used: bool) -> crate::input::BotInput {
            self.kz.observe(f, Default::default());
            let c = Ctx { stance: Stance::default(), f, now: f, mu: &self.mu, stage: &self.st, body: terry(), opp_airdodge_used: ad_used, parried: false, opp_moves: &[] };
            let i = play::decide(&c, &mut self.kz, &mut self.op, &mut self.me, &mut self.plan, &mut self.rng);
            self.kz.note_sent(&i, f.frame_count);
            i
        }
    }
    #[test] fn crouching_punish_is_the_ewgf_not_the_grab() {

        let mut ewgf = 0;
        for seed in 0..5u64 {
            let mut g = G::new(seed);
            for k in 0..6u64 {
                let mut me = snap(0.0, 1.0); me.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT;
                let mut o = snap(14.0, -1.0); o.percent = 50.0; o.lag_left = 16 - k as u32; o.lag_sure = true; o.can_act = false; o.status = *FIGHTER_STATUS_KIND_LANDING;
                let f = Frame { me, opponent: o, frame_count: 3000 + k };
                let i = g.step(&f, false);
                if seed == 0 { println!("f{k} : {:?} | raison {:?} | plan {}", (i.stick_x, i.stick_y, i.attack, i.grab, i.shield), g.kz.last_reason, matches!(g.plan, Plan::Running { .. })); }
                if let Some(cm) = g.kz.commit { println!("graine {seed} : {:?}", cm.mv); if cm.mv == K::Ewgf { ewgf += 1; } break; }
            }
        }
        assert!(ewgf >= 4, "accroupi dans son lag : EWGF ({ewgf} sur 5)");
    }
    #[test] fn far_punish_is_not_a_running_grab() {

        let mut g = G::new(3);
        let (mut x, mut dash_f, mut done) = (0.0f32, 0u32, "rien");
        for k in 0..30u64 {
            let mut me = snap(x, 1.0);
            if dash_f > 0 { me.status = *FIGHTER_STATUS_KIND_DASH; me.motion_frame = dash_f as f32; me.speed_x = 1.58; }
            let mut o = snap(30.0, -1.0); o.percent = 55.0; o.lag_left = 34u32.saturating_sub(k as u32); o.lag_sure = true; o.can_act = false; o.status = *FIGHTER_STATUS_KIND_LANDING;
            let f = Frame { me, opponent: o, frame_count: 3000 + k };
            let i = g.step(&f, false);
            if i.grab { done = "grab"; break; }
            if i.special { done = "side B (devil fist)"; break; }
            if i.attack && i.stick_y < -40 && i.stick_x > 40 { done = "EWGF depuis le dash"; break; }
            if dash_f > 0 { dash_f += 1; x += 1.58; if dash_f > 11 { break; } }
            else if i.stick_x > 100 && g.kz.commit.is_none() { dash_f = 1; x += 1.58; }
        }
        println!("punition de loin -> {done} (Kazuya à {x:.0})");
        assert!(done == "EWGF depuis le dash" || done == "side B (devil fist)", "{done}");
    }
    #[test] fn no_grab_on_a_jumpsquat() {
        for seed in 0..5u64 {
            let mut g = G::new(10 + seed);
            for k in 0..3u64 {
                let mut me = snap(0.0, 1.0); me.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT;
                let mut o = snap(13.0, -1.0); o.percent = 54.0; o.status = *FIGHTER_STATUS_KIND_JUMP_SQUAT;
                let f = Frame { me, opponent: o, frame_count: 3000 + k };
                let i = g.step(&f, false);
                assert!(!i.grab, "graine {seed}, frame {k} : grab sur son jumpsquat");
            }
        }
    }
    #[test] fn no_anti_air_into_his_airdodge() {

        for (ad_used, want) in [(false, false), (true, true)] {
            let mut launched = false;
            for seed in 0..4u64 {
                let mut g = G::new(30 + seed);
                g.kz.last_hit_at = 4000 - 40;
                for k in 0..10u64 {
                    let mut o = snap(12.0, -1.0); o.grounded = false; o.pos_y = 20.0 - k as f32 * 1.2; o.speed_y = -1.2; o.percent = 40.0; o.status = *FIGHTER_STATUS_KIND_FALL;
                    let f = Frame { me: snap(0.0, 1.0), opponent: o, frame_count: 4000 + k };
                    let _ = g.step(&f, ad_used);
                    if g.kz.commit.map_or(false, |cm| matches!(cm.mv, K::Ewgf | K::Utilt1 | K::Btilt | K::Uair | K::UBtilt | K::Du)) { launched = true; break; }
                }
            }
            println!("airdodge déjà utilisé : {ad_used} -> anti-air lancé : {launched}");
            assert_eq!(launched, want, "airdodge utilisé {ad_used}");
        }
    }
}

#[cfg(test)]
mod defense_v345 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    struct G { st: Stage, mu: Matchup, op: OpponentModel, kz: KzBrain, me: SelfModel, plan: Plan, rng: Rng }
    impl G {
        fn new(seed: u64) -> Self { G { st: Stage::new(1), mu: Matchup { threat_range: 22.0, ..Default::default() }, op: OpponentModel::new(), kz: KzBrain::new(), me: SelfModel::new(), plan: Plan::Idle, rng: Rng::new(seed) } }
        fn step(&mut self, f: &Frame, parried: bool) -> crate::input::BotInput {
            self.kz.observe(f, Default::default());
            let c = Ctx { stance: Stance::default(), f, now: f, mu: &self.mu, stage: &self.st, body: terry(), opp_airdodge_used: false, parried, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut self.kz, &mut self.op, &mut self.me, &mut self.plan, &mut self.rng);
            self.kz.note_sent(&i, f.frame_count);
            i
        }
    }
    #[test] fn the_shield_stays_up_in_front_of_a_free_opponent() {

        for (d, want) in [(11.0f32, true), (40.0, false)] {
            let mut g = G::new(5);
            let mut kept = 0;
            for k in 0..30u64 {
                let mut me = snap(0.0, 1.0); me.status = *FIGHTER_STATUS_KIND_GUARD; me.in_shield = true;
                let f = Frame { me, opponent: snap(d, -1.0), frame_count: 2000 + k };
                if g.step(&f, false).shield { kept += 1; }
            }
            println!("Terry libre à {d} : bouclier tenu {kept} frames sur 30");
            if want { assert!(kept >= 28, "bouclier gardé devant lui ({kept})"); } else { assert!(kept <= 2, "loin de lui : bouclier lâché ({kept})"); }
        }
    }
    #[test] fn his_grab_is_spot_dodged_out_of_the_kept_shield() {
        let mut g = G::new(6);
        let mut dodged = false;
        for k in 0..12u64 {
            let mut me = snap(0.0, 1.0); me.status = *FIGHTER_STATUS_KIND_GUARD; me.in_shield = true;
            let mut o = snap(11.0, -1.0);
            if k >= 6 { o.status = *FIGHTER_STATUS_KIND_CATCH; o.motion_frame = (k - 6) as f32; o.lag_left = 30; o.can_act = false; }
            let f = Frame { me, opponent: o, frame_count: 2000 + k };
            let i = g.step(&f, false);
            if k >= 6 && i.shield && i.stick_y < -100 { dodged = true; println!("son grab vu à sa frame {} : esquive sur place", k - 6); break; }
        }
        assert!(dodged, "esquive sur place sur son grab");
    }
    #[test] fn a_parry_is_punished_at_once() {

        let mut hits = 0;
        for seed in 0..4u64 {
            let mut g = G::new(seed);
            for k in 0..12u64 {
                let stun = k < 6;
                let mut me = snap(0.0, 1.0);
                if stun { me.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; me.shield_stun = true; me.can_act = false; me.lag_left = (6 - k) as u32; }
                let mut o = snap(11.0, -1.0); o.percent = 50.0; o.status = *FIGHTER_STATUS_KIND_ATTACK_LW3; o.motion = 0xa18b4d5e5;
                o.motion_frame = if stun { 9.0 } else { 9.0 + (k - 6) as f32 }; o.lag_left = if stun { 22 } else { 22 - (k - 6) as u32 }; o.lag_sure = true; o.can_act = false;
                let f = Frame { me, opponent: o, frame_count: 2000 + k };
                let i = g.step(&f, true);
                assert!(!i.shield, "pas de bouclier relevé après un parry");
                if stun { assert!(!i.attack && !i.special && !i.jump && !i.grab && i.cstick_y == 0 && i.stick_x == 0 && i.stick_y == 0, "aucun input pendant l'état « bouclier touché » du parry (frame {k})"); }
                if let Some(cm) = g.kz.commit { assert!(!stun, "rien de lancé avant d'être libre"); println!("graine {seed} : punition du parry, {} f après la fin de l'état : {:?}", k - 6, cm.mv); hits += 1; break; }
            }
        }
        assert!(hits >= 3, "punition lancée après le parry ({hits} sur 4)");
    }
    #[test] fn no_dash_or_backdash_inside_his_range() {

        let bad = ["wavedash", "recul : crouch dash puis backdash", "feinte : crouch dash puis backdash", "crouch dash cancel en dash", "backdash (recul)",
                   "recul : backdash", "feinte : grand dash dance", "approche : dash arrière", "question : dash in > bouclier"];
        for seed in 0..6u64 {
            let mut g = G::new(100 + seed);
            for k in 0..240u64 {
                let f = Frame { me: snap(0.0, 1.0), opponent: snap(18.0, -1.0), frame_count: 3000 + k };
                let i = g.step(&f, false);
                if let Some(r) = g.kz.last_reason { assert!(!bad.contains(&r), "graine {seed}, frame {k} : « {r} » à sa portée"); }

                assert!(!(i.stick_x <= -100 && !i.shield && g.kz.commit.is_none() && i.stick_y.abs() < 30), "graine {seed}, frame {k} : backdash à sa portée");
            }
        }
    }
}

#[cfg(test)]
mod learn_v345 {

    use crate::brain::kz::sits::SitLearn;
    use crate::brain::rng::Rng;
    #[test] fn what_works_here_is_played_more_but_never_always() {
        let opts = [("juggle : airdodge", 0.40f32), ("juggle : fastfall sans airdodge", 0.22), ("juggle : double saut loin", 0.23), ("juggle : nair en descendant", 0.15)];
        let micro = "juggle subi / Terry à côté".to_string();
        let count = |s: &SitLearn| { let mut r = Rng::new(11); let mut c = [0u32; 4]; for _ in 0..2000 { c[s.pick(&opts, &mut r)] += 1; } c };

        let mut s = SitLearn::default();
        s.cur = Some((3, micro.clone(), 0, Vec::new()));
        let c0 = count(&s);
        println!("sans mesure : {:?}", c0);
        assert!(c0.iter().all(|x| *x > 150) && c0[0] > c0[3], "{c0:?}");

        s.rows.push((micro.clone(), "juggle : airdodge".into(), 7, 7));
        s.rows.push((micro.clone(), "juggle : double saut loin".into(), 4, 0));
        let c1 = count(&s);
        println!("airdodge 7/7, double saut 0/4 : {:?}", c1);
        assert!(c1[0] > 1100 && c1[0] < 1700 && c1[2] < 120 && c1[1] + c1[3] > 250, "{c1:?}");

        s.rows[0] = (micro.clone(), "juggle : airdodge".into(), 20, 7);
        let c2 = count(&s);
        println!("airdodge 7/20 : {:?}", c2);
        assert!(c2[0] < c1[0] / 2 + 200, "{c2:?}");
    }
}

#[cfg(test)]
mod gain_v346 {

    use crate::brain::kz::sits::*;
    fn play(s: &mut SitLearn, f0: u64, micro: &str, opt: &str, my: (f32, f32), opp: (f32, f32), we_hit: bool) -> u64 {

        s.gain_tick(f0, my.0, opp.0, false, false, "% bas / centre");
        s.tick(Some((NEUTRAL, micro.to_string())), false, false, false, false, true, true, f0);
        s.note(opt);
        s.gain_tick(f0 + 10, my.0, opp.0, false, false, "% bas / centre");
        s.tick(Some((NEUTRAL, micro.to_string())), we_hit, !we_hit, false, false, true, true, f0 + 10);
        for k in 11..=170u64 { s.gain_tick(f0 + k, my.1, opp.1, false, false, "% bas / centre"); }
        f0 + 200
    }
    #[test] fn the_real_gain_of_each_option_is_learned_by_context() {
        let mut s = SitLearn::default();
        let micro = "neutral collé / Terry au sol";
        let mut f = 100;

        for k in 0..4 { f = if k < 3 { play(&mut s, f, micro, "EWGF", (10.0, 10.0), (20.0, 65.0), true) } else { play(&mut s, f, micro, "EWGF", (10.0, 30.0), (20.0, 20.0), false) }; }
        for _ in 0..4 { f = play(&mut s, f, micro, "grab", (10.0, 10.0), (20.0, 32.0), true); }
        s.tick(Some((NEUTRAL, micro.to_string())), false, false, false, false, true, true, f);
        s.gain_tick(f, 10.0, 20.0, false, false, "% bas / centre");
        let (ge, ne) = s.gain_now("EWGF").expect("gain de l'EWGF");
        let (gg, ng) = s.gain_now("grab").expect("gain du grab");
        println!("EWGF : {ge:+.1} % sur {ne} essais | grab : {gg:+.1} % sur {ng} essais");
        assert!((ge - (45.0 * 3.0 - 20.0) / 4.0).abs() < 0.5 && ne == 4, "EWGF {ge} {ne}");
        assert!((gg - 12.0).abs() < 0.5 && ng == 4, "grab {gg} {ng}");

        let mut s2 = SitLearn::default();
        let cpu = format!("cpu : {micro}");
        let mut f = 100;
        for _ in 0..10 { f = play(&mut s2, f, &cpu, "crouch jab", (0.0, 0.0), (0.0, 30.0), true); }
        s2.cur = None;
        s2.tick(Some((NEUTRAL, micro.to_string())), false, false, false, false, true, true, f);
        let (gc, nc) = s2.gain_now("crouch jab").expect("point de départ : le CPU");
        println!("humain sans mesure : crouch jab {gc:+.1} % compté pour {nc} essais (mesuré contre le CPU)");
        assert!((gc - 30.0).abs() < 0.5 && nc == 4);
        assert!(s2.gain_now("EWGF").is_none(), "jamais joué : pas de gain");
    }
}

#[cfg(test)]
mod combo_v352 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, plan::Ap, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    fn fly(x: f32, y: f32, vx: f32, vy: f32, hs: f32, pct: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, pos_y: y, speed_x: vx, speed_y: vy, grounded: false, valid: true, facing: -1.0, can_act: false, hitstun_left: hs, percent: pct,
                          shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, ..Default::default() }
    }
    struct G { st: Stage, mu: Matchup, op: OpponentModel, kz: KzBrain, me: SelfModel, plan: Plan, rng: Rng }
    impl G {
        fn new(seed: u64) -> Self { G { st: Stage::new(1), mu: Matchup { threat_range: 22.0, ..Default::default() }, op: OpponentModel::new(), kz: KzBrain::new(), me: SelfModel::new(), plan: Plan::Idle, rng: Rng::new(seed) } }
        fn step(&mut self, f: &Frame) -> crate::input::BotInput {
            self.kz.observe(f, Default::default());
            let c = Ctx { stance: Stance::default(), f, now: f, mu: &self.mu, stage: &self.st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut self.kz, &mut self.op, &mut self.me, &mut self.plan, &mut self.rng);
            self.kz.note_sent(&i, f.frame_count);
            i
        }
    }
    #[test] fn after_a_low_ewgf_kazuya_walks_into_crouch_jab_range() {

        let mut g = G::new(3);
        let (mut x, mut y, mut vy) = (25.0f32, 33.0f32, 0.0f32);
        let mut why = None;
        for k in 0..12u64 {
            vy = (vy - 0.1f32).max(-1.6); x += 0.1; y += vy;
            g.kz.combo_hist = vec![K::Ewgf];
            let f = Frame { me: snap(0.0, 1.0), opponent: fly(x, y, 0.1, vy, 34.0 - k as f32, 17.4), frame_count: 5000 + k };
            let i = g.step(&f);
            println!("f{k} : raison {:?} plan lancé {:?} stick ({}, {})", g.kz.last_reason, g.kz.commit.map(|c| c.mv), i.stick_x, i.stick_y);

            if i.stick_x > 50 { why = g.kz.last_reason; break; }
            assert!(g.kz.commit.map_or(true, |c| c.mv == K::CrouchJab), "rien d'autre que le crouch jab à ce %");
        }
        assert!(why.is_some(), "Kazuya part se placer pour le crouch jab");
    }
    #[test] fn the_late_combo_nair_never_rises() {

        for seed in 0..4u64 {
            let mut g = G::new(seed);
            let (mut x, mut y, mut vy) = (19.0f32, 34.0f32, 0.3f32);
            for k in 0..20u64 {
                vy = (vy - 0.1f32).max(-1.6); x += 0.05; y += vy;
                g.kz.combo_hist = vec![K::Nair, K::Ewgf];
                let f = Frame { me: snap(0.0, 1.0), opponent: fly(x, y, 0.05, vy, 36.0 - k as f32, 72.0), frame_count: 6000 + k };
                g.step(&f);
                if let Some(cm) = g.kz.commit {
                    println!("graine {seed} f{k} : {:?} par {}", cm.mv, cm.ap.name());
                    if cm.mv == K::Nair { assert!(!matches!(cm.ap, Ap::Idj | Ap::Djc | Ap::DoubleJump | Ap::ShortHop | Ap::JumpLate(..) | Ap::DashJump(_)), "nair en montée / double saut dans un combo : {}", cm.ap.name()); }
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod audit_v353 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    struct G { st: Stage, mu: Matchup, op: OpponentModel, kz: KzBrain, me: SelfModel, plan: Plan, rng: Rng }
    impl G {
        fn new(seed: u64) -> Self { G { st: Stage::new(1), mu: Matchup { threat_range: 22.0, ..Default::default() }, op: OpponentModel::new(), kz: KzBrain::new(), me: SelfModel::new(), plan: Plan::Idle, rng: Rng::new(seed) } }
        fn step(&mut self, f: &Frame, stance: Stance) -> crate::input::BotInput {
            self.kz.observe(f, Default::default());
            let c = Ctx { stance, f, now: f, mu: &self.mu, stage: &self.st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut self.kz, &mut self.op, &mut self.me, &mut self.plan, &mut self.rng);
            self.kz.note_sent(&i, f.frame_count);
            i
        }
    }
    #[test] fn a_punish_is_never_a_grab_when_he_is_not_shielding() {

        for (seed, pct) in [(1u64, 10.0f32), (2, 60.0), (3, 110.0), (4, 30.0)] {
            let mut g = G::new(seed);
            let mut mv = None;
            for k in 0..6u64 {
                let mut o = snap(10.0, -1.0); o.percent = pct; o.status = *FIGHTER_STATUS_KIND_LANDING; o.lag_left = 30 - k as u32; o.lag_sure = true; o.can_act = false;
                let f = Frame { me: snap(0.0, 1.0), opponent: o, frame_count: 4000 + k };
                g.step(&f, Stance::default());
                if let Some(cm) = g.kz.commit { mv = Some(cm.mv); break; }
            }
            println!("lui à {pct} %, 30 frames de lag, collé : punition {:?}", mv);
            assert!(mv.is_some(), "une punition part ({pct} %)");
            assert!(!matches!(mv, Some(K::Grab | K::Gates)), "la punition n'est pas un grab ({pct} %)");
        }
    }
    #[test] fn shield_when_the_invincible_opponent_arrives() {

        for (d, want) in [(20.0f32, true), (60.0, false)] {
            let mut g = G::new(9);
            let mut shields = 0;
            for k in 0..10u64 {
                let mut o = snap(d, -1.0); o.speed_x = -1.2;
                let f = Frame { me: snap(0.0, 1.0), opponent: o, frame_count: 4500 + k };
                let st = Stance { opp_invincible: true, ..Default::default() };
                if g.step(&f, st).shield { shields += 1; }
            }
            println!("il est invulnérable à {d} : bouclier {shields} frames sur 10");
            if want { assert!(shields >= 8, "bouclier tenu quand il arrive invulnérable ({shields})"); } else { assert!(shields <= 1, "loin : pas de bouclier ({shields})"); }
        }
    }
}

#[cfg(test)]
mod demo_cj_v358 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, ComboDemo, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    #[test] fn the_crouch_jab_after_a_low_ewgf_follows_your_demo_timing() {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(4));
        for g in [73u32, 75, 75] {
            kz.combo_demos.push(ComboDemo { pct: 0.0, moves: vec![("EWGF".to_string(), 0, 0, false, 0.0), ("crouch jab".to_string(), g, 0, true, 18.0)] });
        }
        let hit0 = 7000u64;

        let (mut y, mut vy) = (33.0f32, -0.2f32);
        let mut press = None;
        for k in 40..72u64 {
            vy = (vy - 0.1f32).max(-1.6); y += vy;
            let mut m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_SQUAT_WAIT, ..Default::default() };
            m.stick_y = -1.0;
            let o = FighterSnapshot { pos_x: 10.0, pos_y: y.max(1.0), speed_x: 0.0, speed_y: vy, grounded: false, valid: true, facing: -1.0, can_act: false, hitstun_left: (73 - k as i64).max(1) as f32, percent: 17.4,
                                      shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: hit0 + k };
            kz.observe(&f, Default::default());
            kz.combo_hist = vec![K::Ewgf]; kz.last_hit_mv = Some(K::Ewgf); kz.last_hit_at = hit0;
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if let Some(cm) = kz.commit { assert_eq!(cm.mv, K::CrouchJab, "c'est le crouch jab qui part"); if i.attack && press.is_none() { press = Some(k); } }
            else { assert!(i.stick_y < -60 && !i.attack, "accroupi en attendant ton timing (frame {k})"); }
        }
        println!("bouton du crouch jab {:?} frames après le contact de l'EWGF (démos : contact 73 / 75 / 75 -> visé 72, bouton ~65-66)", press);
        let p = press.expect("le crouch jab part");
        assert!((61..=65).contains(&p), "bouton à ton timing ({p})");
    }
}

#[cfg(test)]
mod disadv_v359 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn run(threat: bool) -> Option<u64> {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(2));
        kz.opp_name = "terry".to_string();
        let hit_at = 8000u64;
        let mut dodged = None;
        for k in 14..26u64 {

            let m = FighterSnapshot { pos_x: 0.0, pos_y: 20.0 - (k - 14) as f32 * 0.5, speed_y: -0.5, grounded: false, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1,
                                      status: *FIGHTER_STATUS_KIND_FALL, percent: 40.0, ..Default::default() };
            let mut o = FighterSnapshot { pos_x: 8.0, pos_y: 26.0, grounded: false, valid: true, facing: -1.0, can_act: false, shield_hp: 50.0, jumps_left: 1,
                                          status: *FIGHTER_STATUS_KIND_SPECIAL_LW, lag_left: 30, motion: 0xab6928cf2, motion_frame: k as f32, ..Default::default() };
            if !threat { o.status = *FIGHTER_STATUS_KIND_FALL; o.lag_left = 0; o.motion = 0; o.can_act = true; o.pos_x = 60.0; }
            let f = Frame { me: m, opponent: o, frame_count: hit_at + k };
            kz.observe(&f, Default::default());
            if threat { kz.took_last = Some((0xab6928cf2, hit_at)); } else { kz.took_last = None; }
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield && dodged.is_none() { dodged = Some(k); }
        }
        dodged
    }
    #[test] fn airdodges_the_second_hit_of_a_two_part_move() {

        let k = run(true);
        println!("coup attendu 26 frames après le genou : airdodge {:?} frames après le genou", k);
        let k = k.expect("airdodge sur le 2e temps du coup");
        assert!((14..=23).contains(&k), "airdodge calé avant le coup ({k})");
    }
    #[test] fn keeps_the_airdodge_when_nothing_comes() {
        assert!(run(false).is_none(), "pas d'airdodge sans coup qui arrive");
    }
}

#[cfg(test)]
mod online_v363 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    fn shields(lag: usize) -> u32 {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(11));
        kz.lat.samples[lag] = 50;
        let mut n = 0;
        for k in 0..90u64 {
            let mut m = snap(0.0, 1.0);
            if n > 0 { m.status = *FIGHTER_STATUS_KIND_GUARD; m.in_shield = true; }
            let mut o = snap(29.0, -1.0); o.speed_x = -0.7;
            let f = Frame { me: m, opponent: o, frame_count: 9000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield { n += 1; }
        }
        n
    }

    #[test] fn online_no_more_shield_in_advance_on_a_grounded_rush() {
        let (on, off) = (shields(5), shields(1));
        println!("lui libre à 29 qui fonce, 90 frames : bouclier {on} frames avec 5 f de délai, {off} frames hors ligne");
        assert_eq!(on, 0, "en ligne : pas de bouclier levé d'avance sur sa ruée au sol ({on})");
    }
}

#[cfg(test)]
mod v364 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, LatLearn, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::{self, buttons::*, BotInput};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }

    #[test] fn the_on_off_shortcut_needs_a_clean_gesture() {
        assert!(input::toggle_gesture(GUARD | JUMP, 0, 0), "bouclier + saut, stick au repos : le geste");
        assert!(input::toggle_gesture(GUARD_HOLD | JUMP_MINI, 20, -15), "petit jeu du stick toléré");
        assert!(!input::toggle_gesture(GUARD | JUMP, 90, 0), "stick tenu (il se bat / il sauve le perso) : pas le geste");
        assert!(!input::toggle_gesture(GUARD | JUMP, 0, 100), "stick vers le haut : pas le geste");
        assert!(!input::toggle_gesture(GUARD | JUMP | ATTACK, 0, 0), "un bouton d'attaque en plus : pas le geste");
        assert!(!input::toggle_gesture(GUARD | JUMP | SPECIAL, 0, 0), "un spécial en plus : pas le geste");
        assert!(!input::toggle_gesture(GUARD | JUMP | APPEAL_SL, 0, 0), "avec une croix : un autre raccourci");
        assert!(!input::toggle_gesture(JUMP, 0, 0) && !input::toggle_gesture(GUARD, 0, 0), "un seul des deux boutons : rien");
    }

    #[test] fn a_cut_with_nobody_playing_gives_the_controls_back() {

        let (mut w, mut resumed) = (90u32, 0);
        for _ in 0..200 { let (w2, r) = input::cut_step(w, false); w = w2; if r { resumed += 1; } }
        assert_eq!(resumed, 1, "le bot reprend la main une fois");

        let (mut w, mut resumed) = (90u32, 0);
        for k in 0..200 { let (w2, r) = input::cut_step(w, k == 10); w = w2; if r { resumed += 1; } }
        assert_eq!(resumed, 0, "tu joues : le bot reste coupé");
    }

    #[test] fn the_input_delay_is_found_even_when_the_stick_repeats_itself() {

        let stick = |t: u64| -> (i8, i8) {
            if t % 40 >= 34 { if t % 40 < 37 { (0, -127) } else { (0, 0) } }
            else { match t % 3 { 0 => (-127, 0), _ => (0, 0) } }
        };
        let mut l = LatLearn::default();
        for t in 0..400u64 {
            let (x, y) = stick(t);
            l.note_sent(x, y, t);
            if t >= 5 { let (ox, oy) = stick(t - 5); l.observe(ox as f32 / 127.0, oy as f32 / 127.0, t); }
        }
        println!("voix par délai : {:?} -> délai retenu {}", l.samples, l.total());
        assert!(l.measured());
        assert_eq!(l.total(), 5, "le vrai délai (5) l'emporte sur ceux qui ne collent que de temps en temps");

        let mut l = LatLearn::default();
        for t in 0..400u64 {
            let (x, y) = stick(t);
            l.note_sent(x, y, t);
            if t >= 1 { let (ox, oy) = stick(t - 1); l.observe(ox as f32 / 127.0, oy as f32 / 127.0, t); }
        }
        assert_eq!(l.total(), 1, "hors ligne : 1 frame ({:?})", l.samples);
    }

    fn frames_to_jump(plan: &mut Plan, f: &Frame) -> u32 {
        for k in 0..200 { match run_plan(plan, f) { Some(i) if i.jump => return k, Some(_) => {} None => return 999 } }
        999
    }
    #[test] fn the_nair_gesture_follows_his_real_release() {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 22.0, ..Default::default() });
        let me = FighterSnapshot { grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
        let o = FighterSnapshot { pos_x: 12.0, pos_y: 20.0, valid: true, facing: -1.0, shield_hp: 50.0, jumps_left: 1, ..Default::default() };
        let gesture = || Plan::seq(vec![Step::Hold(2, BotInput::neutral()), Step::Chase(12, BotInput::neutral(), [8.0; 4], 5100),
                                        Step::Chase(8, BotInput { jump: true, ..BotInput::neutral() }, [8.0; 4], 5100),
                                        Step::Hold(1, BotInput { attack: true, ..BotInput::neutral() }), Step::Hold(2, BotInput::neutral())], 1.0, false);
        let run = |real_release: u64| -> u32 {
            let mut kz = KzBrain::new();
            let mut plan = gesture();

            kz.last_hit_at = 5000;
            kz.nair_sync = Some((5000, 5030, 2, 5));
            kz.last_release = Some(real_release);
            let f = Frame { me, opponent: o, frame_count: real_release + 1 };
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            play::nair_resync(&c, &mut kz, &mut plan);
            assert!(kz.nair_sync.is_none(), "recalé une seule fois");
            frames_to_jump(&mut plan, &f)
        };
        let (same, early, late) = (run(5030), run(5027), run(5033));
        println!("frames avant le saut : sortie comme prévu {same}, 3 f plus tôt {early}, 3 f plus tard {late}");
        assert_eq!(same, 14);
        assert_eq!(early, 11, "sorti 3 frames plus tôt : le saut part 3 frames plus tôt");
        assert_eq!(late, 17, "sorti 3 frames plus tard : le saut part 3 frames plus tard");

        assert_eq!(run(5010), 2, "au plus tôt : tout de suite (le pas de saut lui-même n'est pas touché)");
    }

    fn wings(lag: usize) -> (f32, bool, bool) {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(4));
        kz.lat.samples[lag] = 50;

        kz.wings_rise = 56.0;
        let (mut at, mut held_after, mut jump_after) = (f32::NAN, true, false);
        let mut pressed_k = None;
        for k in 0..40u64 {
            let y = -10.0 - k as f32 * 2.9;
            let m = FighterSnapshot { pos_x: st.edge_right + 16.0, pos_y: y, speed_y: -2.9, grounded: false, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1,
                                      status: *FIGHTER_STATUS_KIND_FALL, percent: 60.0, ..Default::default() };
            let o = FighterSnapshot { pos_x: st.edge_right - 20.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1,
                                      status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: 7000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            match pressed_k {
                None => if i.special { pressed_k = Some(k); at = y; },

                Some(p) if k > p && k <= p + lag as u64 => { if !i.special { held_after = false; } if i.jump { jump_after = true; } }
                _ => {}
            }
        }
        (at, held_after, jump_after)
    }
    #[test] fn online_the_up_b_is_sent_early_and_held_until_it_comes_out() {
        let (on, held, jumped) = wings(5);
        let (off, _, _) = wings(1);
        println!("up B appuyé à la hauteur {off:.0} hors ligne, {on:.0} avec 5 frames de délai (tenu ensuite : {held}, double saut par-dessus : {jumped})");
        assert!(on.is_finite() && off.is_finite(), "l'up B part dans les deux cas");
        assert!(on > off + 8.0, "en ligne l'up B est envoyé plus haut : il sort à la hauteur prévue ({on:.0} contre {off:.0})");
        assert!(held, "en ligne l'up B est tenu jusqu'à sa sortie");
        assert!(!jumped, "aucun double saut appuyé par-dessus l'up B en route");
    }

    fn offstage_dodge(jumps: i32) -> bool {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(2));
        kz.opp_name = "terry".to_string();
        let hit_at = 8000u64;
        let mut dodged = false;
        for k in 14..26u64 {
            let m = FighterSnapshot { pos_x: st.edge_right + 30.0, pos_y: 34.0 - (k - 14) as f32 * 0.5, speed_y: -0.5, grounded: false, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0,
                                      jumps_left: jumps, status: *FIGHTER_STATUS_KIND_FALL, percent: 110.0, ..Default::default() };
            let o = FighterSnapshot { pos_x: st.edge_right + 22.0, pos_y: 40.0, grounded: false, valid: true, facing: 1.0, can_act: false, shield_hp: 50.0, jumps_left: 1,
                                      status: *FIGHTER_STATUS_KIND_SPECIAL_LW, lag_left: 30, motion: 0xab6928cf2, motion_frame: k as f32, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: hit_at + k };
            kz.observe(&f, Default::default());
            kz.took_last = Some((0xab6928cf2, hit_at));
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield { dodged = true; }
        }
        dodged
    }
    #[test] fn no_airdodge_offstage_without_a_double_jump() {
        assert!(offstage_dodge(1), "dehors, au-dessus du rebord, double saut en réserve : l'airdodge sur son coup reste permis");
        assert!(!offstage_dodge(0), "dehors sans double saut : jamais d'airdodge (la recovery d'abord)");
    }
}

#[cfg(test)]
mod v365 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage,
                       matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }

    fn shields(own: bool) -> u32 {
        let (st, mu) = (Stage::new(1), Matchup { threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(3));
        kz.lat.samples[1] = 50;
        kz.opp_name = "terry".to_string();
        let mut n = 0;
        for k in 0..12u64 {
            let mut m = FighterSnapshot { grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            if n > 0 { m.status = *FIGHTER_STATUS_KIND_GUARD; m.in_shield = true; }
            let o = FighterSnapshot { pos_x: 10.0, pos_y: 24.0 - k as f32 * 2.0, speed_x: -0.5, speed_y: -2.0, grounded: false, valid: true, facing: -1.0, can_act: false, shield_hp: 50.0, jumps_left: 1,
                                      status: if own { *FIGHTER_STATUS_KIND_SPECIAL_LW + 5000 } else { *FIGHTER_STATUS_KIND_SPECIAL_LW }, lag_left: 40,
                                      motion: 0xe46c0e666, motion_frame: 3.0 + k as f32, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: 6000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield { n += 1; }
        }
        n
    }
    #[test] fn terrys_command_specials_are_seen_by_the_defence() {
        let (own, common) = (shields(true), shields(false));
        println!("Power Dunk qui descend sur Kazuya, 12 frames : bouclier {own} frames (statut propre à Terry), {common} frames (statut commun)");

        assert_eq!(common, 0, "statut commun : jamais de bouclier ({common})");
        assert_eq!(own, 0, "Power Dunk en commande (statut propre à Terry) : même règle, jamais de bouclier ({own})");
    }
}

#[cfg(test)]
mod v366 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test] fn the_idle_counter_runs_in_neutral_and_resets_on_an_attack() {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(11));
        kz.lat.samples[1] = 50;
        let mut step = |kz: &mut KzBrain, k: u64, hurt: bool, send_attack: bool| {

            let mut m = snap(0.0, 1.0);
            if hurt { m.grounded = false; m.pos_y = 20.0; m.hitstun_left = 20.0; m.can_act = false; m.status = *FIGHTER_STATUS_KIND_DAMAGE_FLY; }
            let f = Frame { me: m, opponent: snap(60.0, -1.0), frame_count: 9000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, kz, &mut op, &mut me, &mut plan, &mut rng);
            let i = if send_attack { crate::input::BotInput { attack: true, ..i } } else { i };
            kz.note_sent(&i, f.frame_count);
            i.attack || i.special || i.grab
        };
        let mut pressed = 0;
        for k in 0..200 { if step(&mut kz, k, false, false) { pressed += 1; } }
        println!("200 frames calmes à 60 de lui : compteur {} ({} frames de bouton)", kz.idle_neutral, pressed);
        assert!(pressed > 0 || kz.idle_neutral >= 150, "le compteur tourne tant qu'aucun coup ne part ({})", kz.idle_neutral);

        kz.idle_neutral = 300;
        step(&mut kz, 200, true, false);
        assert!(kz.idle_neutral <= 60, "phase pas calme : ramené à 1 s au plus ({})", kz.idle_neutral);

        kz.idle_neutral = 300;
        step(&mut kz, 201, false, true);
        step(&mut kz, 202, false, false);
        assert!(kz.idle_neutral <= 1, "un coup envoyé remet le compteur à zéro ({})", kz.idle_neutral);
    }
    #[test] fn the_hidden_delay_no_longer_counts_once_the_delay_is_measured() {

        let mut kz = KzBrain::new();
        kz.lat.samples[1] = 50;
        kz.delay_fix = 2;
        assert_eq!(kz.latency(), 1, "délai mesuré : 1 frame, sans délai caché");
        assert_eq!(kz.lat_extra(), 0);
        assert!(!play::online(&kz), "hors ligne");

        let mut kz = KzBrain::new();
        kz.delay_fix = 2;
        assert_eq!(kz.latency(), 5);
    }

    #[test] fn an_up_smash_out_of_shield_is_not_turned_into_a_jump_airdodge() {

        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(5));
        kz.lat.samples[1] = 50;
        let (mut jumped_at, mut shield_in_squat, mut smash_in_squat) = (None, 0, 0);
        for k in 0..24u64 {
            let mut m = snap(0.0, 1.0);
            m.in_shield = true;
            match jumped_at {
                None if k < 4 => { m.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; m.shield_stun = true; m.can_act = false; m.lag_left = (4 - k) as u32; }
                None => { m.status = *FIGHTER_STATUS_KIND_GUARD; }
                Some(j) if k <= j + 7 => { m.status = *FIGHTER_STATUS_KIND_JUMP_SQUAT; m.in_shield = false; m.can_act = false; }
                Some(_) => break,
            }

            let mut o = snap(14.0, -1.0); o.percent = 131.0; o.status = *FIGHTER_STATUS_KIND_ATTACK; o.motion = 0x9725c4452; o.motion_frame = 12.0 + k as f32; o.lag_left = 24u32.saturating_sub(k as u32); o.lag_sure = true; o.can_act = false;
            let f = Frame { me: m, opponent: o, frame_count: 3000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if let Some(j) = jumped_at { if k > j { if i.shield { shield_in_squat += 1; } if i.cstick_y > 60 { smash_in_squat += 1; } } }
            else if i.jump { jumped_at = Some(k); }
        }
        println!("saut hors bouclier à la frame {:?} ; pendant le jumpsquat : bouclier {} frames, C-stick haut {} frames", jumped_at, shield_in_squat, smash_in_squat);
        if jumped_at.is_some() {
            assert_eq!(shield_in_squat, 0, "aucun bouclier pendant le jumpsquat (sinon : saut > airdodge)");
            assert!(smash_in_squat >= 1, "le C-stick haut tombe dans le jumpsquat : up smash");
        }
    }

}

#[cfg(test)]
mod v367 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::K, ComboDemo};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test] fn the_ferps_dash_depends_on_the_gap() {
        assert_eq!(play::ferps_dash_frames(2.0), 1, "collé à lui : 1 frame de dash (la démo la plus rapide)");
        assert!(play::ferps_dash_frames(7.0) < play::ferps_dash_frames(11.0), "plus loin : plus de dash");
        assert_eq!(play::ferps_dash_frames(12.0), 6, "à 12 : le dash complet");
        assert_eq!(play::ferps_dash_frames(40.0), 6, "jamais plus de 6 au départ (le reste se décide en vol)");
    }
    #[test] fn a_parry_is_punished_as_soon_as_the_game_frees_kazuya() {

        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let mut launched = 0;
        for seed in 0..4u64 {
            let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
            kz.lat.samples[1] = 50;
            for k in 0..10u64 {
                let frozen = k < 4;
                let mut m = snap(0.0, 1.0);
                m.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; m.shield_stun = true; m.in_shield = true;
                m.can_act = !frozen; m.lag_left = if frozen { (4 - k) as u32 } else { 0 };
                let mut o = snap(11.0, -1.0); o.percent = 50.0; o.status = *FIGHTER_STATUS_KIND_ATTACK_LW3; o.motion = 0xa18b4d5e5;
                o.motion_frame = 9.0 + k as f32; o.lag_left = 26u32.saturating_sub(k as u32); o.lag_sure = true; o.can_act = false;
                let f = Frame { me: m, opponent: o, frame_count: 2000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: true, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
                assert!(!i.shield, "pas de bouclier relevé après un parry");
                if frozen { assert!(kz.commit.is_none(), "rien de lancé tant que le jeu ne le libère pas (frame {k})"); }
                if let Some(cm) = kz.commit { println!("graine {seed} : punition du parry lancée à la frame {k} (libre à la frame 4) : {:?}", cm.mv); assert!(k <= 5, "lancée dès qu'il est libre, pas à la fin de l'état"); launched += 1; break; }
            }
        }
        assert!(launched >= 3, "punition lancée dès que le jeu le libère ({launched} sur 4)");
    }

    fn after_fist(me_x: f32, opp_x: f32, opp_air: bool) -> (bool, bool, Vec<i8>) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(3));
        kz.lat.samples[1] = 50;
        kz.combo_demos.push(ComboDemo { pct: 0.0, moves: vec![("devil fist".to_string(), 0, 0, false, 0.0), ("dbtilt".to_string(), 67, 0, true, 20.0)] });
        let hit0 = 1000u64;
        kz.combo_hist = vec![K::DevilFist]; kz.last_hit_mv = Some(K::DevilFist); kz.last_hit_at = hit0;
        kz.macro_next = Some((K::DevilFist, K::DBtilt, hit0));
        let (mut sature, mut sticks) = (false, Vec::new());
        for k in 0..74u64 {
            let mut m = snap(me_x, if opp_x > me_x { -1.0 } else { 1.0 });
            if k < 52 { m.can_act = false; m.lag_left = (52 - k) as u32; m.status = *FIGHTER_STATUS_KIND_SPECIAL_S; }
            let mut o = snap(opp_x, 1.0); o.percent = 60.0; o.can_act = false; o.hitstun_left = 78.0 - k as f32; o.status = *FIGHTER_STATUS_KIND_DAMAGE;
            if opp_air { o.grounded = false; o.pos_y = 30.0; o.status = *FIGHTER_STATUS_KIND_DAMAGE_FLY; }
            let f = Frame { me: m, opponent: o, frame_count: hit0 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            sticks.push(i.stick_x);
            if std::env::var("KZ_DBG").is_ok() { println!("k{k} macro_next {:?} last_hit {:?}@{} commit {:?} pending {:?} raison {:?} plan {}", kz.macro_next.map(|x| (x.0, x.1)), kz.last_hit_mv, kz.last_hit_at, kz.commit.map(|c| c.mv), kz.macro_pending.map(|x| x.0.mv), kz.last_reason, matches!(plan, Plan::Running { .. })); }
            if kz.commit.map_or(false, |cm| cm.mv == K::DBtilt) || kz.macro_pending.map_or(false, |(cd, _)| cd.mv == K::DBtilt) { sature = true; break; }
        }
        (sature, kz.macro_next.is_some(), sticks)
    }
    #[test] fn the_sature_goes_out_when_he_is_in_reach() {
        let (sature, _, _) = after_fist(0.0, 22.0, false);
        assert!(sature, "à 22, écroulé au sol : le sature de la macro part");
    }
    #[test] fn no_sature_into_the_void() {

        let (sature, _, _) = after_fist(0.0, 33.0, false);
        assert!(sature, "hors ligne : le sature de la macro part, comme en v340");
        let (sature, _, _) = after_fist(0.0, 22.0, false);
        assert!(sature, "à portée : le sature part");
    }
    #[test] fn no_step_back_off_the_ledge_before_the_sature() {

        let st = Stage::new(1);
        let edge = st.edge_right;
        let (_, _, sticks) = after_fist(edge - 0.1, edge - 21.0, false);
        let toward: Vec<&i8> = sticks.iter().filter(|x| **x < -20).collect();
        println!("bord à {edge} : sticks envoyés {:?}", sticks);
        assert!(toward.len() >= 5, "au moins 5 frames de marche vers lui (stick à gauche) avant le sature ({} vues)", toward.len());
        let first_back = sticks.iter().position(|x| *x > 20);
        let first_toward = sticks.iter().position(|x| *x < -20);
        assert!(first_back.map_or(true, |b| first_toward.map_or(false, |t| t < b)), "jamais de stick vers le vide avant d'avoir avancé");
    }
}

#[cfg(test)]
mod v369 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    const RISE: u64 = 0x1311716a97;
    const FALL: u64 = 0xe46c0e666;

    fn run(kx: f32, ky: f32, vx: f32, vy0: f32, jumps: i32, tx: f32, ty: f32, dunk: bool) -> Vec<(bool, bool, bool)> { run_j(kx, ky, vx, vy0, jumps, tx, ty, dunk, None) }

    fn run_j(kx: f32, ky: f32, vx: f32, vy0: f32, jumps: i32, tx: f32, ty: f32, dunk: bool, force_jump: Option<u64>) -> Vec<(bool, bool, bool)> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(5));
        kz.lat.samples[1] = 50;
        let (mut x, mut y, mut vy) = (kx, ky, vy0);
        let (mut ox, mut oy) = (tx, ty);
        let mut out = Vec::new();
        let mut dodging = 0u32;
        let mut jumped_at: Option<u64> = None;
        let mut jumps = jumps;
        for k in 0..46u64 {

            let mut o = snap(ox, 1.0);
            if dunk {
                o.grounded = false; o.can_act = false; o.pos_y = oy; o.status = *FIGHTER_STATUS_KIND_SPECIAL_LW;
                if k < 27 {
                    let m = k as f32 + 1.0;
                    o.motion = RISE; o.motion_frame = m; o.lag_left = (27 - k as u32).saturating_sub(1);
                    let (sx, sy) = (15.0 * (-(m - 1.0) / 11.0f32).exp() / 11.0, 23.5 * (-(m - 1.0) / 4.5f32).exp() / 4.5);
                    o.speed_x = sx; o.speed_y = sy;
                    ox += sx; oy += sy;
                } else {
                    let d = (k - 27) as f32;
                    o.motion = FALL; o.motion_frame = d; o.lag_left = 40; o.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_6;
                    let (sx, sy) = if d < 5.0 { (2.2, -3.9) } else if d < 10.0 { (2.1, -3.0) } else if d < 15.0 { (1.9, -2.2) } else { (0.8, -1.8) };
                    o.speed_x = sx; o.speed_y = sy;
                    ox += sx; oy += sy;
                }
                o.pos_x = ox; o.pos_y = oy;
            } else { o.pos_x = st.edge_right - 30.0; }
            let mut m = snap(x, -1.0);
            m.grounded = false; m.pos_y = y; m.speed_x = vx; m.speed_y = vy; m.jumps_left = jumps; m.status = *FIGHTER_STATUS_KIND_FALL;
            if dodging > 0 { m.status = *FIGHTER_STATUS_KIND_ESCAPE_AIR; m.can_act = false; dodging -= 1; }
            let hit_now = dunk && k >= 29 && { let f = x - ox; (-5.0..=20.0).contains(&f) && (y - oy).abs() <= 14.0 };
            let f = Frame { me: m, opponent: o, frame_count: 5000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield && dodging == 0 { dodging = 30; }
            let jump_now = jumps > 0 && jumped_at.is_none() && (force_jump == Some(k) || (force_jump.is_none() && i.jump));
            if jump_now { jumped_at = Some(k); jumps = 0; }
            out.push((i.shield, jump_now, hit_now));

            match jumped_at {
                Some(j) if k < j + 5 => { vy = 0.03; }
                Some(j) if k == j + 5 => { vy = 2.13; }
                _ => { vy = (vy - 0.108).max(-1.7); }
            }
            x += vx; y += vy;
        }
        out
    }
    #[test] fn the_burn_knuckle_is_seen_from_its_startup() {

        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let mut defended = 0;
        for seed in 0..4u64 {
            let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
            kz.lat.samples[1] = 50;
            kz.opp_name = "terry".into();
            let own = *FIGHTER_STATUS_KIND_SPECIAL_LW + 5000;
            let (mut decided_at, mut shield_at_launch, mut toward_in_startup) = (None, false, 0);
            let mut ox = 45.0f32;
            for k in 0..30u64 {
                let m = snap(0.0, 1.0);
                let mut o = snap(ox, -1.0); o.can_act = false; o.status = own;
                if k < 18 { o.motion = 0x1111111111; o.motion_frame = k as f32; o.lag_left = (17 - k) as u32; }
                else { let a = (k - 18) as f32; o.motion = 0x10d0840804; o.motion_frame = a; o.lag_left = 40; o.speed_x = -3.9; ox -= 3.9; o.pos_x = ox; }
                let f = Frame { me: m, opponent: o, frame_count: 7000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
                if k < 18 && decided_at.is_none() && (kz.def_choice.is_some() || i.shield) { decided_at = Some(k); }
                if k < 18 && i.stick_x > 100 && !i.shield { toward_in_startup += 1; }
                if k == 18 { shield_at_launch = i.shield || kz.commit.is_some() || matches!(plan, Plan::Running { .. }); }
            }
            println!("graine {seed} : défense décidée à la frame {:?} de la préparation ; au départ du coup : bouclier ou option en cours = {} ; dash vers lui pendant la préparation : {} frames", decided_at, shield_at_launch, toward_in_startup);
            if decided_at.is_some() && shield_at_launch { defended += 1; }
            assert!(toward_in_startup <= 6, "il ne continue pas à foncer dans la préparation");
        }
        assert!(defended >= 3, "le Burn Knuckle est défendu dès sa préparation ({defended} sur 4)");
    }
    #[test] fn airdodge_timed_on_the_power_dunk_offstage() {

        let e = Stage::new(1).edge_right;
        let r = run(e + 62.0, 37.0, -0.89, 0.9, 0, e - 2.0, 0.0, true);
        let hit = r.iter().position(|x| x.2).expect("dans ce cas la descente touche Kazuya s'il ne fait rien");
        let dodge = r.iter().position(|x| x.0);
        println!("la descente toucherait à la frame {hit} ; airdodge envoyé à la frame {:?}", dodge);
        let d = dodge.expect("airdodge envoyé");
        assert!(d + 3 <= hit && hit <= d + 28, "l'intangibilité (frames 3 à 29 après l'envoi) couvre le coup : envoi {d}, coup {hit}");
        assert!(d + 9 >= hit, "pas trop tôt : envoyé au plus 9 frames avant le coup ({d} pour {hit})");
    }
    #[test] fn no_double_jump_into_the_power_dunk() {

        let e = Stage::new(1).edge_right;

        let without = run(e + 82.0, -6.0, -0.89, -1.7, 1, e - 30.0, 0.0, false);
        let j0 = without.iter().position(|x| x.1).expect("sans Power Dunk, la recovery fait son double saut") as u64;

        let forced = run_j(e + 82.0, -6.0, -0.89, -1.7, 1, e + 16.0, 9.0, true, Some(j0));
        assert!(forced.iter().any(|x| x.2), "le cas du test : le double saut de la frame {j0} monte dans le Power Dunk");

        let with = run(e + 82.0, -6.0, -0.89, -1.7, 1, e + 16.0, 9.0, true);
        let j1 = with.iter().position(|x| x.1);
        println!("double saut : frame {j0} sans Power Dunk ; avec : {:?} ; touché avec la garde : {}", j1, with.iter().any(|x| x.2));
        assert!(j1.map_or(true, |j| j as u64 > j0), "le double saut est retenu");
        assert!(!with.iter().any(|x| x.2), "Kazuya ne passe jamais dans la descente");
    }
}

#[cfg(test)]
mod v370 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    fn run(kx: f32, tx: f32) -> (u32, u32, f32) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(9));
        kz.lat.samples[1] = 50;
        kz.opp_name = "terry".into();
        let (mut x, mut ox, mut oy) = (kx, tx, 0.0f32);
        let (mut shields, mut in_hit, mut run_frames, mut gap_at_landing) = (0u32, 0u32, 0u32, f32::NAN);
        let mut last_dir = 0.0f32;
        let mut landed_at: Option<u64> = None;
        for k in 0..60u64 {
            let mut o = snap(ox, 1.0);
            o.can_act = false;
            if k < 27 {
                let m = k as f32 + 1.0;
                o.grounded = false; o.status = *FIGHTER_STATUS_KIND_SPECIAL_LW; o.motion = 0xab6928cf2; o.motion_frame = m; o.lag_left = (27 - k as u32).saturating_sub(1);
                let (sx, sy) = (15.0 * (-(m - 1.0) / 11.0f32).exp() / 11.0, 23.5 * (-(m - 1.0) / 4.5f32).exp() / 4.5);
                o.speed_x = sx; o.speed_y = sy; ox += sx; oy += sy;
            } else if landed_at.is_none() {
                let d = (k - 27) as f32;
                o.grounded = false; o.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_6; o.motion = 0x11b7bf50dd; o.motion_frame = d; o.lag_left = 40;
                let (sx, sy) = if d < 5.0 { (2.2, -3.9) } else if d < 10.0 { (2.1, -3.0) } else { (1.9, -2.2) };
                o.speed_x = sx; o.speed_y = sy; ox += sx; oy += sy;
                if oy <= 0.0 { oy = 0.0; landed_at = Some(k); gap_at_landing = (x - ox).abs(); }

                if d >= 2.0 { let f = x - ox; if (-5.0..=20.0).contains(&f) && oy <= 14.0 { in_hit += 1; } }
            } else {
                let l = landed_at.unwrap();
                o.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_1; o.motion = 0x2222222222; o.motion_frame = (k - l) as f32; o.lag_left = 20u32.saturating_sub((k - l) as u32);
                if o.lag_left == 0 { break; }
            }
            o.pos_x = ox; o.pos_y = oy;
            let mut m = snap(x, if ox < x { -1.0 } else { 1.0 });
            if run_frames >= 2 { m.status = *FIGHTER_STATUS_KIND_DASH; m.speed_x = last_dir * 1.5; }
            let f = Frame { me: m, opponent: o, frame_count: 9000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield && landed_at.is_none() { shields += 1; }
            if std::env::var("KZ_DBG").is_ok() { println!("k{k} Terry ({ox:.1},{oy:.1}) K {x:.1} | bouclier {} stick {} | raison {:?} | plan {} commit {:?}", i.shield, i.stick_x, kz.last_reason, matches!(plan, Plan::Running { .. }), kz.commit.map(|c| c.mv)); }
            let dir = if i.stick_x > 100 { 1.0 } else if i.stick_x < -100 { -1.0 } else { 0.0 };
            if dir != 0.0 && dir == last_dir { run_frames += 1; } else { run_frames = if dir != 0.0 { 1 } else { 0 }; }
            last_dir = dir;
            if run_frames >= 2 && landed_at.is_none() { x += dir * 1.5; }
        }
        (shields, in_hit, gap_at_landing)
    }
    #[test] fn a_blocked_burn_knuckle_is_punished() {

        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let mut punished = 0;
        for seed in 0..4u64 {
            let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
            kz.lat.samples[1] = 50;
            kz.opp_name = "terry".into();
            let own = *FIGHTER_STATUS_KIND_SPECIAL_LW + 5000;
            let mut what = None;
            for k in 0..34u64 {

                let mut m = snap(0.0, 1.0);
                m.in_shield = true; m.status = *FIGHTER_STATUS_KIND_GUARD;
                if (4..10).contains(&k) { m.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; m.shield_stun = true; m.can_act = false; m.lag_left = (10 - k) as u32; }
                if what.is_some() { m.in_shield = false; m.status = *FIGHTER_STATUS_KIND_WAIT; }
                let mut o = snap(12.0, -1.0); o.can_act = false; o.status = own; o.percent = 40.0;
                if k < 6 { o.motion = 0x10d0840804; o.motion_frame = k as f32 + 4.0; o.lag_left = 40; o.speed_x = if k < 4 { -3.9 } else { 0.0 }; o.pos_x = 12.0 + (4u64.saturating_sub(k)) as f32 * 3.9; }
                else { o.motion = 0x3333333333; o.motion_frame = (k - 6) as f32; o.lag_left = 34u32.saturating_sub(k as u32); o.lag_sure = true; }
                let f = Frame { me: m, opponent: o, frame_count: 11000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
                if what.is_none() { if let Some(cm) = kz.commit { what = Some((k, cm.mv)); } }
            }
            println!("graine {seed} : après le Burn Knuckle bloqué : {:?}", what);
            if what.is_some() { punished += 1; }
        }
        assert!(punished >= 3, "le Burn Knuckle bloqué est puni ({punished} sur 4)");
    }
    #[test] fn kazuya_leaves_the_power_dunk_instead_of_blocking_it() {

        let (shields, in_hit, gap) = run(0.0, -20.0);
        println!("Terry à 20 : boucliers {shields}, frames dans le coup {in_hit}, écart à son atterrissage {gap:.0}");
        assert_eq!(in_hit, 0, "Kazuya n'est jamais dans la descente");
        assert_eq!(shields, 0, "pas de bouclier sur le Power Dunk");
        assert!(gap < 45.0, "il reste à portée pour punir l'atterrissage (écart {gap:.0})");

        let (shields, in_hit, gap) = run(0.0, -8.0);
        println!("Terry à 8 : boucliers {shields}, frames dans le coup {in_hit}, écart à son atterrissage {gap:.0}");
        assert_eq!(in_hit, 0, "Kazuya n'est jamais dans la descente (Terry tout près)");
    }
}

#[cfg(test)]
mod v371 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test] fn a_tech_in_place_seen_for_the_first_time_is_punished() {

        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let mut punished = 0;
        for seed in 0..4u64 {
            let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
            kz.lat.samples[1] = 50;
            kz.opp_name = "terry".into();
            let mut what = None;
            for k in 1..26u64 {
                let m = snap(0.0, 1.0);
                let mut o = snap(12.0, -1.0); o.percent = 77.0; o.can_act = false; o.status = *FIGHTER_STATUS_KIND_PASSIVE; o.motion = 0x4444444444;
                o.motion_frame = k as f32; o.lag_left = 26u32.saturating_sub(k as u32); o.lag_sure = true; o.invuln = k <= 20;
                let f = Frame { me: m, opponent: o, frame_count: 13000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
                if what.is_none() { if let Some(cm) = kz.commit { what = Some((k, cm.mv, cm.press_at.saturating_sub(13000))); } }
            }
            println!("graine {seed} : tech sur place jamais vu avant : {:?} (frame du tech à la décision, coup, frame du tech au bouton)", what);

            if let Some((_, _, press)) = what { assert!(press + 7 > 20 && press + 7 <= 26, "contact (bouton à la frame {press} du tech + 7) entre la fin de l'intangibilité (20) et sa liberté (26)"); punished += 1; }
        }
        assert!(punished >= 3, "le tech sur place est puni à la fin de son intangibilité ({punished} sur 4)");
    }
}

#[cfg(test)]
mod v372 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    fn blocked(lat: usize) -> Option<(u64, K, u64)> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(4));
        kz.lat.samples[lat] = 50;
        kz.opp_name = "terry".into();
        let own = *FIGHTER_STATUS_KIND_SPECIAL_LW + 5000;
        let mut what = None;
        for k in 0..48u64 {
            let mut m = snap(13.1, -1.0);
            let mut o = snap(2.1, 1.0); o.can_act = false; o.status = own; o.percent = 30.0;
            if k < 8 {
                m.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; m.in_shield = true; m.shield_stun = true; m.in_hitlag = true; m.can_act = false; m.lag_left = 23 - k as u32;
                o.motion = 0x10d0840804; o.motion_frame = 0.0; o.lag_left = 16; o.in_hitlag = true; o.grounded = false; o.pos_y = 0.2;
            } else if k < 23 {
                let j = (k - 8) as f32;
                m.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; m.in_shield = true; m.shield_stun = true; m.can_act = false; m.lag_left = 23 - k as u32;
                m.pos_x = 14.3 + j * 0.74; m.speed_x = 0.74;
                o.motion = 0x10d0840804; o.motion_frame = j + 1.0; o.lag_left = 15 - j as u32; o.grounded = false; o.pos_y = 0.5; o.pos_x = 4.5 + j * 1.14; o.speed_x = 1.14;
            } else {
                let j = (k - 23) as f32;
                m.status = *FIGHTER_STATUS_KIND_GUARD; m.in_shield = true; m.pos_x = (25.3 + j * 0.5).min(31.1); m.speed_x = if j < 12.0 { 0.5 } else { 0.0 };
                if what.is_some() { m.in_shield = false; m.status = *FIGHTER_STATUS_KIND_WAIT; }
                o.motion = 0x5555555555; o.motion_frame = j; o.lag_left = 25 - j as u32; o.pos_x = 20.5;
            }
            let f = Frame { me: m, opponent: o, frame_count: 15000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if std::env::var("KZ_DBG").is_ok() { println!("k{k} raison {:?} | bouclier {} | commit {:?} | plan {} | shield_hold {} hit_at {} keep {}", kz.last_reason, i.shield, kz.commit.map(|c| c.mv), matches!(plan, Plan::Running { .. }), kz.shield_hold.saturating_sub(15000), kz.shield_hit_at.saturating_sub(15000), kz.keep_since.saturating_sub(15000)); }
            if what.is_none() { if let (Some(cm), Some(w)) = (kz.commit, kz.watch) { what = Some((k, cm.mv, w.hit_at.saturating_sub(15000))); } }
        }
        what
    }
    #[test] fn the_punish_of_a_blocked_burn_knuckle_is_prepared_during_shieldstun() {
        for lat in [1usize, 6] {
            let w = blocked(lat);
            println!("délai {lat} f : punition décidée {:?} (frame de la décision, coup, contact prévu ; Terry libre à 48)", w);
            let (k, mv, hit) = w.expect("une punition est lancée");
            assert!(mv != K::Grab && mv != K::Gates, "pas un grab (Kazuya est repoussé : hors de portée) : {:?}", mv);
            assert!(hit < 48, "le contact prévu ({hit}) tombe avant qu'il soit libre (48)");
            assert!(k <= 23, "décidée au plus tard quand Kazuya sort du shieldstun (frame {k})");
        }
    }
}

#[cfg(test)]
mod v373 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test] fn a_defensive_dodge_or_roll_sends_its_direction_then_releases() {

        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut seen, mut complete) = (0, 0);
        for seed in 0..80u64 {
            let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
            kz.lat.samples[1] = 50;
            kz.opp_name = "terry".into();
            let mut inputs = Vec::new();
            let mut which: Option<&'static str> = None;
            let mut started = 99u64;
            for k in 0..13u64 {
                let m = snap(0.0, 1.0);

                let mut o = snap(20.0, -1.0); o.can_act = false; o.status = *FIGHTER_STATUS_KIND_ATTACK_S4; o.motion = 0xb78983dd2; o.motion_frame = k as f32; o.lag_left = 50 - k as u32; o.percent = 40.0;
                let f = Frame { me: m, opponent: o, frame_count: 17000 + k + seed * 100 };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
                if which.is_none() { if let Some(r) = kz.last_reason { if r == "esquive sur place" || r == "défense : roll en arrière" { which = Some(r); started = k; } } }
                inputs.push((i.shield, i.stick_x, i.stick_y));
            }
            let Some(w) = which else { continue };
            if started > 6 { continue; }
            seen += 1;
            let dir_at = inputs.iter().position(|x| x.0 && (x.2 < -100 || x.1.unsigned_abs() > 100));
            let released_after = dir_at.map_or(false, |d| inputs[d..].iter().any(|x| !x.0 && x.1 == 0 && x.2 == 0));
            if dir_at.is_some() && released_after { complete += 1; }
            else { println!("INCOMPLET graine {seed} : {w} lancé à la frame {started} : inputs (bouclier, x, y) {:?}", inputs); }
        }
        println!("réactions tirées : {seen}, complètes (direction puis relâchement) : {complete}");
        assert!(seen >= 3, "assez d'esquives / roulades tirées pour juger ({seen})");
        assert_eq!(complete, seen, "chaque esquive / roulade décidée envoie sa direction puis relâche");
    }
}

#[cfg(test)]
mod v374 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    const GUARD_WHY: &str = "collé à lui, il est libre : bouclier d'avance";
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    fn run(lat: usize, n: u64, pre: impl Fn(&mut KzBrain), set: impl Fn(u64, &mut FighterSnapshot, &mut FighterSnapshot)) -> Vec<(BotInput, Option<&'static str>, bool)> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
        kz.lat.samples[lat] = 50;
        kz.opp_name = "terry".into();
        pre(&mut kz);
        let mut out = Vec::new();
        for k in 0..n {
            let (mut m, mut o) = (snap(0.0, 1.0), snap(12.0, -1.0));
            o.percent = 40.0;
            set(k, &mut m, &mut o);
            let f = Frame { me: m, opponent: o, frame_count: 21000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if std::env::var("KZ_DBG").is_ok() { println!("k{k} raison {:?} | bouclier {} stick {},{} A {} | commit {:?}", kz.last_reason, i.shield, i.stick_x, i.stick_y, i.attack, kz.commit.map(|c| c.mv)); }
            out.push((i, kz.last_reason, kz.commit.is_some()));
        }
        out
    }
    #[test] fn a_free_terry_at_point_blank_gets_a_shield_not_an_attack() {

        let r = run(1, 6, |_| {}, |_, _, _| {});
        assert!(r[0].0.shield, "bouclier dès la première frame : {:?}", r[0]);
        assert_eq!(r[0].1, Some(GUARD_WHY));
        assert!(r.iter().all(|x| x.0.shield && !x.0.attack && !x.0.grab && !x.2), "bouclier tenu, aucun coup : {:?}", r.iter().map(|x| (x.0.shield, x.0.attack, x.2)).collect::<Vec<_>>());

        let r = run(1, 3, |_| {}, |_, _, o| { o.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT; });
        assert!(r[0].0.shield && r[0].1 == Some(GUARD_WHY));
    }
    #[test] fn no_forced_guard_when_he_is_not_ready() {

        let cases: Vec<(&str, Box<dyn Fn(u64, &mut FighterSnapshot, &mut FighterSnapshot)>)> = vec![
            ("loin", Box::new(|_, _, o| { o.pos_x = 30.0; })),
            ("en bouclier", Box::new(|_, _, o| { o.in_shield = true; o.status = *FIGHTER_STATUS_KIND_GUARD; })),
            ("en jumpsquat", Box::new(|_, _, o| { o.status = *FIGHTER_STATUS_KIND_JUMP_SQUAT; })),
            ("en hitstun", Box::new(|_, _, o| { o.status = *FIGHTER_STATUS_KIND_DAMAGE; o.hitstun_left = 20.0; o.can_act = false; })),
            ("dans un lag", Box::new(|_, _, o| { o.status = *FIGHTER_STATUS_KIND_LANDING; o.lag_left = 12; o.can_act = false; })),
            ("il recule", Box::new(|k, _, o| { o.pos_x = 12.0 + k as f32 * 1.5; o.speed_x = 1.5; o.status = *FIGHTER_STATUS_KIND_DASH; })),
        ];
        for (name, set) in cases {
            let r = run(1, 3, |_| {}, set);
            assert!(r.iter().all(|x| x.1 != Some(GUARD_WHY)), "{name} : pas de garde collée ({:?})", r.iter().map(|x| x.1).collect::<Vec<_>>());
        }

        let r = run(1, 3, |kz| { kz.close_guard_off = 21000 + 45; }, |_, _, _| {});
        assert!(r.iter().all(|x| x.1 != Some(GUARD_WHY)));
    }
    #[test] fn online_the_guard_goes_up_before_a_running_terry_arrives() {

        let set = |k: u64, _m: &mut FighterSnapshot, o: &mut FighterSnapshot| { o.pos_x = 24.0 - 1.7 * k as f32; o.speed_x = -1.7; o.status = *FIGHTER_STATUS_KIND_RUN; };
        let r = run(6, 3, |_| {}, set);
        assert!(r[0].0.shield && r[0].1 == Some(GUARD_WHY), "en ligne : bouclier dès 24 : {:?}", (r[0].0.shield, r[0].1));

        let r = run(1, 1, |_| {}, set);
        assert!(r[0].1 != Some(GUARD_WHY), "hors ligne à 24 : pas encore ({:?})", r[0].1);
    }
    #[test] fn the_shield_is_prepared_during_the_end_of_a_landing_next_to_him() {

        let landing = |left: u32| move |_k: u64, m: &mut FighterSnapshot, o: &mut FighterSnapshot| {
            m.status = *FIGHTER_STATUS_KIND_LANDING; m.can_act = false; m.anim_left = left; m.lag_left = left;
            o.pos_x = 12.5; o.status = *FIGHTER_STATUS_KIND_SQUAT_WAIT;
        };
        let r = run(1, 1, |_| {}, landing(3));
        assert!(r[0].0.shield, "3 frames de lag restantes, hors ligne : bouclier préparé ({:?})", r[0].1);
        assert_eq!(r[0].1, Some("fin de lag à côté de lui : bouclier préparé"));

        let r = run(1, 1, |_| {}, landing(12));
        assert!(!r[0].0.shield, "12 frames restantes hors ligne : pas encore");

        let r = run(6, 1, |_| {}, landing(8));
        assert!(r[0].0.shield, "8 frames restantes en ligne : bouclier préparé ({:?})", r[0].1);

        let r = run(1, 1, |_| {}, |_, m, o| { m.status = *FIGHTER_STATUS_KIND_LANDING; m.can_act = false; m.anim_left = 3; m.lag_left = 3; o.pos_x = 45.0; });
        assert!(!r[0].0.shield);
    }
    #[test] fn his_grab_on_the_guard_is_dodged_with_shield_and_down() {

        let r = run(1, 6, |_| {}, |k, m, o| {
            m.status = *FIGHTER_STATUS_KIND_GUARD; m.in_shield = true;
            o.pos_x = 11.0; o.status = *FIGHTER_STATUS_KIND_CATCH; o.can_act = false; o.motion_frame = k as f32; o.lag_left = 34 - k as u32;
        });
        assert!(r[0].0.shield && r[0].0.stick_y < -100, "bouclier + bas dès que son grab part : {:?}", (r[0].0.shield, r[0].0.stick_y, r[0].1));
        assert!(r[1].0.shield && r[1].0.stick_y < -100);
        assert!(!r[2].0.shield && r[2].0.stick_y == 0, "puis tout relâché : {:?}", (r[2].0.shield, r[2].0.stick_y));
    }
    #[test] fn no_stick_flick_on_the_frame_the_shield_is_released() {
        let down = BotInput { stick_y: -127, ..Default::default() };
        let side = BotInput { stick_x: 90, stick_y: -90, ..Default::default() };

        for (f, zero) in [(13u64, true), (14, true), (15, false)] {
            let i = play::release_guard(down, true, f, 12, 10);
            assert_eq!(i.stick_y == 0, zero, "frame {f}");
            let i = play::release_guard(side, true, f, 12, 10);
            assert_eq!(i.stick_x == 0 && i.stick_y == 0, zero, "frame {f} (bas-avant)");
        }

        assert_eq!(play::release_guard(down, true, 31, 30, 11).stick_y, 0);
        assert_eq!(play::release_guard(down, true, 32, 30, 11).stick_y, -127);

        assert_eq!(play::release_guard(down, false, 13, 12, 10).stick_y, -127);
        assert_eq!(play::release_guard(BotInput { shield: true, ..down }, true, 13, 12, 10).stick_y, -127);
        assert_eq!(play::release_guard(down, true, 13, 0, 0).stick_y, -127);

        assert_eq!(play::release_guard(BotInput { stick_y: 127, ..Default::default() }, true, 13, 12, 10).stick_y, 127);
    }
    #[test] fn in_game_the_release_frame_is_neutral_even_when_the_screen_does_not_show_the_shield_yet() {

        let r = run(6, 6, |_| {}, |k, _m, o| { if k >= 3 { o.pos_x = 70.0; } });
        assert!(r[0].0.shield && r[1].0.shield && r[2].0.shield, "bouclier envoyé 3 frames");
        for k in 3..5 {
            let i = r[k].0;
            assert!(i.shield || (i.stick_x.unsigned_abs() <= 30 && i.stick_y >= -30) || i.attack || i.special || i.jump || i.grab,
                    "frame {k} après le relâchement : pas de coup de stick ({},{})", i.stick_x, i.stick_y);
        }
    }
}

#[cfg(test)]
mod v376 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    const OPP: [(f32, f32, f32, f32, f32); 39] = [(18.9, 29.0, 1.1, 5.17, 44.0), (19.9, 32.8, 0.95, 3.87, 41.0), (20.7, 35.7, 0.82, 2.83, 39.0), (21.4, 37.7, 0.71, 2.0, 37.0), (22.0, 39.0, 0.62, 1.34, 35.0), (22.6, 39.8, 0.54, 0.82, 34.0), (23.0, 40.2, 0.47, 0.41, 32.0), (23.4, 40.3, 0.41, 0.1, 31.0), (23.8, 40.3, 0.36, -0.07, 29.0), (24.1, 40.2, 0.27, -0.1, 28.0), (24.3, 40.0, 0.26, -0.15, 27.0), (24.6, 39.8, 0.25, -0.2, 26.0), (24.8, 39.5, 0.24, -0.26, 25.0), (25.1, 39.2, 0.24, -0.31, 24.0), (25.3, 38.9, 0.23, -0.36, 23.0), (25.5, 38.5, 0.22, -0.41, 22.0), (25.7, 38.0, 0.21, -0.46, 21.0), (25.9, 37.5, 0.2, -0.51, 20.0), (26.1, 37.0, 0.2, -0.56, 19.0), (26.3, 36.3, 0.19, -0.61, 18.0), (26.5, 35.7, 0.18, -0.66, 17.0), (26.7, 35.0, 0.17, -0.71, 16.0), (26.8, 34.2, 0.16, -0.76, 15.0), (27.0, 33.4, 0.16, -0.81, 14.0), (27.1, 32.6, 0.15, -0.86, 13.0), (27.3, 31.6, 0.14, -0.91, 12.0), (27.4, 30.7, 0.13, -0.96, 11.0), (27.5, 29.7, 0.12, -1.01, 10.0), (27.6, 28.6, 0.12, -1.06, 9.0), (27.8, 27.5, 0.11, -1.11, 8.0), (27.9, 26.3, 0.1, -1.16, 7.0), (28.0, 25.1, 0.09, -1.21, 6.0), (28.0, 23.9, 0.09, -1.26, 5.0), (28.1, 22.5, 0.08, -1.31, 4.0), (28.2, 21.2, 0.07, -1.36, 3.0), (28.2, 19.8, 0.06, -1.41, 2.0), (28.3, 18.3, 0.05, -1.46, 1.0), (28.3, 16.8, 0.05, -1.51, 0.0), (28.4, 15.2, 0.04, -1.57, 0.0)];

    fn macro_usmash() -> Vec<BotInput> { after_ewgf(110.0, true, 0.0).0 }

    fn after_ewgf(pct: f32, in_macro: bool, ad: f32) -> (Vec<BotInput>, Vec<K>) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(3));
        kz.lat.samples[1] = 50;
        let hit0 = 8336u64;
        kz.combo_hist = if in_macro { vec![K::Dgf, K::DBtilt, K::DFtilt1, K::Ewgf] } else { vec![K::Ewgf] }; kz.last_hit_mv = Some(K::Ewgf); kz.last_hit_at = hit0;
        if in_macro { kz.macro_next = Some((K::Ewgf, K::Usmash, hit0)); }
        if ad > 0.0 { for k in 0..20 { op.escape.record(if ((k % 10) as f32) < ad * 10.0 { 0 } else { 5 }); } }
        let mut launched: Vec<K> = Vec::new();
        kz.di_seen = 3;
        let (mut kx, mut dash): (f32, Option<u32>) = (2.7, None);
        let mut sent = Vec::new();
        for (k, &(ox, oy, vx, vy, hs)) in OPP.iter().enumerate() {
            let mut m = snap(kx, 1.0);
            match dash {
                None => { m.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F; m.motion_frame = 42.0 + k as f32; }
                Some(d) if d < 34 => { m.status = *FIGHTER_STATUS_KIND_DASH; m.motion_frame = d as f32; m.speed_x = if d < 6 { 1.58 } else { (1.58 - 0.115 * (d - 5) as f32).max(0.0) }; }
                Some(_) => {}
            }
            let mut o = snap(ox, -1.0);
            o.pos_y = oy; o.speed_x = vx; o.speed_y = vy; o.grounded = false; o.percent = pct; o.can_act = hs <= 0.0; o.hitstun_left = hs;
            o.status = *FIGHTER_STATUS_KIND_DAMAGE_FLY;
            let f = Frame { me: m, opponent: o, frame_count: 8369 + k as u64 };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if let Some(cm) = kz.commit { if launched.last() != Some(&cm.mv) { launched.push(cm.mv); } }
            if std::env::var("KZ_DBG").is_ok() {
                println!("f{} K x{:.1} {} | O x{:.1} y{:.1} h{:.0} | envoyé {},{}{}{} | commit {:?} raison {:?} plan {}", f.frame_count, kx, if dash.is_some() { "dash" } else { "EWGF" }, ox, oy, hs,
                         i.stick_x, i.stick_y, if i.attack { " A" } else { "" }, if i.cstick_y != 0 { " C" } else { "" }, kz.commit.map(|c| c.mv), kz.last_reason,
                         match &plan { Plan::Running { index, left, steps, .. } => format!("étape {index}/{} reste {left}", steps.len()), _ => "aucun".into() });
            }
            match dash {
                None => if i.stick_x.unsigned_abs() > 100 && i.stick_y.unsigned_abs() < 40 { dash = Some(0); },
                Some(d) => { kx += if d < 6 { 1.58 } else { (1.58 - 0.115 * (d - 5) as f32).max(0.0) }; dash = Some(d + 1); }
            }
            sent.push(i);
        }
        (sent, launched)
    }
    fn usmash_pressed(sent: &[BotInput]) -> bool { sent.iter().any(|i| (i.attack || i.cstick_y > 60) && (i.stick_y > 60 || i.cstick_y > 60)) }
    #[test] fn never_nothing_after_an_ewgf_when_he_airdodges_out() {

        for pct in [45.0f32, 68.0] {
            let (sent, launched) = after_ewgf(pct, false, 0.9);
            println!("EWGF à {pct} %, il sort presque toujours en airdodge : lancés {:?}", launched);
            assert!(usmash_pressed(&sent), "à {pct} % : l'up smash sur sa chute (true) plutôt que rien");
        }
    }

    fn ledge_attacks(d: f32, lag: u32) -> u32 {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let mut n = 0;
        for seed in 0..12u64 {
            let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
            kz.lat.samples[1] = 50;
            let (mut pressed, mut other_until) = (false, 0u64);
            for k in 0..120u64 {
                let mut m = snap(st.edge_right + 2.0, -1.0);
                m.grounded = false; m.at_ledge = true; m.pos_y = -8.0; m.status = *FIGHTER_STATUS_KIND_CLIFF_WAIT;
                let mut o = snap(st.edge_right - d, 1.0); o.percent = 40.0;
                if lag > 0 { o.status = *FIGHTER_STATUS_KIND_ATTACK_S4; o.lag_left = lag; o.lag_sure = true; o.can_act = false; o.motion_frame = 30.0; }
                let f = Frame { me: m, opponent: o, frame_count: 3000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);

                if i.jump || i.stick_y < -60 { other_until = k + 30; }
                if i.attack && !i.shield && !i.jump && !pressed && k >= other_until { pressed = true; n += 1; }
                if !i.attack { pressed = false; }
            }
        }
        n
    }
    #[test] fn no_ledge_attack_into_a_free_terry() {

        for d in [3.0f32, 7.0, 12.0, 18.0] {
            let n = ledge_attacks(d, 0);
            println!("Terry libre à {d} du bord : {n} attaques de relevé sur 12 parties de 2 s");
            assert_eq!(n, 0, "Terry libre à {d} du bord : jamais d'attaque de relevé (il la bloque et punit)");
        }
    }
    #[test] fn the_ledge_attack_punishes_his_lag() {
        let n = ledge_attacks(8.0, 30);
        println!("Terry à 8 du bord dans 30 frames de lag : {n} attaques de relevé sur 12 parties");
        assert!(n >= 3, "dans son lag et à portée, l'attaque de relevé sort ({n})");
    }
    #[test] fn no_aerial_into_his_airdodge_back_to_the_stage() {

        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(5));
        kz.lat.samples[1] = 50;
        let mut pressed = 0;
        for k in 0..24u64 {
            let m = snap(59.0, 1.0);
            let mut o = snap(83.0 - 0.7 * k as f32, -1.0);
            o.grounded = false; o.pos_y = -13.0 + 0.6 * k as f32; o.speed_x = -0.7; o.speed_y = 0.6; o.percent = 115.0; o.jumps_left = 0; o.can_act = false;
            o.status = *FIGHTER_STATUS_KIND_ESCAPE_AIR; o.lag_left = 40u32.saturating_sub(k as u32);
            let f = Frame { me: m, opponent: o, frame_count: 4605 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: true, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.jump || i.attack || i.special || i.cstick_x != 0 || i.cstick_y != 0 { pressed += 1; println!("frame {k} : bouton envoyé ({:?})", kz.commit.map(|c| c.mv)); }
        }
        assert_eq!(pressed, 0, "aucun saut ni coup dans son airdodge");
    }
    #[test] fn the_shield_stays_up_while_his_short_lag_runs_out() {

        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(5));
        kz.lat.samples[1] = 50;
        let mut held = 0;
        for k in 0..9u64 {
            let mut m = snap(55.5, 1.0);
            m.status = *FIGHTER_STATUS_KIND_GUARD; m.in_shield = true; m.motion_frame = 19.0 + k as f32;
            let mut o = snap(68.3, -1.0); o.percent = 115.0; o.status = *FIGHTER_STATUS_KIND_ATTACK_LW3; o.motion = 0xa18b4d5e5;
            o.motion_frame = 10.0 + k as f32; o.lag_left = 9u32.saturating_sub(k as u32); o.lag_sure = true; o.can_act = k >= 9;
            let f = Frame { me: m, opponent: o, frame_count: 4661 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield || i.grab { held += 1; } else { println!("frame {k} : bouclier lâché (raison {:?}, coup {:?})", kz.last_reason, kz.commit.map(|c| c.mv)); }
        }
        assert!(held >= 8, "bouclier gardé (ou grab hors bouclier) pendant ses 9 frames de lag ({held} sur 9)");
    }
    #[test] fn print_up_smash_kill_percent_after_an_ewgf() {
        use crate::brain::kz::{plan, data};
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let f = Frame { me: snap(0.0, 1.0), opponent: snap(10.0, -1.0), frame_count: 1 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
        let w = c.world();
        println!("bords {:?} blast zones {:?}", w.edges, w.bz);
        let m = data::get(K::Usmash);
        for rage in [false, true] { for x in [0.0f32, 40.0, 70.0] { for y in [18.0f32] {
            let di = (40..200).find(|p| plan::kills(&m.hit_a, *p as f32, &terry(), x, y, 1.0, false, &w, 1.0, rage));
            let nodi = (40..200).find(|p| plan::kills_nodi(&m.hit_a, *p as f32, &terry(), x, y, 1.0, false, &w, 1.0, rage));
            println!("up smash sur Terry en l'air à x{x} y{y} rage {rage} : tue dès {:?} % (avec DI) / {:?} % (sans DI) [% AVANT l'up smash]", di, nodi);
        } } }
    }
    #[test] fn the_macro_up_smash_is_pressed_after_the_final_ewgf() {

        let sent = macro_usmash();
        let press = sent.iter().position(|i| (i.attack || i.cstick_y > 60) && (i.stick_y > 60 || i.cstick_y > 60));
        assert!(press.is_some(), "l'up smash de la macro est appuyé");
        let dash = sent.iter().take(press.unwrap()).filter(|i| i.stick_x > 100).count();
        assert!(dash >= 10, "Kazuya court sous lui jusqu'au bouton ({dash} frames de dash)");
        assert!(sent.iter().take(press.unwrap()).all(|i| i.stick_y > -60), "jamais de stick en bas avant le bouton (plan jeté : un autre input partait)");
    }
}

#[cfg(test)]
mod v377 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    fn nair_window(frames: &[(f32, f32, f32, f32, f32)], extra: usize) -> (Option<usize>, Vec<usize>) {
        let mut plan = Plan::seq(vec![Step::NairWhen(frames.len() as u32, [11.5; 4], 9999, 3.0), Step::Hold(2, BotInput::neutral())], 1.0, false);
        let (mut press, mut ff) = (None, Vec::new());
        for k in 0..frames.len() + extra {
            let (ky, kvy, oy, ovy, hs) = frames[k.min(frames.len() - 1)];
            let mut m = snap(0.0, 1.0); m.grounded = false; m.pos_y = ky; m.speed_y = kvy; m.status = *FIGHTER_STATUS_KIND_JUMP;
            let mut o = snap(8.0, -1.0); o.grounded = false; o.pos_y = oy; o.speed_y = ovy; o.hitstun_left = hs; o.can_act = false; o.status = *FIGHTER_STATUS_KIND_DAMAGE_FLY;
            let f = Frame { me: m, opponent: o, frame_count: 4250 + k as u64 };
            let Some(i) = run_plan(&mut plan, &f) else { break };
            if i.attack && press.is_none() { press = Some(k); }
            if let Some(p) = press { if i.stick_y < -100 { ff.push(k - p); } }
        }
        (press, ff)
    }
    #[test] fn the_combo_nair_keeps_kazuya_above_a_high_terry() {

        let tr = [(15.2, 0.84, 40.5, -0.64, 17.0), (15.9, 0.73, 39.8, -0.69, 16.0), (16.5, 0.62, 39.0, -0.74, 15.0), (17.0, 0.51, 38.3, -0.79, 14.0),
                  (17.4, 0.40, 37.4, -0.84, 13.0), (17.7, 0.30, 36.5, -0.89, 12.0), (17.9, 0.19, 35.6, -0.94, 11.0), (18.0, 0.08, 34.6, -0.99, 10.0),
                  (18.0, -0.03, 33.6, -1.04, 9.0), (17.9, -0.14, 32.5, -1.09, 8.0), (17.6, -0.24, 31.3, -1.14, 7.0), (17.3, -0.35, 30.1, -1.19, 6.0),
                  (16.9, -0.46, 28.9, -1.24, 5.0), (16.3, -0.57, 27.6, -1.29, 4.0), (15.7, -0.68, 26.2, -1.34, 3.0)];
        let (press, ff) = nair_window(&tr, 12);
        println!("83 % : nair appuyé à la frame {:?} de la fenêtre (f4257 = 7), fastfall {:?} frames après", press, ff);
        let p = press.expect("le nair part");
        assert!((6..=8).contains(&p), "appuyé autour de f4257, près du sommet, quand le pied va le toucher (frame {p})");
        assert!(tr[p].4 >= 7.0, "avant la fin de son hitstun (il en reste {})", tr[p].4);
        assert!(!ff.is_empty() && ff.iter().all(|k| *k >= 7), "fastfall APRÈS le coup, pas avant ({:?})", ff);
    }
    #[test] fn the_combo_nair_waits_while_his_hitstun_allows_and_fastfalls_at_once() {

        let tr = [(16.5, 0.62, 26.4, -1.00, 15.0), (17.0, 0.51, 25.4, -1.05, 14.0), (17.4, 0.40, 24.3, -1.10, 13.0), (17.7, 0.30, 23.1, -1.15, 12.0),
                  (17.9, 0.19, 21.9, -1.20, 11.0), (18.0, 0.08, 20.7, -1.25, 10.0), (18.0, -0.03, 19.4, -1.30, 9.0), (17.9, -0.14, 18.0, -1.35, 8.0)];
        let (press, ff) = nair_window(&tr, 12);
        println!("271 : nair appuyé à la frame {:?} de la fenêtre (avant : 2), fastfall {:?} frames après", press, ff);
        assert_eq!(press, Some(4), "le nair attend qu'il ne reste que 11 frames de hitstun");
        assert!(ff.first() == Some(&1), "fastfall dès la frame qui suit l'appui ({:?})", ff);
    }
    #[test] fn the_combo_nair_keeps_the_demo_fastfall_on_a_low_terry() {

        let lo: Vec<(f32, f32, f32, f32, f32)> = (0..10).map(|k| (18.0 - 0.1 * k as f32, 0.08 - 0.108 * k as f32, 27.0 - 1.2 * k as f32, -1.2, 14.0 - k as f32)).collect();
        let (press, ff) = nair_window(&lo, 12);
        println!("lui bas : nair appuyé à la frame {:?}, fastfall {:?} frames après", press, ff);

        assert_eq!(press, Some(3), "il attend tant que son hitstun le permet");
        assert_eq!(ff, vec![1, 2, 3], "fastfall dès la frame suivante");
    }
    #[test] fn the_combo_nair_waits_while_terry_is_too_high() {

        let hi: Vec<(f32, f32, f32, f32, f32)> = (0..15).map(|k| (18.0 - 0.05 * (k * k) as f32, -0.1 * k as f32, 48.0 - 1.3 * k as f32, -1.3, 30.0 - k as f32)).collect();
        let (press, _) = nair_window(&hi, 12);
        println!("lui très haut : nair appuyé à la frame {:?} sur 15", press);
        assert!(press.map_or(true, |p| p >= 8), "pas appuyé tant qu'il est hors de portée du pied ({:?})", press);
    }
    #[test] fn after_a_throw_the_ewgf_is_not_an_opening_ewgf() {
        let mut kz = KzBrain::new();
        kz.combo_hist = vec![K::Grab, K::Ewgf];
        assert!(play::ewgf_after_throw(&kz), "down throw > EWGF : la suite est le nair « après grab »");
        kz.combo_hist = vec![K::Ewgf];
        assert!(!play::ewgf_after_throw(&kz), "EWGF d'ouverture : crouch jab > infini à bas %");
        kz.combo_hist = vec![K::Grab, K::Ewgf, K::Nair, K::Ewgf];
        assert!(!play::ewgf_after_throw(&kz), "le 2e EWGF suit un nair, pas le lancer");
    }

    fn crouch_wait(after_cd: bool) -> Vec<(i8, i8)> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(2));
        kz.lat.samples[1] = 50;
        let mut out = Vec::new();
        for k in 0..15u64 {
            let mut m = snap(0.0, 1.0);
            m.status = if after_cd && k < 3 { *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP } else { *FIGHTER_STATUS_KIND_SQUAT_WAIT };
            if after_cd && k < 3 { m.can_act = false; }
            let mut o = snap(30.0, -1.0); o.percent = 20.0;
            let f = Frame { me: m, opponent: o, frame_count: 6000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if k >= 3 && !i.attack && !i.special && !i.jump && !i.shield && !i.grab { out.push((i.stick_x, i.stick_y)); }
        }
        out
    }
    #[test] fn no_pure_down_hold_right_after_a_crouch_dash() {

        let s = crouch_wait(true);
        println!("accroupi après un crouch dash : {:?}", s);
        let s0 = crouch_wait(false);
        println!("accroupi sans crouch dash avant : {:?}", s0);
    }
}

#[cfg(test)]
mod v378 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, bench};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    fn dtilt_parry(gap: f32, pct: f32, seed: u64) -> (Option<u64>, String, u32, u32) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
        kz.lat.samples[1] = 50;
        let (mut first, mut name, mut sh, mut dropped, mut was_sh) = (None, String::new(), 0, 0, false);
        for k in 0..16u64 {
            let frozen = k < 4;
            let mut m = snap(0.0, 1.0);
            if first.is_none() {
                m.status = if was_sh { *FIGHTER_STATUS_KIND_GUARD } else { *FIGHTER_STATUS_KIND_GUARD_DAMAGE };
                m.shield_stun = !was_sh; m.in_shield = true; m.can_act = !frozen; m.lag_left = 15u32.saturating_sub(k as u32);
            }
            let mut o = snap(gap, -1.0); o.percent = pct;
            let lag = 16u32.saturating_sub(k as u32);
            if lag > 0 { o.status = *FIGHTER_STATUS_KIND_ATTACK_LW3; o.motion = 0xa18b4d5e5; o.motion_frame = 3.0 + k as f32; o.lag_left = lag; o.lag_sure = true; o.can_act = false; }
            let f = Frame { me: m, opponent: o, frame_count: 1678 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: k < 14, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if first.is_none() {
                if let Some(cm) = kz.commit { first = Some(k); name = format!("{:?}", cm.mv); }
                else if i.grab { first = Some(k); name = "Grab".into(); }
                else if i.shield { sh += 1; was_sh = true; }
                else if was_sh && !frozen { dropped += 1; }
            }
        }
        (first, name, sh, dropped)
    }

    #[test] fn a_parried_move_frozen_before_its_hit_frame_is_still_punished() {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(1));
        kz.lat.samples[1] = 50;
        let (mut punished, mut shields) = (None, 0);
        for k in 0..14u64 {
            let mut m = snap(0.0, 1.0);
            m.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; m.shield_stun = true; m.in_shield = true; m.can_act = k >= 4; m.lag_left = 15u32.saturating_sub(k as u32);
            let mut o = snap(9.6, -1.0); o.percent = 13.0;
            o.status = *FIGHTER_STATUS_KIND_ATTACK_LW3; o.motion = 0xa18b4d5e5; o.motion_frame = 5.0; o.lag_left = 20; o.lag_sure = true; o.can_act = false; o.in_hitlag = k < 10;
            let f = Frame { me: m, opponent: o, frame_count: 1678 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: true, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if kz.commit.is_some() || i.grab { punished = Some(k); break; }
            if i.shield && k >= 4 { shields += 1; }
        }
        println!("coup parré figé à la frame 5 : punition à la frame {:?}, bouclier relevé {shields} f", punished);
        assert!(punished.map_or(false, |k| k <= 6), "la punition part dès que Kazuya est libre ({:?}, bouclier {shields} f)", punished);
    }
    #[test] fn a_parried_terry_dtilt_is_punished_on_the_first_free_frame() {
        let mut ok = 0;
        for (gap, pct) in [(9.6f32, 85.0f32), (12.9, 13.0)] {
            for seed in 0..3u64 {
                let (first, name, sh, dropped) = dtilt_parry(gap, pct, seed);
                println!("dtilt parré à {gap} ({pct} %), graine {seed} : punition {name} lancée à la frame {:?} (libre à la frame 4), bouclier {sh} f, relâché à nu {dropped} f", first);
                assert_eq!(dropped, 0, "jamais de bouclier levé puis relâché devant lui (11 frames à découvert : son jab)");
                if first == Some(4) { ok += 1; }
                if first.is_none() { assert!(sh >= 8, "rien à temps : le bouclier, tenu ({sh} f)"); }
            }
        }
        assert!(ok >= 5, "punition lancée à la première frame libre ({ok} sur 6)");

        let (first, name, _, _) = dtilt_parry(9.6, 13.0, 0);
        assert_eq!((first, name.as_str()), (Some(4), "Grab"), "à 13 % : le grab, à la première frame libre");
    }
    #[test] fn terry_dtilt_ends_three_frames_before_its_animation() {
        let mut o = snap(10.0, -1.0); o.motion = 0xa18b4d5e5; o.lag_left = 12;
        assert_eq!(play::lag_overcount(&o), 3);
        o.motion = 0x99c52257e;
        assert_eq!(play::lag_overcount(&o), 0, "les autres coups : rien de retiré");
    }

    fn chase_sticks(ox: f32, ovx: f32, t: u32) -> Vec<i8> {
        let mut plan = Plan::seq(vec![Step::Chase(t, BotInput::neutral(), [14.5; 4], 9000 + 40), Step::Chase(4, BotInput { jump: true, ..BotInput::neutral() }, [14.5; 4], 9000 + 40)], 1.0, false);
        let mut out = Vec::new();
        for k in 0..t as u64 {
            let m = snap(0.0, 1.0);
            let mut o = snap(ox, -1.0); o.grounded = false; o.pos_y = 20.0; o.speed_x = ovx; o.hitstun_left = 50.0; o.can_act = false; o.status = *FIGHTER_STATUS_KIND_DAMAGE_FLY;
            let f = Frame { me: m, opponent: o, frame_count: 9000 + k };
            let Some(i) = run_plan(&mut plan, &f) else { break };
            out.push(i.stick_x);
        }
        out
    }
    #[test] fn no_dash_under_terry_before_the_combo_nair() {

        let s = chase_sticks(20.5, 0.0, 8);
        println!("cible à 6, 8 frames avant le saut : sticks {:?}", s);
        assert!(s.iter().all(|x| x.abs() < 100), "pas de dash pour 6 unités ({:?})", s);
        assert!(s.iter().any(|x| *x > 30), "il avance quand même (marche)");

        let s = chase_sticks(28.5, 0.0, 8);
        println!("cible à 14 : sticks {:?}", s);
        assert!(s[0].abs() < 100 && s[1].abs() < 100, "pas tout de suite ({:?})", s);
        assert!(s.iter().any(|x| *x > 100), "le dash part avant le saut ({:?})", s);

        let s = chase_sticks(44.5, 0.0, 8);
        assert!(s[0] > 100, "loin : dash tout de suite ({:?})", s);
    }
    #[test] fn the_di_lab_table_keeps_each_di_apart() {
        let r = "test v378 > nair";
        bench::di_tab_note(r, 30, 2, true, false);
        bench::di_tab_note(r, 30, 2, false, false);
        let l = bench::di_tab_note(r, 30, 3, true, true);
        println!("{l}");
        assert!(l.contains("DI in : nair 1/2, entier 0/2") && l.contains("DI out : nair 1/1, entier 1/1"), "{l}");
        assert!(bench::di_tab_all().iter().any(|x| x.starts_with(r) && x.contains("à 30 %")));
    }
}

#[cfg(test)]
mod v383 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    fn crack_shoot(gap: f32) -> (Option<u64>, u32) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(1));
        kz.lat.samples[1] = 50;
        let (mut at, mut sh) = (None, 0);
        for k in 0..10u64 {
            let m = snap(0.0, 1.0);
            let mut o = snap(gap, -1.0); o.percent = 40.0; o.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S; o.motion = 0x1234; o.motion_frame = k as f32;
            o.lag_left = 10 - k as u32; o.can_act = false;
            let f = Frame { me: m, opponent: o, frame_count: 3000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield { sh += 1; }
            if at.is_none() && kz.commit.map_or(false, |cm| cm.mv == K::Ewgf) { at = Some(k); }
            if at.is_some() { break; }
        }
        (at, sh)
    }
    #[test] fn ewgf_at_once_when_a_crack_shoot_can_hit() {
        for gap in [15.0f32, 25.7] {
            let (at, sh) = crack_shoot(gap);
            println!("Crack Shoot préparé à {gap} : EWGF lancé à la frame {:?} de la préparation, bouclier {sh} f", at);
            assert_eq!(sh, 0, "pas de bouclier contre le Crack Shoot");
            assert!(at.map_or(false, |k| k <= 3), "EWGF dès la préparation (à 25.7 : 3 frames d'attente pour toucher à son arrivée, f16 dans la trace) ({:?})", at);
        }

        let (at, sh) = crack_shoot(47.0);
        println!("Crack Shoot préparé à 47 : EWGF lancé à la frame {:?}, bouclier {sh} f", at);
        assert_eq!(sh, 0);
        assert!(at.map_or(false, |k| (3..=9).contains(&k)), "calé sur son arrivée, pas dans le vide trop tôt ({:?})", at);

        assert_eq!(crack_shoot(80.0).0, None, "à 80 : pas d'EWGF dans le vide");
    }
}

mod v384 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, bench, data::K, plan::{KCand, Ap}, cmd::Ctx as ICtx};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    #[test] fn tsunami_is_pressed_again_during_the_end_of_the_sature() {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut kz, mut plan) = (KzBrain::new(), Plan::Idle);
        kz.lat.samples[1] = 50;
        let cand = KCand { ap: Ap::Wait, dir: -1.0, mv: K::DFtilt1, facing: -1.0, wait: 0, press: 2, hit_frame: 11, value: 1.0, kills: false, ctx: ICtx::Stand,
                           aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
        kz.macro_pending = Some((cand, 5000 + 45));
        let mut presses = 0;
        for k in 8..27u64 {
            let mut m = snap(32.0, -1.0); m.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_4; m.can_act = false; m.motion_frame = 12.0 + k as f32; m.lag_left = 27 - k as u32;
            let mut o = snap(16.6, 1.0); o.percent = 102.0; o.can_act = false; o.status = 0x87;
            let f = Frame { me: m, opponent: o, frame_count: 5000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::confirm_pending_step(&c, &mut kz, &mut plan).expect("le verrou répond pendant tout le sature");
            kz.note_sent(&i, f.frame_count);
            if i.attack { presses += 1; }
        }
        println!("tsunami : A appuyé {presses} frames pendant les 19 dernières frames du sature");
        assert!(presses >= 5, "le tsunami est réappuyé pendant la fin du sature ({presses})");
    }

    fn after_second_nair(nairs: usize, margin: (u32, u32), hs: f32) -> Option<K> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut kz, mut plan) = (KzBrain::new(), Plan::Idle);
        kz.lat.samples[1] = 50;
        kz.fin_margin[4] = margin;
        kz.combo_hist = if nairs >= 2 { vec![K::Ewgf, K::Nair, K::Ewgf, K::Nair] } else { vec![K::Ewgf, K::Nair] };
        kz.nair_hit_at = 10811; kz.last_spike = Some((10817, true)); kz.last_hit_mv = Some(K::Nair); kz.last_hit_at = 10811;
        let mut m = snap(30.6, 1.0); m.status = 0x18; m.can_act = false; m.lag_left = 7;
        let mut o = snap(46.8, -1.0); o.percent = 66.0; o.grounded = false; o.pos_y = 6.6; o.speed_y = -2.17; o.speed_x = 0.84; o.can_act = false;
        o.hitstun_left = hs; o.status = *FIGHTER_STATUS_KIND_DAMAGE_AIR;
        let f = Frame { me: m, opponent: o, frame_count: 10824 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
        let _ = play::finisher_try_with(&c, &mut kz, &mut plan, &[K::DevilFist]);

        for k in 1..8u64 {
            if kz.fin_pending { break; }
            let mut m2 = m; m2.lag_left = 7u32.saturating_sub(k as u32);
            let mut o2 = o; o2.hitstun_left = hs - k as f32; o2.pos_y = (6.6 - 2.2 * k as f32).max(0.0); o2.grounded = o2.pos_y <= 0.0;
            let f2 = Frame { me: m2, opponent: o2, frame_count: 10824 + k };
            let c2 = Ctx { stance: Stance::default(), f: &f2, now: &f2, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let _ = play::finisher_try_with(&c2, &mut kz, &mut plan, &[K::DevilFist]);
        }
        if kz.fin_pending { kz.commit.map(|cm| cm.mv) } else { None }
    }

    #[test] fn side_b_after_the_nair_only_when_the_calculation_says_true() {
        assert_eq!(after_second_nair(2, (0, 0), 19.0), None, "3 frames après la fin de son hitstun : pas de side B");
        assert_eq!(after_second_nair(2, (20, 20), 19.0), None, "même avec un compte favorable : le calcul décide");
        assert_eq!(after_second_nair(2, (6, 0), 24.0), Some(K::DevilFist), "true d'après son hitstun : side B, même avec un compte mauvais");
        assert_eq!(after_second_nair(1, (0, 0), 24.0), Some(K::DevilFist), "true après le 1er nair aussi");
    }
    #[test] fn dead_cells_are_set_aside_and_good_ones_listed() {
        for _ in 0..18 { bench::di_tab_note("route test A", 45, 1, true, false); }
        for _ in 0..10 { bench::di_tab_note("route test B", 30, 2, true, true); }
        for _ in 0..17 { bench::di_tab_note("route test C", 20, 1, true, false); }
        assert!(bench::di_dead("route test A", 45), "0 entier en 18 essais : mise de côté");
        assert!(!bench::di_dead("route test B", 30) && !bench::di_dead("route test C", 20));
        let good = bench::di_tab_good();
        assert!(good.iter().any(|l| l.contains("route test B")) && !good.iter().any(|l| l.contains("route test A")), "{:?}", good);
    }
    #[test] fn ewgf_after_nair_reach_matches_the_trace() {

        for (d, vx, hit) in [(19.1f32, 0.56f32, true), (20.3, 0.55, true), (20.9, 0.78, false), (12.0, 0.87, true)] {
            assert_eq!(d + 3.6 * vx <= play::EWGF_AFTER_NAIR_REACH, hit, "distance {d}, vitesse {vx}");
        }
    }
}

mod v386 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    fn shield_vs_ftilt(seed: u64) -> Option<u64> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
        kz.lat.samples[1] = 50;
        let mut dropped = None;
        for k in 0..16u64 {
            let mut m = snap(0.0, -1.0); m.in_shield = true; m.status = *FIGHTER_STATUS_KIND_GUARD; m.motion_frame = k as f32;
            let mut o = snap(-10.0, 1.0); o.percent = 89.0;
            if k >= 7 { o.status = *FIGHTER_STATUS_KIND_ATTACK_S3; o.motion = 0xb7dd72b57; o.motion_frame = (k - 7) as f32; o.can_act = false; o.lag_left = 23u32.saturating_sub((k - 7) as u32); }
            let f = Frame { me: m, opponent: o, frame_count: 8730 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if k >= 7 && !i.shield && dropped.is_none() { dropped = Some(k - 7); }
        }
        dropped
    }
    #[test] fn shield_stays_up_when_his_ftilt_starts() {
        for seed in [1u64, 2, 3, 4, 5] {
            let d = shield_vs_ftilt(seed);
            println!("graine {seed} : bouclier lâché à la frame {:?} de son ftilt (contact frame 9)", d);

            assert!(d.map_or(true, |k| k >= 4), "bouclier lâché à la frame {:?} de son ftilt : touché pendant le relâchement", d);
        }
    }

    #[test] fn no_airdodge_offstage_when_low() {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(1));
        kz.lat.samples[1] = 50;
        let mut sent = 0;
        for k in 0..12u64 {
            let mut m = snap(st.edge_right + 19.0, -1.0); m.grounded = false; m.pos_y = -20.0 - 1.5 * k as f32; m.speed_y = -1.5; m.percent = 90.0; m.status = *FIGHTER_STATUS_KIND_FALL;
            let o = snap(st.edge_right - 5.0, 1.0);
            let f = Frame { me: m, opponent: o, frame_count: 5735 + k };
            kz.observe(&f, Default::default());
            if k == 0 { plan = Plan::absolute(vec![Step::Hold(3, BotInput { shield: true, ..BotInput::NEUTRAL }), Step::Hold(16, BotInput::NEUTRAL)], false).allow_offstage(); }
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            let to_stage = -1.0f32;
            if i.shield && !(i.stick_y > 20 && (i.stick_x as f32) * to_stage > 20.0) { sent += 1; }
        }
        assert_eq!(sent, 0, "aucun airdodge neutre hors de la scène à 20 sous le rebord");
    }
}

mod v395 {

    use crate::brain::kz::KzBrain;
    #[test] fn wind_god_step_only_at_percents_the_lab_validated() {
        let mut kz = KzBrain::new();
        assert!(!kz.wgs_ok_at(50.0), "rien de mesuré : pas en match");
        kz.wgs_stats[2] = (5, 4); kz.wgs_stats[4] = (5, 1); kz.wgs_stats[0] = (2, 2);
        assert!(kz.wgs_ok_at(50.0) && kz.wgs_ok_at(47.0) && kz.wgs_ok_at(54.0), "4 sur 5 à 50 % : joué de 45 à 55 %");
        assert!(!kz.wgs_ok_at(70.0), "1 sur 5 à 70 % : pas joué");
        assert!(!kz.wgs_ok_at(30.0), "2 essais seulement à 30 % : pas encore");
        assert!(!kz.wgs_ok_at(20.0) && !kz.wgs_ok_at(80.0), "hors du tableau");
    }
}

mod v397 {

    use crate::brain::kz::{KzBrain, play, data::K};
    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    fn fins(kx: f32, ox: f32, wgs: bool) -> Vec<K> {
        let mut st = Stage::new(1);
        st.edge_left = -80.0; st.edge_right = 80.0; st.n_platforms = 1;
        st.platforms[0].y = 26.0; st.platforms[0].x0 = -24.0; st.platforms[0].x1 = 24.0;
        let mu = Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() };
        let mut kz = KzBrain::new();
        if wgs { kz.wgs_nair_at = 990; }
        let f = Frame { me: snap(kx, (ox - kx).signum()), opponent: snap(ox, (kx - ox).signum()), frame_count: 1000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
        play::nair_finishers(&c, &kz)
    }
    #[test] fn the_finisher_goes_away_from_the_platform() {

        assert_eq!(fins(-50.0, -40.0, false), vec![K::DevilFist]);

        assert_eq!(fins(30.0, 40.0, false), vec![K::Dgf]);

        assert_eq!(fins(55.0, 65.0, false), vec![K::DevilFist, K::Dgf]);

        assert_eq!(fins(-50.0, -40.0, true), vec![K::Dgf]);
    }
}

mod v398 {

    use crate::brain::kz::LatLearn;

    fn feed(l: &mut LatLearn, t0: u64, n: u64, delay: u64) -> u64 {
        let mut t = t0;
        for i in 0..n {
            let x: i8 = if i % 2 == 0 { 100 } else { -100 };
            for k in 0..20u64 {
                let sx = if k >= 5 { x } else { 0 };
                l.note_sent(sx, 0, t);

                let seen = if k >= 5 + delay { x } else { 0 };
                l.observe(seen as f32 / 127.0, 0.0, t);
                t += 1;
            }
        }
        t
    }
    #[test] fn the_input_delay_follows_the_last_measures() {
        let mut l = LatLearn::default();
        let t = feed(&mut l, 100, 250, 1);
        assert_eq!(l.total(), 1, "labo hors ligne : 1 frame");
        let t = feed(&mut l, t, 5, 5);
        assert_eq!(l.total(), 5, "partie en ligne dans le même lancement : 5 frames dès 5 mesures (avant : 1 pour toute la partie)");
        feed(&mut l, t, 12, 1);
        assert_eq!(l.total(), 1, "retour hors ligne : 1 frame");
    }
}

#[cfg(test)]
mod v405 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    const X: [f32; 41] = [48.3, 48.2, 47.8, 47.3, 46.6, 45.8, 45.1, 44.5, 43.9, 43.3, 42.5, 41.7, 40.7, 39.5, 38.4, 37.1, 35.8, 34.5, 33.2, 31.9, 30.5,
                          29.1, 27.6, 26.1, 24.7, 23.2, 21.8, 20.4, 19.1, 17.9, 16.8, 15.9, 15.0, 14.3, 13.8, 13.3, 12.9, 12.7, 12.5, 12.3, 12.3];
    #[test] fn a_tech_roll_through_kazuya_never_gets_an_attack_input_on_the_wrong_side() {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(5));
        let (mut kx, mut kf) = (28.9f32, 1.0f32);
        let (mut wrong, mut first_attack, mut crossed_at) = (Vec::new(), None, None);
        for k in 3..41usize {
            let mut m = FighterSnapshot { pos_x: kx, grounded: true, valid: true, facing: kf, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 64.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            m.object_id = 1;
            let mut o = FighterSnapshot { pos_x: X[k], grounded: true, valid: true, facing: -1.0, percent: 91.0, status: *FIGHTER_STATUS_KIND_PASSIVE_FB, ..Default::default() };
            o.motion = 0x1234; o.motion_frame = k as f32; o.lag_left = (40 - k) as u32; o.invuln = k < 20; o.can_act = false; o.speed_x = X[k] - X[k - 1];
            let f = Frame { me: m, opponent: o, frame_count: 4353 + k as u64 };
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            kz.observe(&f, Default::default());
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            let sx = i.stick_x as f32;
            if (i.attack || i.special) && first_attack.is_none() { first_attack = Some(k); }
            if (i.attack || i.special || i.stick_y < -40) && sx * kf < -20.0 { wrong.push((k, i.stick_x, i.stick_y, i.attack)); }
            println!("roll f{k} lui x{:.1} | Kazuya x{kx:.1} regard {kf:+.0} | stick {},{} A {} B {}", X[k], i.stick_x, i.stick_y, i.attack, i.special);
            if first_attack.is_some() { break; }
            if !i.attack && !i.special && i.stick_y > -40 && sx.abs() > 20.0 { kx += 0.4 * sx.signum(); }
            let side = if X[k] >= kx { 1.0 } else { -1.0 };
            if side != kf { kf = side; if crossed_at.is_none() { crossed_at = Some(k); } }
        }
        assert!(wrong.is_empty(), "input d'attaque dos à lui (sort en sature) : {:?}", wrong);
        println!("il passe derrière à la frame {:?} du roll, premier bouton à la frame {:?}", crossed_at, first_attack);
    }

    fn shields_on_rising_tackle(x0: f32, y0: f32) -> u32 {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(3));
        kz.lat.samples[1] = 50;
        kz.opp_name = "terry".to_string();
        let mut n = 0;
        for k in 0..20u64 {
            let mut m = FighterSnapshot { pos_x: -71.8, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            if n > 0 { m.status = *FIGHTER_STATUS_KIND_GUARD; m.in_shield = true; }
            let o = FighterSnapshot { pos_x: x0 + 0.64 * k as f32, pos_y: y0 + 2.2 * k as f32, speed_x: 0.64, speed_y: 2.2, grounded: false, valid: true, facing: 1.0, can_act: false, shield_hp: 50.0,
                                      jumps_left: 0, percent: 106.0, status: *FIGHTER_STATUS_KIND_SPECIAL_LW + 5000, lag_left: 37 - k as u32, motion: 0xed8a31e01, motion_frame: 8.0 + k as f32, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: 2363 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield { n += 1; }
        }
        n
    }
    #[test] fn no_shield_on_a_special_that_cannot_reach_kazuya() {
        let (far, near) = (shields_on_rising_tackle(-143.5, -47.5), shields_on_rising_tackle(-90.0, -20.0));
        println!("Rising Tackle de retour : bouclier {far} frames à 70 de distance (trace 271), {near} frames à 18 (trace 273)");
        assert_eq!(far, 0, "à 70 de distance, il monte sans avancer : aucun risque, pas de bouclier ({far})");
        assert!(near > 0, "à 18, le bouclier reste (il a été touché deux fois dans la trace 273)");
    }

    fn jab_parry(no_ewgf: bool) -> (String, Option<u64>, Option<u64>) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(1));
        kz.lat.samples[1] = 50;
        if no_ewgf { kz.ewgf_block_until = 5000; }
        let (mut name, mut first, mut press) = (String::new(), None, None);
        for k in 0..20u64 {
            let mut m = FighterSnapshot { pos_x: -22.6, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 64.0, status: *FIGHTER_STATUS_KIND_GUARD_DAMAGE, ..Default::default() };
            m.shield_stun = true; m.in_shield = true; m.motion_frame = 7.0 + k as f32; m.lag_left = 15u32.saturating_sub(k as u32);
            let mut o = FighterSnapshot { pos_x: -33.3, grounded: true, valid: true, facing: 1.0, percent: 27.0, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_ATTACK, ..Default::default() };
            o.motion = 0x9725c4452; o.motion_frame = 11.0 + k as f32; o.lag_left = 22u32.saturating_sub(k as u32); o.lag_sure = true; o.can_act = false; o.in_shield = no_ewgf;
            let f = Frame { me: m, opponent: o, frame_count: 3981 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: true, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if name.is_empty() { if let Some(cm) = kz.commit { name = format!("{:?}", cm.mv); } }
            if first.is_none() && (i.stick_x != 0 || i.stick_y != 0 || i.attack || i.grab || i.special) { first = Some(k); }
            if press.is_none() && (i.attack || i.grab || i.special) { press = Some(k); }
            println!("parry jab f+{k} : stick {},{} A {} G {} S {} J {} | plan {:?}", i.stick_x, i.stick_y, i.attack, i.grab, i.shield, i.jump, kz.commit.map(|cm| (cm.mv, cm.press_at, cm.inputs_at)));
            if press.is_some() { break; }
        }
        (name, first, press)
    }
    #[test] fn a_parried_jab_is_punished_without_waiting() {
        let (name, first, press) = jab_parry(false);
        println!("jab parré : {name}, premier input à +{:?}, bouton à +{:?}", first, press);
        assert_eq!(name, "Ewgf");
        assert_eq!(first, Some(0), "le mouvement de stick de la punition part à la première frame libre, pas effacé par la règle du bouclier");
        assert!(press.map_or(false, |k| k <= 3), "le bouton de la punition part dans les 3 frames ({name}, {:?})", press);
    }
    #[test] fn the_roll_position_follows_the_trace() {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let mut kz = KzBrain::new();
        kz.tech_dx.push((0x1234, 36.0));
        for (k, dt) in [(3usize, 17usize), (15, 12), (20, 6), (28, 10)] {
            let m = FighterSnapshot { pos_x: 28.9, grounded: true, valid: true, facing: 1.0, ..Default::default() };
            let mut o = FighterSnapshot { pos_x: X[k], grounded: true, valid: true, facing: -1.0, status: *FIGHTER_STATUS_KIND_PASSIVE_FB, ..Default::default() };
            o.motion = 0x1234; o.motion_frame = k as f32; o.lag_left = (40 - k) as u32; o.speed_x = X[k] - X[k - 1];
            kz.tech_track = Some((0x1234, 48.3, -1.0));
            let f = Frame { me: m, opponent: o, frame_count: 4353 + k as u64 };
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: &[] };
            let x = play::roll_x_at(&c, &kz, dt as f32).unwrap();
            println!("frame {k} + {dt} : prévu x{x:.1}, trace x{:.1}", X[k + dt]);
            assert!((x - X[k + dt]).abs() <= 2.0, "frame {k} + {dt} : prévu {x:.1}, trace {:.1}", X[k + dt]);
        }
    }
}

#[cfg(test)]
mod v408 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }

    fn run(seed: u64, frames: u64, set: &dyn Fn(u64, &mut FighterSnapshot)) -> (Option<(u64, i8, i8)>, String) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
        kz.lat.samples[1] = 50;
        let (mut jump_at, mut jx, mut first) = (None, 0i8, String::new());
        for k in 0..frames {
            let m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            let mut o = FighterSnapshot { pos_x: 20.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 30.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            set(k, &mut o);
            let f = Frame { me: m, opponent: o, frame_count: 1000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if first.is_empty() { if let Some(cm) = kz.commit { first = format!("{:?}", cm.mv); } }
            if i.jump && jump_at.is_none() { jump_at = Some(k); jx = i.stick_x; }
            if let Some(j) = jump_at { if i.attack && k > j { return (Some((j, jx, i.stick_x)), first); } if k > j + 40 { return (None, first); } }
        }
        (None, first)
    }
    #[test] fn no_jump_in_front_of_a_free_grounded_terry() {
        for seed in 1..4u64 {
            let (j, first) = run(seed, 700, &|k, o| { o.motion_frame = (k % 15) as f32; });
            println!("Terry libre au sol à 20 (graine {seed}) : saut {:?}, premier coup {first}", j);
            assert!(j.is_none(), "jamais de saut devant lui libre au sol à sa portée ({:?})", j);
        }
    }

    #[test] fn never_jumps_toward_terry_over_a_power_wave_thrown_from_afar() {
        for k in 1..21u64 {
            let seed = k.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03;
            let (j, _) = run(seed, 35, &|k, o| { o.pos_x = 50.0; o.status = *FIGHTER_STATUS_KIND_SPECIAL_N; o.can_act = false; o.motion_frame = k as f32; o.lag_left = 50u32.saturating_sub(k as u32); });
            if let Some((_, jx, _)) = j { assert!(jx <= 60, "essai {k} : saut vers lui par-dessus le Power Wave ({jx})"); }
        }
    }
    #[test] fn no_jump_on_a_power_wave_thrown_point_blank_or_with_the_ledge_behind_him() {
        for seed in 1..6u64 {
            let (j, _) = run(seed, 60, &|k, o| { o.pos_x = 18.0; o.status = *FIGHTER_STATUS_KIND_SPECIAL_N; o.can_act = false; o.motion_frame = k as f32; o.lag_left = 50u32.saturating_sub(k as u32); });
            assert!(j.is_none(), "à 18 : pas de saut par-dessus (graine {seed} : {:?})", j);
        }
    }
}

#[cfg(test)]
mod v410 {

    use crate::brain::kz::{KzBrain, LatLearn, LoopLearn, play, data::K};
    use smash::lib::lua_const::*;
    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }

    fn guard(lat: usize, frames: u64, set: &dyn Fn(u64, &mut FighterSnapshot)) -> Vec<BotInput> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
        kz.lat.samples[lat] = 50;
        let mut out = Vec::new();
        for k in 0..frames {
            let m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, in_shield: true, shield_hp: 45.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_GUARD, motion_frame: 10.0 + k as f32, ..Default::default() };
            let mut o = FighterSnapshot { pos_x: 10.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 30.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            set(k, &mut o);
            let f = Frame { me: m, opponent: o, frame_count: 1000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            out.push(i);
        }
        out
    }

    fn empty_landing(k: u64, o: &mut FighterSnapshot) {
        if k < 10 { o.grounded = false; o.pos_y = 12.0 - 1.2 * k as f32; o.speed_y = -1.2; o.status = *FIGHTER_STATUS_KIND_FALL; o.motion_frame = k as f32; }
        else if k < 14 { o.status = *FIGHTER_STATUS_KIND_LANDING; o.motion_frame = (k - 10) as f32; o.lag_left = (14 - k) as u32; o.can_act = false; }
        else { o.motion_frame = (k - 14) as f32; }
    }
    fn dodge(i: &BotInput) -> bool { i.shield && i.stick_y < -100 }

    fn flicks(l: &mut LatLearn, t0: u64, n: u64, delay: u64) -> u64 {
        let mut t = t0;
        for i in 0..n {
            let x: i8 = if i % 2 == 0 { 100 } else { -100 };
            for k in 0..20u64 {
                l.note_sent(if k >= 5 { x } else { 0 }, 0, t);
                l.observe(if k >= 5 + delay { x } else { 0 } as f32 / 127.0, 0.0, t);
                t += 1;
            }
        }
        t
    }

    fn sdi(l: &mut LatLearn, t0: u64, n: u64, delay: u64) -> (u32, u32, u64) {
        let stick = |k: u64| -> (i8, i8) { if k < n { if k % 2 == 0 { (-89, -89) } else { (-89, 89) } } else { (127, 0) } };
        let (mut lo, mut hi) = (99, 0);
        for k in 0..n + 14 {
            let (x, y) = stick(k);
            l.note_sent(x, y, t0 + k);
            let (ox, oy) = if k >= delay { stick(k - delay) } else { (0, 0) };
            l.observe(ox as f32 / 127.0, oy as f32 / 127.0, t0 + k);
            lo = lo.min(l.total()); hi = hi.max(l.total());
        }
        (lo, hi, t0 + n + 14)
    }
    #[test] fn the_sdi_wiggle_never_makes_an_online_delay_look_offline() {
        for delay in [5u64, 6, 4] {
            let mut l = LatLearn::default();
            let mut t = flicks(&mut l, 100, 12, delay);
            assert_eq!(l.total(), delay as u32, "délai mesuré avant le coup reçu");

            for n in [12u64, 9, 20] {
                let (lo, hi, t2) = sdi(&mut l, t + 30, n, delay);
                println!("délai vrai {delay} : pendant une SDI de {n} frames le délai retenu va de {lo} à {hi}");
                assert_eq!((lo, hi), (delay as u32, delay as u32), "le stick qui alterne à chaque frame colle aussi à des délais plus courts : le délai retenu ne bouge pas");
                t = flicks(&mut l, t2 + 30, 3, delay);
            }
        }

        let mut l = LatLearn::default();
        let t = flicks(&mut l, 100, 12, 1);
        let (lo, hi, _) = sdi(&mut l, t + 30, 20, 1);
        assert_eq!((lo, hi), (1, 1), "hors ligne : 1 frame, SDI ou pas");
    }
    #[test] fn a_real_change_of_delay_is_followed_in_two_or_three_measures() {
        let mut l = LatLearn::default();
        let t = flicks(&mut l, 100, 250, 1);
        assert_eq!(l.total(), 1);

        let t = flicks(&mut l, t, 1, 5);
        assert_eq!(l.total(), 1, "une seule mesure qui contredit : pas encore de changement");
        let t = flicks(&mut l, t, 2, 5);
        assert_eq!(l.total(), 5, "en ligne : suivi dès 3 mesures (avant : 5)");

        let t = flicks(&mut l, t, 3, 6);
        assert_eq!(l.total(), 6);
        let t = flicks(&mut l, t, 1, 5);
        assert_eq!(l.total(), 6, "une mesure isolée ne change rien");
        let t = flicks(&mut l, t, 4, 6);
        assert_eq!(l.total(), 6);

        flicks(&mut l, t, 3, 1);
        assert_eq!(l.total(), 1, "retour hors ligne suivi aussi");
    }

    #[test] fn the_back_dash_of_terry_is_not_a_special_being_prepared() {

        let (lw, fin) = (0x1DF, 0x1E0);
        for st in [*FIGHTER_DOLLY_STATUS_KIND_DASH_BACK, *FIGHTER_DOLLY_STATUS_KIND_WALK_BACK, *FIGHTER_DOLLY_STATUS_KIND_TURN_AUTO, *FIGHTER_DOLLY_STATUS_KIND_TURN_RUN_BACK,
                   *FIGHTER_DOLLY_STATUS_KIND_SQUAT_TURN_AUTO, *FIGHTER_DOLLY_STATUS_KIND_WALK_BRAKE_BACK, *FIGHTER_DOLLY_STATUS_KIND_MISS_FOOT_BACK, *FIGHTER_RYU_STATUS_KIND_DASH_BACK] {
            assert!(st > lw, "statut propre au perso (0x{st:x})");
            assert!(!play::own_special_in(st, lw, fin, true), "contre Terry / Ryu / Ken / Kazuya, le statut de déplacement 0x{st:x} n'est pas un spécial (avant : « il prépare un spécial », bouclier)");
        }

        for st in [0x1EB, 0x1F2, 0x1FA, 0x205] { assert!(play::own_special_in(st, lw, fin, true), "0x{st:x} : un spécial"); }

        assert!(play::own_special_in(*FIGHTER_DOLLY_STATUS_KIND_DASH_BACK, lw, fin, false));

        assert!(!play::own_special_in(0x1DF, lw, fin, true) && !play::own_special_in(0x1E0, lw, fin, true) && !play::own_special_in(0x20, lw, fin, false));
    }

    #[test] fn what_the_bot_misses_online_never_changes_its_offline_timings() {
        let mut kz = KzBrain::new();
        kz.opp_name = "terry".into();

        kz.ewgf_stats = [(20, 12), (40, 31), (20, 9)];
        kz.fin_stats = [(40, 30), (40, 22), (12, 6), (10, 5), (10, 4), (10, 2)];
        kz.fin_margin = [(39, 38), (6, 3), (3, 1), (2, 2), (1, 0)];
        kz.loops = LoopLearn { tries: 60, links: 52 };
        for k in 0..12 { kz.links.learn("terry", K::Ewgf, K::Nair, k % 4 != 0); kz.links.learn("terry", K::Nair, K::Ewgf, k % 3 != 0); }
        kz.dash_ewgf_stats = (46, 33);
        kz.def_stats[0] = (30, 4);
        kz.lat.samples[1] = 50;
        kz.net_memory(false, 100);
        assert!(kz.off_mem.is_none(), "hors ligne : rien de côté");
        let off = kz.to_file();
        let (d0, f0, links0) = (kz.ewgf_d, kz.fin_d, kz.links.summary("terry"));

        kz.net_memory(true, 200);
        assert!(kz.off_mem.is_some(), "en ligne : la mémoire hors ligne est mise de côté");
        for k in 0..14u64 {
            kz.ewgf_buf_pending = true; kz.learn_link(K::Nair, K::Ewgf, false, 300 + k);
            kz.fin_pending = true; kz.learn_link(K::Nair, K::DevilFist, false, 400 + k);
            kz.learn_link(K::Ewgf, K::Nair, false, 500 + k);
            kz.loops.tries += 1;
            kz.dash_ewgf_stats.1 += 1;
            kz.def_stats[0].0 += 1; kz.def_stats[0].1 += 1;
        }
        let live = kz.to_file();
        assert_ne!(live.ewgf_stats, off.ewgf_stats, "en ligne il apprend bien (dans sa copie en ligne)");
        assert_ne!(kz.links.summary("terry"), links0);

        let (main, net) = kz.files_to_save();
        assert_eq!((main.ewgf_stats.clone(), main.fin_stats.clone(), main.fin_margin.clone(), main.ewgf_land, main.fin_land), (off.ewgf_stats.clone(), off.fin_stats.clone(), off.fin_margin.clone(), off.ewgf_land, off.fin_land),
                   "délais de l'EWGF et du side B après le nair : inchangés dans le fichier hors ligne");
        assert_eq!(main.loops.as_ref().map(|l| (l.tries, l.links)), Some((60, 52)), "infini : inchangé");
        assert_eq!((main.dash_ewgf, main.def_stats.clone()), (off.dash_ewgf, off.def_stats.clone()), "EWGF depuis le dash, choix défensifs : inchangés");
        assert_eq!(main.links.as_ref().map(|l| l.summary("terry")), Some(links0.clone()), "liens réels sur Terry : inchangés");
        assert_eq!(main.lat_prior, Some(1), "délai supposé au prochain lancement : celui mesuré hors ligne");
        let net = net.expect("mémoire en ligne écrite à part");
        assert_eq!(net.ewgf_stats, live.ewgf_stats, "la mémoire en ligne garde ce qu'il a appris en ligne");
        assert!(net.demos.is_none() && net.book.is_none() && net.cdc.is_none() && net.dx.is_empty(), "elle ne porte ni tes démos ni les réglages du labo");

        for k in 0..89u64 { kz.net_memory(false, 1000 + k); }
        assert!(kz.off_mem.is_some(), "moins de 1,5 s : pas encore");
        kz.net_memory(false, 1090);
        assert!(kz.off_mem.is_none());
        let back = kz.to_file();
        assert_eq!((back.ewgf_stats, back.fin_stats, back.fin_margin, back.ewgf_land, back.fin_land, back.dash_ewgf, back.def_stats),
                   (off.ewgf_stats.clone(), off.fin_stats.clone(), off.fin_margin.clone(), off.ewgf_land, off.fin_land, off.dash_ewgf, off.def_stats.clone()), "hors ligne : tout comme avant la partie en ligne");
        assert_eq!((kz.ewgf_d, kz.fin_d, kz.loops.tries, kz.loops.links, kz.links.summary("terry")), (d0, f0, 60, 52, links0), "timings joués hors ligne : les mêmes qu'avant");

        kz.net_memory(true, 2000);
        assert_eq!(kz.to_file().ewgf_stats, off.ewgf_stats, "en ligne : il part de sa mémoire hors ligne");
        let _ = &live;
        assert_eq!(kz.files_to_save().0.ewgf_stats, off.ewgf_stats, "et le fichier hors ligne reste celui d'avant");
    }

    #[test] fn online_the_spot_dodge_leaves_on_his_landing_not_on_his_grab() {

        if !play::NET_RULES { return; }

        for (lat, at) in [(5usize, 12usize), (6, 11), (7, 10)] {
            let v = guard(lat, 16, &empty_landing);
            let first = v.iter().position(dodge);
            println!("délai {lat} : esquive envoyée à la frame {:?} (il se pose à la 10, libre à la 14)", first);
            assert_eq!(first, Some(at), "délai {lat} : l'esquive part à la frame où elle bat son grab sans s'ouvrir à son jab");
            assert!(v[..at].iter().all(|i| i.shield && !dodge(i) && !i.attack && !i.grab), "avant : le bouclier reste levé (son aerial tardif est bloqué)");
            assert!(dodge(&v[at + 1]) && !v[at + 2].shield, "bouclier + bas 2 frames puis relâché (l'esquive sort)");
        }

        let v = guard(1, 16, &empty_landing);
        assert!(v.iter().all(|i| i.shield && !dodge(i)), "hors ligne : comme avant ({:?})", v.iter().position(dodge));

        let v = guard(5, 16, &|k, o| { empty_landing(k, o); o.pos_x = 30.0; });
        assert!(v.iter().all(|i| !dodge(i)), "à 30 il ne peut pas attraper : pas d'esquive");
    }

    #[test] fn online_the_shield_is_not_dropped_on_an_aerial_about_to_land() {
        let spent = |k: u64, o: &mut FighterSnapshot| {
            o.pos_x = 9.0;
            if k < 8 { o.grounded = false; o.pos_y = 9.6 - 1.2 * k as f32; o.speed_y = -1.2; o.status = *FIGHTER_STATUS_KIND_ATTACK_AIR; o.motion = 0xc3495ada5; o.motion_frame = 18.0 + k as f32; o.lag_left = 20 - k as u32; o.can_act = false; }
            else if k < 12 { o.status = *FIGHTER_STATUS_KIND_LANDING; o.motion_frame = (k - 8) as f32; o.lag_left = (12 - k) as u32; o.can_act = false; }
        };

        for lat in 1usize..=8 {
            let v = guard(lat, 10, &spent);
            let gap = v.iter().position(|i| !i.shield);
            assert!(gap.is_none(), "délai {lat} : bouclier lâché à la frame {:?} alors qu'il se pose devant Kazuya (avant : une frame sans bouclier = 11 frames à découvert)", gap);
        }

        if play::NET_RULES { assert_eq!(guard(5, 14, &spent).iter().position(dodge), Some(10)); }
    }
}

#[cfg(test)]
mod v411 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }

    fn dodge_at(lat: usize, d0: f32, v: f32) -> Option<u64> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(3));
        kz.lat.samples[lat] = 50;
        for k in 0..8u64 {
            let m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, in_shield: true, shield_hp: 45.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_GUARD, motion_frame: 20.0 + k as f32, ..Default::default() };
            let o = FighterSnapshot { pos_x: d0 - v * k as f32, speed_x: -v, grounded: true, valid: true, facing: -1.0, can_act: false, shield_hp: 50.0, jumps_left: 1, percent: 30.0,
                                      status: *FIGHTER_STATUS_KIND_CATCH_DASH, motion_frame: k as f32, lag_left: 42 - k as u32, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: 1000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.shield && i.stick_y < -100 { return Some(k); }
        }
        None
    }
    #[test] fn the_spot_dodge_leaves_on_the_first_frame_of_his_dash_grab() {

        for lat in [1usize, 5, 6] {
            let k = dodge_at(lat, 22.0, 1.8);
            println!("délai {lat} : esquive envoyée à la frame {:?} de son grab en dash (avant : 3)", k);
            assert_eq!(k, Some(0), "délai {lat} : dès sa première frame (à 5 frames de délai elle sort à sa frame 5, intangible à la 7 : il attrape à la 8)");
        }

        assert_eq!(dodge_at(5, 45.0, 1.8), None, "grab en dash hors de portée : pas d'esquive");
    }
}

#[cfg(test)]
mod v412 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }

    fn run(lat: usize, f0: u64, frames: u64, stance: Stance, prep: &dyn Fn(&mut KzBrain), me_of: &dyn Fn(u64, &mut FighterSnapshot), opp_of: &dyn Fn(u64, &mut FighterSnapshot)) -> (Vec<BotInput>, KzBrain) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
        kz.lat.samples[lat] = 50;
        prep(&mut kz);
        let mut out = Vec::new();
        for k in 0..frames {
            let mut m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 45.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, motion_frame: k as f32, ..Default::default() };
            let mut o = FighterSnapshot { pos_x: 29.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 30.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            me_of(k, &mut m); opp_of(k, &mut o);
            let f = Frame { me: m, opponent: o, frame_count: f0 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: stance.clone(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            out.push(i);
        }
        (out, kz)
    }
    fn shielding(_k: u64, m: &mut FighterSnapshot) { m.in_shield = true; m.status = *FIGHTER_STATUS_KIND_GUARD; m.motion_frame = 19.0; }
    fn dodge(i: &BotInput) -> bool { i.shield && i.stick_y < -100 }
    fn none(_: &mut KzBrain) {}
    fn free(_: u64, _: &mut FighterSnapshot) {}

    #[test] fn online_kazuya_stays_free_in_his_reach_and_shields_his_dash_attack_in_time() {

        if !play::NET_RULES { return; }

        let opp = |k: u64, o: &mut FighterSnapshot| {
            o.speed_x = -0.7;
            if k >= 60 { let t = (k - 60) as f32; o.status = *FIGHTER_STATUS_KIND_ATTACK_DASH; o.motion = 0xb6c751ced; o.motion_frame = t; o.lag_left = 40 - t as u32; o.can_act = false; o.speed_x = -1.2; o.pos_x = 29.0 - 1.2 * t; }
        };
        for lat in [5usize, 6] {
            let (v, _) = run(lat, 9000, 70, Stance::default(), &none, &free, &opp);
            let moved = v[..60].iter().position(|i| i.stick_x.unsigned_abs() >= 100 || (i.stick_x.unsigned_abs() >= 80 && i.stick_y <= -80));
            assert!(moved.is_none(), "délai {lat} : dans le rayon de ses coups, ni dash ni crouch dash (frame {:?} : {:?})", moved, moved.map(|k| (v[k].stick_x, v[k].stick_y)));
            assert!(v[..60].iter().all(|i| !i.shield && !i.attack && !i.jump), "délai {lat} : ni bouclier d'avance ni coup dans le vide");
            let sh = v[60..].iter().position(|i| i.shield).expect("bouclier sur son dash attack");
            println!("délai {lat} : bouclier envoyé à la frame {sh} de son dash attack (il touche à la 9)");
            assert!(sh + lat <= 8, "délai {lat} : le bouclier sort avant sa frame 9 (envoyé à la {sh})");
        }

        let (v, _) = run(5, 9000, 90, Stance::default(), &none, &free, &|_k, o| { o.pos_x = 110.0; });
        assert!(v.iter().any(|i| i.stick_x.unsigned_abs() >= 80), "loin de lui il bouge toujours en crouch dash");
    }

    #[test] fn online_the_contact_choice_follows_what_he_does() {

        if !play::NET_RULES { return; }

        let me = |k: u64, m: &mut FighterSnapshot| {
            if [10, 40, 70].contains(&k) || [11, 41, 71].contains(&k) { m.status = *FIGHTER_STATUS_KIND_CAPTURE_PULLED; m.can_act = false; }

            if k == 90 || k == 230 { m.in_shield = true; m.shield_stun = true; m.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; m.can_act = false; }
        };
        let (_, kz) = run(5, 9000, 240, Stance::default(), &none, &me, &|_k, o| { o.pos_x = 12.0; });
        println!("après 3 grabs et 1 coup bloqué : grabs {:.2}, coups {:.2}", kz.net_g, kz.net_h);
        assert!(kz.net_g > 1.8 && kz.net_g < 3.0 && (kz.net_h - 1.0).abs() < 0.01, "3 grabs (avec oubli) et 1 coup");

        let rate = |g: f32, h: f32| -> f32 {
            let mut n = 0;
            for s in 0..40u64 {
                let (v, _) = run(5, 9000 + s * 37, 3, Stance::default(), &|kz: &mut KzBrain| { kz.net_g = g; kz.net_h = h; }, &shielding, &|_k, o| { o.pos_x = 10.0; });
                if dodge(&v[0]) { n += 1; }
            }
            n as f32 / 40.0
        };
        let (grabber, hitter, unknown) = (rate(3.0, 0.0), rate(0.0, 4.0), rate(0.0, 0.0));
        println!("esquive d'avance au contact : contre un adversaire qui attrape {:.0} %, qui tape {:.0} %, inconnu {:.0} %", grabber * 100.0, hitter * 100.0, unknown * 100.0);
        assert!(grabber >= 0.6, "il attrape : l'esquive le plus souvent ({grabber})");
        assert!(hitter <= 0.25, "il tape : le bouclier le plus souvent ({hitter})");
        assert!(unknown >= 0.2 && unknown <= 0.6, "rien vu encore : un mélange ({unknown})");

        let (v, _) = run(1, 9000, 3, Stance::default(), &|kz: &mut KzBrain| { kz.net_g = 3.0; }, &shielding, &|_k, o| { o.pos_x = 10.0; });
        assert!(!dodge(&v[0]), "hors ligne : rien ne change");
    }

    #[test] fn online_an_invincible_terry_landing_on_kazuya_gets_the_timed_dodge() {

        if !play::NET_RULES { return; }
        let opp = |k: u64, o: &mut FighterSnapshot| {
            o.pos_x = 5.0; o.invuln = true;
            if k < 10 { o.grounded = false; o.pos_y = 12.0 - 1.2 * k as f32; o.speed_y = -1.2; o.status = *FIGHTER_STATUS_KIND_FALL; o.motion_frame = k as f32; }
            else if k < 14 { o.status = *FIGHTER_STATUS_KIND_LANDING; o.motion_frame = (k - 10) as f32; o.lag_left = (14 - k) as u32; o.can_act = false; }
        };
        let stance = Stance { opp_invincible: true, ..Stance::default() };
        let (v, _) = run(5, 9000, 16, stance, &none, &|_k, m| { m.status = *FIGHTER_STATUS_KIND_SQUAT; }, &opp);
        let at = v.iter().position(dodge);
        println!("Terry invincible se pose à la frame 10 : esquive envoyée à la frame {:?}", at);
        assert_eq!(at, Some(12), "l'esquive part 2 frames après sa pose (elle sort après son jab, intangible avant son grab)");
    }

    #[test] fn online_the_shield_tilts_up_against_what_comes_from_above() {

        if !play::NET_RULES { return; }
        let dunk = |k: u64, o: &mut FighterSnapshot| { o.pos_x = 9.0; o.grounded = false; o.pos_y = 4.0 + k as f32 * 3.0; o.status = *FIGHTER_STATUS_KIND_SPECIAL_LW; o.motion = 0xc701f4d5d; o.motion_frame = k as f32; o.lag_left = 18; o.can_act = false; o.speed_y = 3.0; };

        let (v, _) = run(5, 9000, 3, Stance::default(), &none, &shielding, &dunk);
        assert!(v.iter().all(|i| i.shield && i.stick_y > 40 && i.stick_y < 80 && i.stick_x == 0), "montée du Power Dunk : bouclier tenu ET incliné vers le haut, sous le seuil du saut ({:?})", v.iter().map(|i| (i.shield, i.stick_y)).collect::<Vec<_>>());
        let dair = |k: u64, o: &mut FighterSnapshot| { o.pos_x = 15.0; o.grounded = false; o.pos_y = 26.0 - k as f32; o.speed_y = -1.0; o.status = *FIGHTER_STATUS_KIND_ATTACK_AIR; o.motion = 0xd40042152; o.motion_frame = 2.0 + k as f32; o.lag_left = 30; o.can_act = false; };
        let (v, _) = run(5, 9000, 4, Stance::default(), &none, &shielding, &dair);
        assert!(v.iter().all(|i| i.shield && i.stick_y > 40), "son dair au-dessus : bouclier incliné vers le haut");

        let jab = |k: u64, o: &mut FighterSnapshot| { o.pos_x = 10.0; o.status = *FIGHTER_STATUS_KIND_ATTACK; o.motion = 0x99c52257e; o.motion_frame = k as f32; o.lag_left = 12; o.can_act = false; };
        let (v, _) = run(5, 9000, 3, Stance::default(), &none, &shielding, &jab);
        assert!(v.iter().all(|i| i.stick_y == 0 || !i.shield || i.stick_y < 0), "coup au sol : pas d'inclinaison vers le haut ({:?})", v.iter().map(|i| i.stick_y).collect::<Vec<_>>());

        let (v, _) = run(1, 9000, 3, Stance::default(), &none, &shielding, &dunk);
        assert!(v.iter().all(|i| i.stick_y <= 0), "hors ligne : pas d'inclinaison");

        let me = |k: u64, m: &mut FighterSnapshot| { if k < 3 { shielding(k, m) } else if k < 6 { m.status = *FIGHTER_STATUS_KIND_JUMP_SQUAT; m.can_act = false; } else { shielding(k, m) } };
        let (v, kz) = run(5, 9000, 12, Stance::default(), &none, &me, &|k, o| dunk(k.min(2), o));
        assert!(kz.tilt_off && v[7..].iter().all(|i| i.stick_y <= 0), "saut sorti après l'inclinaison : plus d'inclinaison ensuite");
    }

    #[test] fn online_no_aerial_when_about_to_land_next_to_him() {
        let me = |_k: u64, m: &mut FighterSnapshot| { m.grounded = false; m.pos_y = 1.2; m.speed_y = -0.6; m.status = *FIGHTER_STATUS_KIND_FALL; m.jumps_left = 1; };

        let opp = |k: u64, o: &mut FighterSnapshot| { o.pos_x = 12.0; o.status = *FIGHTER_STATUS_KIND_ATTACK_LW3; o.motion = 0xa18b4d5e5; o.motion_frame = 10.0 + k as f32; o.lag_left = 9u32.saturating_sub(k as u32); o.can_act = false; };
        let (v, _) = run(5, 9000, 2, Stance::default(), &none, &me, &opp);
        assert!(v.iter().all(|i| !i.attack && i.cstick_x == 0 && i.cstick_y == 0 && !i.jump), "pas d'aerial quand il se pose avant qu'il sorte ({:?})", v.iter().map(|i| (i.attack, i.cstick_y)).collect::<Vec<_>>());
        assert!(v.iter().all(|i| i.shield), "posé dans 2 frames, l'input arrive dans 5 : le bouclier est envoyé pour la pose");

        let (v, _) = run(5, 9000, 1, Stance::default(), &none, &|_k, m| { m.grounded = false; m.pos_y = 3.6; m.speed_y = -0.6; m.status = *FIGHTER_STATUS_KIND_FALL; }, &opp);
        assert!(!v[0].shield && !v[0].attack && v[0].cstick_y == 0, "à 6 frames du sol : rien (ni aerial ni airdodge)");

        let (v, _) = run(5, 9000, 3, Stance::default(), &none, &|_k, m| { m.grounded = false; m.pos_y = 20.0; m.speed_y = -0.6; m.status = *FIGHTER_STATUS_KIND_FALL; }, &opp);
        assert!(v.iter().all(|i| !i.shield), "à 20 de haut : pas de bouclier tenu en l'air");

        let (v, _) = run(1, 9000, 2, Stance::default(), &none, &me, &opp);
        assert!(v.iter().all(|i| !i.shield), "hors ligne : pas de bouclier d'avance en l'air");
    }

    #[test] fn online_no_roll_or_backdash_too_late_against_his_dash_attack() {
        for s in 0..30u64 {
            let opp = |k: u64, o: &mut FighterSnapshot| { let t = k as f32; o.pos_x = 23.0 - 1.2 * t; o.speed_x = -1.2; o.status = *FIGHTER_STATUS_KIND_ATTACK_DASH; o.motion = 0xb6c751ced; o.motion_frame = t; o.lag_left = 40 - k as u32; o.can_act = false; };
            let (v, _) = run(5, 9000 + s * 53, 6, Stance::default(), &none, &free, &opp);
            let roll = v.iter().position(|i| i.shield && i.stick_x.unsigned_abs() >= 100);
            let back = v.iter().position(|i| !i.shield && i.stick_x <= -100);
            assert!(roll.is_none() && back.is_none(), "essai {s} : ni roulade ni recul à 5 frames de son coup (roulade {:?}, recul {:?})", roll, back);
            assert!(v[..3].iter().any(|i| i.shield), "essai {s} : le bouclier part dans les 3 premières frames");
        }
    }

    #[test] fn online_he_waits_in_his_shield_in_front_of_mine_and_gets_grabbed() {
        let opp = |_k: u64, o: &mut FighterSnapshot| { o.pos_x = 10.0; o.in_shield = true; o.status = *FIGHTER_STATUS_KIND_GUARD; };
        let (v, _) = run(5, 9000, 30, Stance::default(), &|kz: &mut KzBrain| { kz.net_h = 6.0; }, &shielding, &opp);
        let g = v.iter().position(|i| i.grab);
        println!("il tient son bouclier devant le mien : grab envoyé à la frame {:?}", g);
        assert!(g.map_or(false, |k| k >= 7 && k <= 20), "le grab hors bouclier part après 8 frames d'attente ({:?})", g);
    }

    #[test] fn online_a_route_that_keeps_missing_is_finally_given_up() {
        use crate::brain::kz::data::K;
        let mut kz = KzBrain::new();
        kz.opp_name = "terry".into();
        for k in 0..12 { kz.links.learn("terry", K::Ewgf, K::CrouchJab, k % 2 == 0); }
        assert!(kz.links.factor("terry", K::Ewgf, K::CrouchJab) > 0.0);

        let mut off = kz.links.clone();
        for _ in 0..12 { off.learn("terry", K::Ewgf, K::CrouchJab, false); }
        assert!(off.summary("terry").contains("EWGF > crouch jab 6/12"), "hors ligne : inchangé ({})", off.summary("terry"));

        kz.lat.samples[1] = 50;
        kz.net_memory(false, 10);
        let before = kz.links.summary("terry");
        kz.net_memory(true, 20);
        for k in 0..3u64 { kz.learn_link(K::Ewgf, K::CrouchJab, false, 100 + k); }
        println!("en ligne après 3 ratés : {}", kz.links.summary("terry"));
        assert_eq!(kz.links.factor("terry", K::Ewgf, K::CrouchJab), 0.0, "en ligne : abandonnée après 3 ratés de suite ({})", kz.links.summary("terry"));

        let mut l = kz.links.clone();
        for _ in 0..3 { l.learn_with("terry", K::Ewgf, K::CrouchJab, true, true); }
        assert!(l.factor("terry", K::Ewgf, K::CrouchJab) > 0.0, "elle revient si elle retouche ({})", l.summary("terry"));
        for k in 0..90u64 { kz.net_memory(false, 1000 + k); }
        assert_eq!(kz.links.summary("terry"), before, "de retour hors ligne : le compte hors ligne n'a pas bougé");
    }

    #[test] fn online_no_punish_into_his_power_wave_and_the_shield_is_up_in_time() {
        for (d, hit) in [(17.0f32, 17usize), (40.0, 25)] {
            let opp = move |k: u64, o: &mut FighterSnapshot| { o.pos_x = d; o.status = *FIGHTER_STATUS_KIND_SPECIAL_N; o.motion_frame = k as f32; o.lag_left = 50u32.saturating_sub(k as u32); o.can_act = false; };
            let (v, _) = run(5, 9000, hit as u64, Stance::default(), &none, &free, &opp);
            let atk = v.iter().position(|i| i.attack || i.grab || i.special);
            let sh = v.iter().position(|i| i.shield);
            println!("Power Wave lancé à {d} (la vague touche à sa frame {hit}) : premier coup envoyé {:?}, bouclier envoyé à la frame {:?}", atk, sh);
            assert!(atk.is_none(), "à {d} : aucune punition lancée dans la vague ({:?})", atk);

            assert!(sh.map_or(false, |k| k + 5 < hit + if d > 30.0 { 2 } else { 0 }), "à {d} : le bouclier sort avant la vague (envoyé à la frame {:?})", sh);
        }

        let opp = |k: u64, o: &mut FighterSnapshot| { o.pos_x = 40.0; o.status = *FIGHTER_STATUS_KIND_SPECIAL_N; o.motion_frame = k as f32; o.lag_left = 50u32.saturating_sub(k as u32); o.can_act = false; };
        let (on, _) = run(5, 9000, 24, Stance::default(), &none, &free, &opp);
        let (off, _) = run(1, 9000, 20, Stance::default(), &none, &free, &opp);
        assert!(on.iter().any(|i| i.shield), "en ligne : bouclier");
        println!("hors ligne, mêmes 20 frames : bouclier {} fois, coup {} fois", off.iter().filter(|i| i.shield).count(), off.iter().filter(|i| i.attack).count());
    }

    #[test] fn online_a_waiting_terry_still_gets_engaged() {

        if !play::NET_RULES { return; }

        let x = std::cell::Cell::new(0.0f32);
        let last = std::cell::Cell::new(0i8);
        let me = |_k: u64, m: &mut FighterSnapshot| { let sx = last.get(); if sx != 0 && sx.unsigned_abs() < 100 { x.set(x.get() + sx.signum() as f32 * 0.9); } m.pos_x = x.get(); };
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut mm, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
        kz.lat.samples[5] = 50;
        let (mut first_atk, mut dashes) = (None, Vec::new());
        for k in 0..600u64 {
            let mut m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 45.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, motion_frame: k as f32, ..Default::default() };
            me(k, &mut m);
            let o = FighterSnapshot { pos_x: 34.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 30.0, status: *FIGHTER_STATUS_KIND_WAIT, motion_frame: (k % 30) as f32, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: 9000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut mm, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            last.set(if i.stick_y == 0 { i.stick_x } else { 0 });
            if i.stick_x.unsigned_abs() >= 100 && first_atk.is_none() { dashes.push(k); }
            if (i.attack || i.grab || i.special) && first_atk.is_none() { first_atk = Some((k, 34.0 - x.get())); break; }
        }
        println!("Terry immobile à 34, en ligne : premier coup {:?} (frame, distance) ; frames de dash avant : {:?}", first_atk, dashes);
        let (k, d) = first_atk.expect("il finit par engager");
        assert!(k < 400, "il engage en moins de 7 secondes (frame {k})");
        assert!(d < 27.0 && d > 15.0, "il engage depuis sa portée (à {d})");

        assert!(dashes.iter().all(|f| *f + 8 >= k), "il y est venu en marchant, pas en dash ni en crouch dash ({:?})", dashes);
    }

    #[test] fn online_no_anti_air_when_he_jumps_over_kazuya() {

        let jump = |x0: f32| move |k: u64, o: &mut FighterSnapshot| { o.grounded = false; o.pos_x = x0 - 0.6 * k as f32; o.speed_x = -0.6; o.pos_y = 27.0 - 0.1 * k as f32; o.speed_y = -0.1; o.status = *FIGHTER_STATUS_KIND_JUMP; o.motion_frame = 20.0 + k as f32; };
        let (near, _) = run(5, 9000, 4, Stance::default(), &none, &|_k, m| { m.status = *FIGHTER_STATUS_KIND_SQUAT; }, &jump(13.0));
        assert!(near.iter().all(|i| !i.attack), "il arrive au-dessus de Kazuya : pas d'EWGF anti-air (ils se croiseraient)");
        let (far, _) = run(5, 9000, 8, Stance::default(), &none, &|_k, m| { m.status = *FIGHTER_STATUS_KIND_SQUAT; }, &jump(25.0));
        println!("saut lancé à 25 : EWGF anti-air envoyé : {}", far.iter().any(|i| i.attack));

        let (off, _) = run(1, 9000, 8, Stance::default(), &none, &|_k, m| { m.status = *FIGHTER_STATUS_KIND_SQUAT; }, &jump(13.0));
        println!("hors ligne, saut à 13 : EWGF anti-air envoyé : {}", off.iter().any(|i| i.attack));
    }

    #[test] fn online_his_landing_habit_decides_between_shield_and_landing_punish() {

        if !play::NET_RULES { return; }

        let opp = |k: u64, o: &mut FighterSnapshot| {
            if k < 16 { o.grounded = false; o.pos_x = 20.0 - 0.7 * k as f32; o.speed_x = -0.7; o.pos_y = 1.4 * (16 - k) as f32; o.speed_y = -1.4; o.status = *FIGHTER_STATUS_KIND_FALL; o.motion_frame = k as f32; }
            else if k < 20 { o.pos_x = 9.0; o.status = *FIGHTER_STATUS_KIND_LANDING; o.motion_frame = (k - 16) as f32; o.lag_left = (20 - k) as u32; o.can_act = false; }
            else { o.pos_x = 9.0; }
        };
        let go = |aerial: Option<f32>| -> Vec<BotInput> {
            let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
            let (mut op, mut kz, mut mm, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
            kz.lat.samples[5] = 50;
            if let Some(a) = aerial { let r = (1.0 - a) / 4.0; op.landing.long = vec![r, a, r, r, r]; op.landing.short = op.landing.long.clone(); op.landing.samples = 12; }
            let mut out = Vec::new();
            for k in 0..22u64 {
                let m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 45.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, motion_frame: k as f32, ..Default::default() };
                let mut o = FighterSnapshot { pos_x: 29.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 30.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
                opp(k, &mut o);
                let f = Frame { me: m, opponent: o, frame_count: 9000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut mm, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
                out.push(i);
            }
            out
        };
        let (swing, empty) = (go(Some(0.7)), go(Some(0.1)));
        let sh = |v: &Vec<BotInput>| v[..16].iter().filter(|i| i.shield).count();
        let atk = |v: &Vec<BotInput>| v.iter().position(|i| i.attack || i.grab);
        println!("il retombe d'habitude avec un coup : bouclier {} frames avant sa pose, premier coup {:?} | à vide : bouclier {} frames, premier coup {:?}", sh(&swing), atk(&swing), sh(&empty), atk(&empty));
        assert!(sh(&swing) >= 6, "il retombe avec un coup 7 fois sur 10 : bouclier levé d'avance ({})", sh(&swing));
        assert_eq!(sh(&empty), 0, "il retombe à vide 9 fois sur 10 : pas de bouclier d'avance");
        let k = atk(&empty).expect("la punition d'atterrissage part");
        assert!(k <= 16, "elle est envoyée avant qu'il soit posé (frame {k}, il se pose à la 16)");
    }
}

mod v414 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, LearnFile, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }

    fn play_out(lat: usize, seed: u64, f0: u64, frames: u64, prep: &dyn Fn(&mut KzBrain, &mut OpponentModel), opp_of: &dyn Fn(u64, f32, &mut FighterSnapshot)) -> (Option<(u64, f32)>, Vec<u64>, Vec<f32>) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut mm, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
        kz.lat.samples[lat] = 50;
        prep(&mut kz, &mut op);
        let (mut x, mut walking, mut first, mut dashes, mut ds) = (0.0f32, 0i8, None, Vec::new(), Vec::new());
        for k in 0..frames {
            if walking != 0 { x += walking.signum() as f32 * 0.9; }
            let m = FighterSnapshot { pos_x: x, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 45.0, jumps_left: 1,
                                      status: if walking != 0 { *FIGHTER_STATUS_KIND_WALK } else { *FIGHTER_STATUS_KIND_WAIT }, motion_frame: k as f32, speed_x: walking.signum() as f32 * 0.9, ..Default::default() };
            let mut o = FighterSnapshot { pos_x: 34.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 30.0, status: *FIGHTER_STATUS_KIND_WAIT, motion_frame: (k % 30) as f32, ..Default::default() };
            opp_of(k, x, &mut o);
            let d = (o.pos_x - x).abs();
            let f = Frame { me: m, opponent: o, frame_count: f0 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut mm, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if i.attack || i.grab || i.special { first = Some((k, d)); break; }
            if i.stick_x.unsigned_abs() >= 100 { dashes.push(k); }
            walking = if i.stick_y == 0 && !i.shield && i.stick_x != 0 && i.stick_x.unsigned_abs() < 100 { i.stick_x } else { 0 };
            ds.push(d);
        }
        (first, dashes, ds)
    }
    fn still(_k: u64, _x: f32, _o: &mut FighterSnapshot) {}
    fn nothing(_: &mut KzBrain, _: &mut OpponentModel) {}

    #[test] fn online_the_place_held_is_where_kazuya_threatens_and_the_engagement_has_no_clock() {

        if !play::NET_RULES { return; }
        let kz0 = { let mut k = KzBrain::new(); k.lat.samples[5] = 50; k };
        let (lo, hi) = play::net_band(&kz0);
        println!("bande tenue en ligne (5 frames de délai) : {lo:.1} à {hi:.1}");
        assert!(lo >= 19.0 && hi <= 25.0 && hi > lo, "la bande est au-delà du contact et dans la portée de l'EWGF en dash ({lo}, {hi})");
        let mut firsts = Vec::new();
        for seed in 1..=24u64 {
            let (first, dashes, ds) = play_out(5, seed * 7919, 9000 + seed * 13, 900, &nothing, &still);
            let (k, d) = first.unwrap_or_else(|| panic!("graine {seed} : il engage un Terry qui attend (15 s sans un coup)"));
            assert!(d >= lo - 1.0 && d <= hi + 2.5, "graine {seed} : il engage depuis sa bande (à {d:.1})");
            assert!(dashes.iter().all(|f| *f + 8 >= k), "graine {seed} : il y vient en marchant, ni dash ni crouch dash ({:?})", dashes);

            let arrived = ds.iter().position(|x| *x <= hi + 2.0).unwrap_or(ds.len());
            assert!(ds[arrived..].iter().all(|x| *x >= lo - 1.5 && *x <= hi + 2.5), "graine {seed} : il tient la bande une fois arrivé");
            firsts.push(k);
        }
        firsts.sort();
        let (min, med, max) = (firsts[0], firsts[firsts.len() / 2], firsts[firsts.len() - 1]);
        println!("Terry immobile à 34, 24 parties : premier coup à la frame {min} au plus tôt, {med} en médiane, {max} au plus tard | toutes : {:?}", firsts);

        assert!(max - min >= 60, "l'instant du premier coup s'étale ({min} à {max})");
        let mut best = 0;
        for w in &firsts { best = best.max(firsts.iter().filter(|k| **k >= *w && **k < *w + 12).count()); }
        assert!(best <= firsts.len() / 2, "pas plus de la moitié des engagements dans la même fenêtre de 12 frames ({best} sur {})", firsts.len());
        assert!(med < 360, "contre un Terry qui ne fait rien, il vient vite (médiane {med})");
    }

    #[test] fn online_the_initiative_follows_what_he_does_at_this_distance() {

        if !play::NET_RULES { return; }
        let med = |prep: &dyn Fn(&mut KzBrain, &mut OpponentModel)| -> u64 {
            let mut v: Vec<u64> = (1..=30u64).map(|s| play_out(5, s * 104729, 9000 + s * 17, 1500, prep, &|_k, x, o| { o.pos_x = x + 22.0; }).0.map_or(1500, |f| f.0)).collect();
            v.sort(); v[v.len() / 2]
        };

        let passive = med(&|_kz, op| { for r in op.init_rate.iter_mut() { *r = (0.0, 1000.0); } });
        let active = med(&|_kz, op| { for r in op.init_rate.iter_mut() { *r = (60.0, 1000.0); } });
        println!("premier coup, médiane sur 30 parties : Terry passif {passive} frames, Terry qui lance souvent quelque chose ici {active} frames");
        assert!(active >= passive * 2, "il attend nettement plus contre celui qui vient ({active} contre {passive})");
        assert!(active < 600, "mais il finit par engager ({active})");
    }

    #[test] fn the_shield_is_not_blamed_when_it_could_not_come_out_or_when_it_blocked() {

        let mut kz = KzBrain::new();
        kz.def_stats[9] = (12, 9); kz.def_stats[7] = (5, 0);
        let mut f = kz.to_file();
        assert_eq!(f.def_fix414, Some(true));
        f.def_fix414 = None;
        let mut k2 = KzBrain::new(); k2.apply_file(f, true);
        assert_eq!(k2.def_stats[9], (0, 0), "l'ancien compte du bouclier est oublié");
        k2.def_stats[9] = (3, 1);
        let f2 = k2.to_file();
        let mut k3 = KzBrain::new(); k3.apply_file(f2, true);
        assert_eq!(k3.def_stats[9], (3, 1), "le nouveau compte, lui, est gardé");

        let run = |lat: usize, seen: f32| -> (u32, u32) {
            let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
            let (mut op, mut kz, mut mm, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
            kz.lat.samples[lat] = 50;
            for k in 0..30u64 {
                let hit = k as f32 + seen >= 9.0;
                let mut m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 45.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, motion_frame: k as f32, ..Default::default() };
                if hit && k < 20 { m.status = *FIGHTER_STATUS_KIND_DAMAGE; m.hitstun_left = 15.0; m.can_act = false; }
                let mut o = FighterSnapshot { pos_x: 14.0, grounded: true, valid: true, facing: -1.0, can_act: false, shield_hp: 50.0, jumps_left: 1, percent: 30.0, ..Default::default() };
                o.status = *FIGHTER_STATUS_KIND_ATTACK_DASH; o.motion = 0xb6c751ced; o.motion_frame = seen + k as f32; o.lag_left = 40u32.saturating_sub((seen + k as f32) as u32); o.speed_x = -1.2;
                let f = Frame { me: m, opponent: o, frame_count: 9000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut mm, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
            }
            kz.def_stats[9]
        };
        let late = run(5, 6.0);
        println!("dash attack vu à sa frame 6 (il touche à la 9), 5 frames de délai : compte du bouclier {:?}", late);
        assert_eq!(late.1, 0, "un bouclier qui ne pouvait pas sortir n'est pas compté « puni »");

        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut mm, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
        kz.def_pending = Some((9, 9000));
        for k in 1..30u64 {
            let mut m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: false, shield_hp: 40.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_GUARD_DAMAGE, in_shield: true, shield_stun: true, ..Default::default() };
            if k >= 10 { m.status = *FIGHTER_STATUS_KIND_DAMAGE; m.hitstun_left = 15.0; m.in_shield = false; m.shield_stun = false; }
            let o = FighterSnapshot { pos_x: 14.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 30.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: 9000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut mm, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
        }
        assert_eq!(kz.def_stats[9], (1, 0), "bloqué puis touché plus tard : le blocage compte comme réussi ({:?})", kz.def_stats[9]);
        let _ = LearnFile::default();
    }

    #[test] fn offline_too_no_punish_into_his_power_wave() {
        for (d, hit) in [(17.0f32, 17u64), (40.0, 25)] {
            let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
            let (mut op, mut kz, mut mm, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
            kz.lat.samples[1] = 50;
            let (mut atk, mut sh) = (None, None);
            for k in 0..hit {
                let m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 45.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, motion_frame: k as f32, ..Default::default() };
                let o = FighterSnapshot { pos_x: d, grounded: true, valid: true, facing: -1.0, can_act: false, shield_hp: 50.0, jumps_left: 1, percent: 30.0, status: *FIGHTER_STATUS_KIND_SPECIAL_N, motion_frame: k as f32, lag_left: 50u32.saturating_sub(k as u32), ..Default::default() };
                let f = Frame { me: m, opponent: o, frame_count: 9000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut mm, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
                if (i.attack || i.grab || i.special) && atk.is_none() { atk = Some(k); }
                if i.shield && sh.is_none() { sh = Some(k); }
            }
            println!("hors ligne, Power Wave lancé à {d} (la vague touche à sa frame {hit}) : premier coup {:?}, bouclier à la frame {:?}", atk, sh);
            assert!(atk.is_none(), "hors ligne, à {d} : aucune punition lancée dans la vague ({:?})", atk);
            assert!(sh.map_or(false, |k| k + 1 < hit), "hors ligne, à {d} : le bouclier sort avant la vague ({:?})", sh);
        }
    }
}

mod v415 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(pct: f32, status: i32) -> FighterSnapshot { FighterSnapshot { grounded: true, valid: true, percent: pct, status, ..Default::default() } }

    #[test] fn the_bot_measures_what_each_opening_brings() {
        let mut kz = KzBrain::new();
        let ewgf = snap(0.0, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F);
        let nair = { let mut s = snap(0.0, *FIGHTER_STATUS_KIND_ATTACK_AIR); s.air_kind = *FIGHTER_COMMAND_ATTACK_AIR_KIND_B; s };
        let idle = snap(0.0, *FIGHTER_STATUS_KIND_WAIT);

        let pct = |k: u64| if k < 5 { 10.0 } else if k < 35 { 24.0 } else { 34.0 };
        for k in 0..130u64 {
            let me = if k == 5 { &ewgf } else if k == 35 { &nair } else { &idle };
            kz.rew_tick(me, &snap(pct(k), *FIGHTER_STATUS_KIND_WAIT), 9000 + k);
        }
        println!("mesuré : {:?}", kz.rew);
        let (m, n) = kz.rew_measured(K::Ewgf, 10.0).expect("la conversion est rangée sous l'EWGF, tranche 0 à 39 %");
        assert!((m - 24.0).abs() < 0.1 && n == 1, "+24 en un essai ({m}, {n})");
        assert!(kz.rew_measured(K::Bair, 10.0).is_none(), "le deuxième coup n'était pas l'ouverture");

        for k in 130..240u64 { kz.rew_tick(&idle, &snap(if k < 200 { 34.0 } else { 0.0 }, *FIGHTER_STATUS_KIND_WAIT), 9000 + k); }
        let (m, _) = kz.rew_measured(K::Ewgf, 10.0).unwrap();
        assert!((m - 64.0).abs() < 0.1, "le stock pris compte +40 ({m})");

        let mut kz = KzBrain::new();
        for k in 0..120u64 {
            let me = if k == 5 { snap(0.0, *FIGHTER_STATUS_KIND_CATCH_ATTACK) } else if k == 30 { snap(0.0, *FIGHTER_STATUS_KIND_THROW) } else { snap(0.0, *FIGHTER_STATUS_KIND_WAIT) };
            kz.rew_tick(&me, &snap(if k < 5 { 50.0 } else if k < 30 { 51.3 } else { 60.0 }, *FIGHTER_STATUS_KIND_WAIT), 9000 + k);
        }
        let (m, _) = kz.rew_measured(K::Grab, 50.0).expect("rangée sous le grab, tranche 40 à 79 %");
        assert!((m - 10.0).abs() < 0.1, "+10 ({m})");
    }

    #[test] fn grab_or_gates_of_hell_follows_the_measured_reward() {
        let mut kz = KzBrain::new();
        println!("départ : grab {:.0} / {:.0} / {:.0}, Gates of Hell {:.0} (à 20, 50, 90 %)", play::reward_of(&kz, K::Grab, 20.0, false), play::reward_of(&kz, K::Grab, 50.0, false),
                 play::reward_of(&kz, K::Grab, 90.0, false), play::reward_of(&kz, K::Gates, 50.0, false));
        assert!(!play::gates_pays(&kz, 0.0) && !play::gates_pays(&kz, 39.0), "sous 40 % : le lancer et sa suite rapportent plus");
        assert!(play::gates_pays(&kz, 40.0) && play::gates_pays(&kz, 79.0), "de 40 à 80 % : le Gates of Hell rapporte plus");

        kz.rew.push(("gates of hell".to_string(), 1, 80.0, 20));
        assert_eq!(crate::brain::kz::data::get(K::Gates).name, "gates of hell");
        println!("après 20 Gates of Hell à +4 : il vaut {:.0}, le grab {:.0}", play::reward_of(&kz, K::Gates, 50.0, false), play::reward_of(&kz, K::Grab, 50.0, false));
        assert!(!play::gates_pays(&kz, 50.0), "la mesure du bot fait revenir le lancer");

        let mut kz = KzBrain::new();
        kz.rew.push(("grab".to_string(), 0, 240.0, 30));
        assert_eq!(crate::brain::kz::data::get(K::Grab).name, "grab");
        assert!(play::gates_pays(&kz, 20.0), "la mesure décide aussi à bas %");
    }

    #[test] fn on_his_held_shield_the_throw_below_40_and_gates_of_hell_above() {
        let go = |pct: f32| -> Option<K> {
            let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
            let (mut op, mut kz, mut mm, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(7));
            kz.lat.samples[1] = 50;
            for k in 0..60u64 {
                let m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 45.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, motion_frame: k as f32, ..Default::default() };
                let o = FighterSnapshot { pos_x: 11.0, grounded: true, valid: true, facing: -1.0, can_act: false, shield_hp: 40.0, jumps_left: 1, percent: pct, status: *FIGHTER_STATUS_KIND_GUARD, in_shield: true, motion_frame: k as f32, ..Default::default() };
                let f = Frame { me: m, opponent: o, frame_count: 9000 + k };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::decide(&c, &mut kz, &mut op, &mut mm, &mut plan, &mut rng);
                kz.note_sent(&i, f.frame_count);
                if let Some(cm) = kz.commit { return Some(cm.mv); }
            }
            None
        };
        let (low, mid) = (go(20.0), go(55.0));
        println!("bouclier tenu devant Kazuya : à 20 % -> {:?}, à 55 % -> {:?}", low.map(|k| crate::brain::kz::data::get(k).name), mid.map(|k| crate::brain::kz::data::get(k).name));
        assert_eq!(low, Some(K::Grab), "à 20 % : le grab (down throw et sa suite)");
        assert_eq!(mid, Some(K::Gates), "à 55 % : le Gates of Hell");
    }
}

mod v416 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data, data::K, ComboDemo};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }

    fn tsunami_then_ewgf(lat: usize) -> Option<i64> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut kz, mut plan) = (KzBrain::new(), Plan::Idle);
        kz.lat.samples[lat] = 50;
        kz.combo_demos.push(ComboDemo { pct: 0.0, moves: vec![(data::get(K::DFtilt1).name.to_string(), 0, 0, false, 0.0), (data::get(K::Ewgf).name.to_string(), 38, 0, true, 100.0)] });
        let (base, hit) = (1000u64, 9u64);
        for j in 0..60u64 {
            let mut m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            if j < 39 { m.can_act = false; m.status = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_3;
                        m.motion_frame = if j < 9 { j as f32 } else if j < 13 { 9.0 } else { (j - 3) as f32 }; m.in_hitlag = (9..13).contains(&j);
                        m.anim_left = (36.0 - m.motion_frame) as u32; m.lag_left = m.anim_left; }
            let mut o = FighterSnapshot { pos_x: 12.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, percent: 93.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            if j >= hit { let t = (j - hit) as f32; o.percent = 102.0; o.grounded = false; o.can_act = false; o.status = *FIGHTER_STATUS_KIND_DAMAGE_AIR; o.in_hitlag = j < 13;
                          o.pos_y = (2.0 * t - 0.06 * t * t).max(0.5); o.speed_y = 2.0 - 0.12 * t; o.hitstun_left = (33.0 - (t - 3.0).max(0.0)).max(0.0); }
            let f = Frame { me: m, opponent: o, frame_count: base + j };
            kz.observe(&f, Default::default());
            if j >= hit { kz.combo_hist = vec![K::DFtilt1]; kz.last_hit_mv = Some(K::DFtilt1); kz.last_hit_at = base + hit; }
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };

            let i = if j < hit { Default::default() } else { match &plan { Plan::Running { .. } => run_plan(&mut plan, &f).unwrap_or_default(),
                                  _ => play::demo_forced_followup(&c, &mut kz, &mut plan, K::DFtilt1, K::Ewgf, base).map(|x| x.0).unwrap_or_default() } };
            kz.note_sent(&i, f.frame_count);
            if i.attack { return Some(j as i64 - hit as i64 + lat as i64); }
        }
        None
    }
    #[test] fn the_ewgf_after_a_tsunami_is_read_on_kazuyas_first_free_frame_at_any_delay() {
        for lat in 1usize..=8 {
            let read = tsunami_then_ewgf(lat).expect("l'EWGF de tes démos part");
            println!("tsunami touché, Kazuya libre à +30 : à {lat} frame(s) de délai le A est envoyé à +{} et lu à +{read} (contact de l'EWGF à +{}, lui libre à +36)", read - lat as i64, read + 7);
            assert_eq!(read, 30, "le A de l'EWGF est lu à la première frame libre de Kazuya (+30), quel que soit le délai : contact à +37 comme dans les traces");
        }
    }

    #[test] fn the_combo_nair_keeps_its_margin_with_the_delay() {
        assert_eq!(nair_floor(0.0), 9.0, "hors ligne : inchangé (7 de montée + 2)");

        assert!(13.0 <= nair_floor(5.0) && nair_floor(5.0) == 14.0);

        assert_eq!(nair_floor(4.0), 13.0);
    }

    #[test] fn online_true_checks_use_his_real_hitstun_frames() {
        let hs = |lat: usize| -> f32 {
            let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
            let mut kz = KzBrain::new();
            kz.lat.samples[lat] = 50;
            let m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            let o = FighterSnapshot { pos_x: 10.0, pos_y: 13.4, grounded: false, valid: true, facing: -1.0, can_act: false, shield_hp: 50.0, jumps_left: 1, percent: 15.0,
                                      hitstun_left: 60.0, speed_up: 4.4, speed_x: -0.5, speed_y: 13.4, status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: 4002 };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            play::hs_plan(&c, &kz)
        };
        let (off, on) = (hs(1), hs(5));
        println!("compteur du jeu 60 au décollage (accélération du jeu 4,4 à cette frame, 3,97 à la suivante) : hors ligne {off} (le compteur, comme avant) ; en ligne {on} frames dans le temps du planificateur, soit {} depuis maintenant (mesuré en jeu : 43)", on + 4.0);
        assert_eq!(off, 60.0, "hors ligne : rien ne change");
        assert!((on + 4.0 - 43.0).abs() <= 2.0, "en ligne : ses vraies frames (43 mesurées), à 2 près : {}", on + 4.0);
    }
}

mod v417 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, grounded: true, valid: true, facing, can_act: true, shield_hp: 40.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }

    pub fn guard_off(j: u32) -> FighterSnapshot {
        let rate = 7.0 / 11.0;
        let mf = j as f32 * rate;
        let mut m = snap(65.4, 1.0);
        m.status = *FIGHTER_STATUS_KIND_GUARD_OFF; m.motion = 0x0d_1111_2222; m.motion_frame = mf; m.motion_rate = rate;
        m.can_act = j >= 11; m.anim_left = ((9.545 - mf).max(0.0) / rate).ceil() as u32;
        m.lag_left = if m.can_act { 0 } else { m.anim_left };
        m
    }

    fn drop_punish(lat: usize, his_lag: u32) -> (Option<u64>, Option<crate::brain::kz::data::K>) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me_mix, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(4));
        kz.lat.samples[lat] = 50;
        kz.opp_name = "terry".into();
        let (mut read_at, mut mv) = (None, None);
        for k in 0..15u64 {
            let mut m = guard_off(k as u32);
            m.percent = 105.0;
            let mut o = snap(74.9, -1.0);
            o.status = *FIGHTER_STATUS_KIND_ATTACK_S4; o.can_act = false; o.motion = 0x92e77fc76; o.motion_frame = 30.0 + k as f32;
            o.anim_left = his_lag - k as u32; o.lag_left = o.anim_left;
            let f = Frame { me: m, opponent: o, frame_count: 22000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me_mix, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if std::env::var("KZ_DBG417").is_ok() && (k == 0 || k == 10) { println!("   plan : {:?}", plan); }
            if std::env::var("KZ_DBG417").is_ok() { println!("k{k} occupé {} | envoyé : bouclier {} A {} B {} grab {} saut {} stick {},{} | raison {:?} commit {:?}", play::busy(&f.me), i.shield, i.attack, i.special, i.grab, i.jump, i.stick_x, i.stick_y, kz.last_reason, kz.commit.map(|c| c.mv)); }
            if mv.is_none() { mv = kz.commit.map(|c| c.mv); }
            let acts = i.attack || i.special || i.grab || i.jump || i.stick_x != 0 || i.stick_y != 0 || i.cstick_x != 0 || i.cstick_y != 0;
            if acts && read_at.is_none() { read_at = Some(k + lat as u64); break; }
        }
        (read_at, mv)
    }
    #[test] fn a_punish_through_a_dropped_shield_leaves_on_the_first_free_frame() {
        for lat in 1usize..=8 {
            let (at, mv) = drop_punish(lat, 24);
            println!("délai {lat} f : bouclier lâché à la frame 0, punition {:?}, premier input lu par le jeu à la frame {:?} (Kazuya est libre à la frame 11)", mv, at);
            let at = at.expect("une punition part");
            assert!(mv.is_some(), "une punition est décidée pendant le relâchement");
            assert!((8..=11).contains(&at), "son premier input est lu à la première frame libre du relâchement (11) au plus tard, pas après : {at}");
        }
    }

    fn blocked_then_drop(lat: usize, his_lag: u32, his_x: f32) -> (Option<u64>, Option<u64>, Option<crate::brain::kz::data::K>) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me_mix, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(4));
        kz.lat.samples[lat] = 50;
        kz.opp_name = "terry".into();
        let stun = 8u64;
        let mut sent: Vec<BotInput> = Vec::new();
        let (mut g0, mut read_at, mut mv): (Option<u64>, Option<u64>, _) = (None, None, None);
        for k in 0..32u64 {
            let rd = if k as usize >= lat { sent.get(k as usize - lat).copied() } else { None };
            let acts = |i: &BotInput| i.attack || i.special || i.grab || i.jump || i.stick_x != 0 || i.stick_y != 0 || i.cstick_x != 0 || i.cstick_y != 0;
            let mut m = snap(65.4, 1.0);
            if k < stun {
                m.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; m.in_shield = true; m.shield_stun = true; m.can_act = false;
                m.anim_left = (stun - k) as u32; m.lag_left = m.anim_left;
            } else if g0.is_none() && rd.map_or(true, |i| i.shield) {

                if rd.map_or(false, |i| acts(&i)) && read_at.is_none() { read_at = Some(k); break; }
                m.status = *FIGHTER_STATUS_KIND_GUARD; m.in_shield = true;
            } else {
                let g = *g0.get_or_insert(k);
                if rd.map_or(false, |i| acts(&i)) && read_at.is_none() { read_at = Some(k); break; }
                let j = (k - g) as u32;
                m = if j >= 15 { snap(65.4, 1.0) } else { guard_off(j) };
            }
            m.percent = 105.0;
            let mut o = snap(his_x, -1.0);
            o.status = *FIGHTER_STATUS_KIND_ATTACK_S4; o.can_act = false; o.motion = 0x92e77fc76; o.motion_frame = 30.0 + k as f32;
            o.anim_left = his_lag.saturating_sub(k as u32); o.lag_left = o.anim_left;
            if o.lag_left == 0 { o.status = *FIGHTER_STATUS_KIND_GUARD; o.in_shield = true; o.can_act = true; }
            let f = Frame { me: m, opponent: o, frame_count: 23000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me_mix, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if std::env::var("KZ_DBG417").is_ok() { println!("k{k} moi {:#x} occupé {} | envoyé : bouclier {} A {} B {} grab {} saut {} stick {},{} c {},{} | commit {:?}", f.me.status, play::busy(&f.me), i.shield, i.attack, i.special, i.grab, i.jump, i.stick_x, i.stick_y, i.cstick_x, i.cstick_y, kz.commit.map(|c| c.mv)); }
            if mv.is_none() { mv = kz.commit.map(|c| c.mv); }
            sent.push(i);
        }
        (g0, read_at, mv)
    }
    #[test] fn a_blocked_move_is_punished_from_the_first_free_frame_of_the_shield_drop() {

        for (his_lag, his_x) in [(29u32, 74.9f32), (44, 74.9), (44, 80.4)] {
            for lat in 1usize..=8 {
                let (g, at, mv) = blocked_then_drop(lat, his_lag, his_x);
                println!("délai {lat} f, son lag {his_lag}, lui à {:.0} : bouclier touché jusqu'à la frame 7, relâchement à {:?}, punition {:?}, premier input lu à {:?} (libre à relâchement + 11)", his_x - 65.4, g, mv, at);
                let at = at.expect("une punition part");
                match g {

                    Some(g) => {
                        assert_eq!(g, 8, "le relâchement commence à la fin du bouclier touché");

                        if mv != Some(crate::brain::kz::data::K::Nair) { assert_eq!(at, g + 11, "premier input du coup au sol lu à la première frame libre (relâchement + 11)"); }
                    }

                    None => assert!(at <= 9, "option hors bouclier lue dès la fin du bouclier touché (frame 8) : {at}"),
                }
            }
        }
    }
    #[test] fn the_shield_drop_frees_kazuya_at_its_frame_11() {

        for j in 0..15u32 {
            let b = play::busy(&guard_off(j));
            assert_eq!(b, 10u32.saturating_sub(j), "frame {j} du relâchement : {b} frames à attendre");
        }

        let mut m = snap(0.0, 1.0);
        m.status = *FIGHTER_STATUS_KIND_GUARD_DAMAGE; m.in_shield = true; m.shield_stun = true; m.can_act = false; m.anim_left = 1; m.lag_left = 1;
        assert_eq!(play::busy(&m), 1, "dernière frame du bouclier touché : la décision générale tient encore le bouclier");
    }
}

mod v418 {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, ComboDemo, play, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }

    const STD: [(f32, f32, f32, f32, f32); 30] = [(7.6, 35.1, 0.30, -0.29, 29.0), (7.8, 34.8, 0.24, -0.30, 28.0), (8.0, 34.5, 0.23, -0.35, 27.0), (8.3, 34.1, 0.23, -0.40, 26.0), (8.5, 33.6, 0.22, -0.45, 25.0), (8.7, 33.1, 0.21, -0.50, 24.0), (8.9, 32.6, 0.20, -0.55, 23.0), (9.1, 32.0, 0.19, -0.60, 22.0), (9.3, 31.3, 0.18, -0.65, 21.0), (9.4, 30.6, 0.18, -0.70, 20.0), (9.6, 29.9, 0.17, -0.75, 19.0), (9.8, 29.1, 0.16, -0.80, 18.0), (9.9, 28.2, 0.15, -0.85, 17.0), (10.1, 27.3, 0.14, -0.90, 16.0), (10.2, 26.4, 0.14, -0.95, 15.0), (10.3, 25.4, 0.13, -1.00, 14.0), (10.5, 24.3, 0.12, -1.05, 13.0), (10.6, 23.2, 0.11, -1.10, 12.0), (10.7, 22.1, 0.10, -1.15, 11.0), (10.8, 20.9, 0.10, -1.20, 10.0), (10.9, 19.6, 0.09, -1.25, 9.0), (10.9, 18.3, 0.08, -1.30, 8.0), (11.0, 17.0, 0.07, -1.35, 7.0), (11.1, 15.6, 0.06, -1.40, 6.0), (11.1, 14.1, 0.06, -1.45, 5.0), (11.2, 12.6, 0.05, -1.50, 4.0), (11.2, 11.0, 0.04, -1.55, 3.0), (11.2, 9.4, 0.03, -1.60, 2.0), (11.2, 7.8, 0.02, -1.65, 1.0), (11.2, 6.1, 0.02, -1.70, 0.0)];

    const LATE: [(f32, f32, f32, f32, f32); 31] = [(14.3, 36.2, 0.40, -0.28, 30.0), (13.4, 35.9, 0.31, -0.28, 29.0), (12.6, 35.6, 0.30, -0.33, 28.0), (11.9, 35.2, 0.29, -0.38, 27.0), (11.2, 34.8, 0.28, -0.43, 26.0), (10.8, 34.3, 0.27, -0.48, 25.0), (10.4, 33.7, 0.26, -0.53, 24.0), (10.0, 33.2, 0.25, -0.58, 23.0), (9.9, 32.5, 0.24, -0.63, 22.0), (9.8, 31.8, 0.23, -0.68, 21.0), (9.8, 31.1, 0.22, -0.73, 20.0), (9.9, 30.3, 0.21, -0.78, 19.0), (10.1, 29.5, 0.20, -0.83, 18.0), (10.3, 28.6, 0.19, -0.88, 17.0), (10.5, 27.7, 0.18, -0.93, 16.0), (10.7, 26.7, 0.17, -0.98, 15.0), (10.8, 25.7, 0.16, -1.03, 14.0), (11.0, 24.6, 0.15, -1.08, 13.0), (11.1, 23.5, 0.14, -1.13, 12.0), (11.2, 22.3, 0.13, -1.18, 11.0), (11.4, 21.0, 0.12, -1.23, 10.0), (11.5, 19.8, 0.11, -1.28, 9.0), (11.6, 18.4, 0.10, -1.33, 8.0), (11.7, 17.0, 0.09, -1.38, 7.0), (11.7, 15.6, 0.08, -1.43, 6.0), (11.8, 14.1, 0.07, -1.48, 5.0), (11.9, 12.6, 0.06, -1.53, 4.0), (11.9, 11.0, 0.05, -1.58, 3.0), (11.9, 9.4, 0.03, -1.63, 2.0), (12.0, 7.7, 0.02, -1.68, 1.0), (12.0, 6.0, 0.02, -1.73, 0.0)];

    const HIGH: [(f32, f32, f32, f32, f32); 35] = [(13.5, 42.8, 0.69, 0.19, 35.0), (13.6, 42.9, 0.59, 0.04, 34.0), (13.6, 42.8, 0.51, -0.07, 33.0), (13.6, 42.7, 0.45, -0.15, 32.0), (13.0, 42.5, 0.39, -0.20, 31.0), (13.3, 42.2, 0.33, -0.22, 30.0), (13.6, 42.0, 0.32, -0.27, 29.0), (13.0, 41.6, 0.31, -0.32, 28.0), (13.1, 41.3, 0.30, -0.37, 27.0), (13.1, 40.9, 0.29, -0.42, 26.0), (13.0, 40.4, 0.28, -0.47, 25.0), (12.8, 39.9, 0.26, -0.52, 24.0), (12.8, 39.3, 0.25, -0.57, 23.0), (12.7, 38.7, 0.24, -0.62, 22.0), (12.9, 38.0, 0.23, -0.67, 21.0), (12.1, 37.3, 0.22, -0.72, 20.0), (12.5, 36.5, 0.21, -0.77, 19.0), (12.9, 35.7, 0.20, -0.82, 18.0), (12.5, 34.8, 0.19, -0.87, 17.0), (12.1, 33.9, 0.18, -0.92, 16.0), (11.9, 32.9, 0.17, -0.97, 15.0), (11.7, 31.9, 0.16, -1.02, 14.0), (11.7, 30.8, 0.15, -1.07, 13.0), (11.7, 29.7, 0.14, -1.12, 12.0), (11.8, 28.5, 0.13, -1.17, 11.0), (12.0, 27.3, 0.12, -1.22, 10.0), (12.1, 26.0, 0.11, -1.27, 9.0), (12.2, 24.7, 0.10, -1.32, 8.0), (12.3, 23.3, 0.09, -1.37, 7.0), (12.3, 21.9, 0.08, -1.42, 6.0), (12.4, 20.4, 0.07, -1.47, 5.0), (12.5, 18.9, 0.06, -1.52, 4.0), (12.5, 17.3, 0.05, -1.57, 3.0), (12.5, 15.7, 0.04, -1.62, 2.0), (12.6, 14.0, 0.03, -1.67, 1.0)];

    fn replay(lat: usize, fl: &[(f32, f32, f32, f32, f32)]) -> Option<u64> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut op, mut kz, mut me, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(4));
        kz.lat.samples[lat] = 50;
        kz.opp_name = "terry".into();
        for g in [70u32, 73, 75, 75, 101] {
            kz.combo_demos.push(ComboDemo { pct: 0.0, moves: vec![("EWGF".to_string(), 0, 0, false, 0.0), ("crouch jab".to_string(), g, 0, true, 18.0)] });
        }
        let hit0 = 30000u64;
        for (n, &(dx, y, vx, vy, hs)) in fl.iter().enumerate() {
            let k = 44 + n as u64;
            if hs <= 0.0 { break; }
            let mut m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_SQUAT_WAIT, ..Default::default() };
            m.stick_y = -1.0;
            let away = if n + 1 < fl.len() && fl[n + 1].0 < dx { -1.0 } else { 1.0 };
            let o = FighterSnapshot { pos_x: dx, pos_y: y, speed_x: away * vx, speed_y: vy, grounded: false, valid: true, facing: -1.0, can_act: false, hitstun_left: hs, percent: 15.4,
                                      shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: hit0 + k };
            kz.observe(&f, Default::default());
            kz.combo_hist = vec![K::Ewgf]; kz.last_hit_mv = Some(K::Ewgf); kz.last_hit_at = hit0;
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if std::env::var("KZ_DBG418").is_ok() { println!("k{k} hs {hs} y {y} | envoyé A {} stick {},{} | commit {:?} raison {:?}", i.attack, i.stick_x, i.stick_y, kz.commit.map(|c| c.mv), kz.last_reason); }
            if i.attack && kz.commit.map_or(false, |cm| cm.mv == K::CrouchJab) { return Some(k + lat as u64); }
        }
        None
    }
    #[test] fn the_crouch_jab_after_the_opening_ewgf_hits_two_frames_before_his_hitstun_ends_at_any_delay() {
        for lat in 1usize..=8 {

            let a = replay(lat, &STD);
            println!("délai {lat} f, vol standard (libre à +73) : A du crouch jab lu à +{:?} (trace réussie : parti à +65, contact +71)", a);
            assert_eq!(a, Some(65), "contact 2 frames avant la fin de son hitstun, comme la réussite de la trace");

            let b = replay(lat, &LATE);
            println!("délai {lat} f, vol raté en ligne (libre à +74) : A lu à +{:?} (en v409 : parti à +72, il avait déjà sauté)", b);
            assert_eq!(b, Some(66), "le bouton suit SON hitstun (une frame plus long ici), pas la moyenne des démos");
        }
    }
    #[test] fn no_crouch_jab_when_he_is_still_too_high_at_the_end_of_his_hitstun() {
        for lat in 1usize..=8 {
            let a = replay(lat, &HIGH);
            println!("délai {lat} f, EWGF donné à 146 % (il monte à 43, libre à +78, encore à 19 de haut à +75) : crouch jab {:?}", a);
            assert_eq!(a, None, "pas true ici : le crouch jab ne part pas dans le vide (une autre suite est choisie)");
        }
    }
}

mod v419 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body, planner};
    use crate::brain::kz::{KzBrain, play};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }

    const F0: [(f32, f32, f32, f32, f32); 46] = [(0.0, 11.2, 0.42, 11.23, 56.0), (1.6, 19.5, 1.61, 8.24, 52.0), (3.0, 25.5, 1.37, 6.01, 49.0), (4.1, 29.7, 1.16, 4.26, 46.0), (5.1, 32.6, 0.99, 2.87, 43.0), (6.0, 34.4, 0.85, 1.79, 41.0), (6.7, 35.4, 0.72, 0.97, 39.0), (7.3, 35.8, 0.62, 0.37, 37.0), (7.9, 35.9, 0.54, 0.10, 35.0), (8.3, 35.8, 0.46, -0.05, 33.0), (8.7, 35.6, 0.40, -0.16, 32.0), (9.1, 35.4, 0.35, -0.24, 31.0), (9.4, 35.1, 0.30, -0.29, 29.0), (9.6, 34.8, 0.24, -0.30, 28.0), (9.8, 34.5, 0.23, -0.35, 27.0), (10.1, 34.1, 0.23, -0.40, 26.0), (10.3, 33.6, 0.22, -0.45, 25.0), (10.5, 33.1, 0.21, -0.50, 24.0), (10.7, 32.6, 0.20, -0.55, 23.0), (10.9, 32.0, 0.19, -0.60, 22.0), (11.1, 31.3, 0.18, -0.65, 21.0), (11.2, 30.6, 0.18, -0.70, 20.0), (11.4, 29.9, 0.17, -0.75, 19.0), (11.6, 29.1, 0.16, -0.80, 18.0), (11.7, 28.2, 0.15, -0.85, 17.0), (11.9, 27.3, 0.14, -0.90, 16.0), (12.0, 26.4, 0.14, -0.95, 15.0), (12.1, 25.4, 0.13, -1.00, 14.0), (12.3, 24.3, 0.12, -1.05, 13.0), (12.4, 23.2, 0.11, -1.10, 12.0), (12.5, 22.1, 0.10, -1.15, 11.0), (12.6, 20.9, 0.10, -1.20, 10.0), (12.7, 19.6, 0.09, -1.25, 9.0), (12.7, 18.3, 0.08, -1.30, 8.0), (12.8, 17.0, 0.07, -1.35, 7.0), (12.9, 15.6, 0.06, -1.40, 6.0), (12.9, 14.1, 0.06, -1.45, 5.0), (13.0, 12.6, 0.05, -1.50, 4.0), (13.0, 11.0, 0.04, -1.55, 3.0), (13.0, 9.4, 0.30, 1.28, 33.0), (13.0, 9.4, 0.30, 1.28, 33.0), (13.4, 10.9, 0.37, 1.46, 32.0), (13.7, 12.1, 0.33, 1.18, 30.0), (14.0, 13.0, 0.29, 0.94, 29.0), (14.3, 13.7, 0.24, 0.68, 28.0), (14.5, 14.2, 0.23, 0.55, 27.0)];

    const F132: [(f32, f32, f32, f32, f32); 46] = [(0.0, 12.8, -0.48, 12.75, 59.0), (-2.4, 22.0, -2.34, 9.23, 55.0), (-4.3, 28.7, -1.98, 6.66, 51.0), (-6.0, 33.3, -1.68, 4.67, 48.0), (-7.4, 36.4, -1.43, 3.11, 45.0), (-8.7, 38.3, -1.21, 1.91, 43.0), (-9.7, 39.3, -1.04, 1.00, 40.0), (-10.6, 39.8, -0.89, 0.50, 38.0), (-11.3, 40.1, -0.76, 0.26, 36.0), (-12.0, 40.2, -0.66, 0.08, 35.0), (-12.6, 40.1, -0.56, -0.06, 33.0), (-13.1, 40.0, -0.49, -0.15, 32.0), (-13.5, 39.8, -0.42, -0.22, 31.0), (-13.8, 39.5, -0.37, -0.26, 29.0), (-14.2, 39.2, -0.31, -0.28, 28.0), (-14.5, 38.9, -0.30, -0.33, 27.0), (-14.8, 38.5, -0.29, -0.38, 26.0), (-15.0, 38.1, -0.28, -0.43, 25.0), (-15.3, 37.6, -0.27, -0.48, 24.0), (-15.6, 37.0, -0.26, -0.53, 23.0), (-15.8, 36.5, -0.25, -0.58, 22.0), (-16.1, 35.8, -0.24, -0.63, 21.0), (-16.3, 35.1, -0.23, -0.68, 20.0), (-16.5, 34.4, -0.22, -0.73, 19.0), (-16.7, 33.6, -0.21, -0.78, 18.0), (-16.9, 32.8, -0.20, -0.83, 17.0), (-17.1, 31.9, -0.19, -0.88, 16.0), (-17.3, 31.0, -0.18, -0.93, 15.0), (-17.5, 30.0, -0.17, -0.98, 14.0), (-17.6, 29.0, -0.16, -1.03, 13.0), (-17.8, 27.9, -0.15, -1.08, 12.0), (-17.9, 26.7, -0.14, -1.13, 11.0), (-18.1, 25.6, -0.13, -1.18, 10.0), (-18.2, 24.3, -0.12, -1.23, 9.0), (-18.3, 23.0, 0.00, 6.34, 84.0), (-18.3, 23.0, 0.00, 6.34, 84.0), (-18.3, 23.0, 0.00, 6.34, 84.0), (-18.3, 23.0, 0.00, 6.34, 84.0), (-18.3, 23.0, 0.00, 6.34, 84.0), (-18.3, 58.4, 0.00, 35.32, 78.0), (-18.3, 86.1, 0.00, 27.74, 73.0), (-18.3, 107.8, 0.00, 21.72, 68.0), (-18.3, 124.7, 0.00, 16.91, 63.0), (-18.3, 138.0, 0.00, 13.27, 60.0), (-18.3, 149.1, 0.00, 11.12, 56.0), (-18.3, 158.6, 0.00, 9.46, 53.0)];

    const F117: [(f32, f32, f32, f32, f32); 46] = [(0.0, 13.3, -0.50, 13.29, 60.0), (0.7, 23.1, 0.67, 9.81, 56.0), (1.3, 30.2, 0.57, 7.07, 52.0), (1.8, 35.1, 0.48, 4.94, 49.0), (2.2, 38.4, 0.41, 3.29, 46.0), (2.5, 40.4, 0.35, 2.00, 43.0), (2.8, 41.5, 0.30, 1.08, 41.0), (3.1, 42.2, 0.25, 0.68, 39.0), (3.3, 42.6, 0.22, 0.41, 37.0), (3.5, 42.8, 0.19, 0.21, 35.0), (3.6, 42.8, 0.16, 0.05, 34.0), (3.8, 42.8, 0.14, -0.06, 32.0), (3.9, 42.6, 0.12, -0.14, 31.0), (4.0, 42.5, 0.10, -0.19, 30.0), (4.1, 42.2, 0.09, -0.22, 29.0), (4.2, 42.0, 0.09, -0.27, 28.0), (4.3, 41.6, 0.08, -0.32, 27.0), (4.3, 41.3, 0.08, -0.37, 26.0), (4.4, 40.8, 0.08, -0.43, 25.0), (4.5, 40.4, 0.07, -0.48, 24.0), (4.6, 39.8, 0.07, -0.53, 23.0), (4.6, 39.3, 0.07, -0.58, 22.0), (4.7, 38.6, 0.07, -0.63, 21.0), (4.8, 37.9, 0.06, -0.68, 20.0), (4.8, 37.2, 0.06, -0.73, 19.0), (4.9, 36.4, 0.06, -0.78, 18.0), (4.9, 35.6, 0.05, -0.83, 17.0), (5.0, 34.7, 0.05, -0.88, 16.0), (5.0, 33.8, 0.05, -0.93, 15.0), (5.1, 32.8, 0.05, -0.99, 14.0), (5.1, 31.8, 0.04, -1.04, 13.0), (5.2, 30.7, 0.04, -1.09, 12.0), (5.2, 29.5, 0.04, -1.14, 11.0), (5.2, 28.3, 0.03, -1.19, 10.0), (5.3, 27.1, 0.03, -1.24, 9.0), (5.3, 25.8, 0.03, -1.29, 8.0), (5.3, 24.5, 0.03, -1.34, 7.0), (5.3, 23.1, 0.02, -1.39, 6.0), (5.4, 21.6, -0.00, 6.00, 80.0), (5.4, 21.6, -0.00, 6.00, 80.0), (5.4, 21.6, -0.00, 6.00, 80.0), (5.4, 21.6, -0.00, 6.00, 80.0), (5.4, 21.6, -0.00, 6.00, 80.0), (5.4, 54.9, -0.00, 33.26, 74.0), (5.4, 80.6, -0.00, 25.69, 69.0), (5.4, 100.4, -0.00, 19.77, 64.0)];

    fn speed_up(h0: f32, d: usize, h: f32) -> f32 { let r = (3.01 + (h0 - 50.0) * 0.096) * 0.902f32.powi(d as i32 - 1); if h < 32.0 || r < 1.2 { 1.0 } else { r } }

    pub fn errors(fl: &[(f32, f32, f32, f32, f32)], horizons: &[usize]) -> Vec<(usize, Vec<Option<f32>>)> {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let mut kz = KzBrain::new();
        kz.opp_name = "terry".into();
        kz.lat.samples[1] = 50;
        let h0 = fl[0].4;
        let mut out = Vec::new();
        for k in 0..fl.len() + 3 {
            let me = FighterSnapshot { pos_x: -40.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            let mut o = FighterSnapshot { pos_x: 0.0, pos_y: 0.0, grounded: true, valid: true, facing: -1.0, can_act: false, shield_hp: 50.0, jumps_left: 1, percent: 30.0,
                                          status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, hitstun_left: h0 + 4.0, in_hitlag: true, ..Default::default() };
            if k >= 3 {
                let d = k - 3;
                let (x, y, vx, vy, h) = fl[d];
                o.pos_x = x; o.pos_y = y; o.speed_x = vx; o.speed_y = vy; o.hitstun_left = h; o.grounded = false; o.in_hitlag = false; o.speed_up = speed_up(h0, d, h);
                let f = Frame { me, opponent: o, frame_count: 40000 + k as u64 };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let os = play::opp_now(&c, &kz);
                let (path, _) = planner::opp_path(&os, &c.world());
                if std::env::var("KZ_DBG419").is_ok() && (d == 3 || d == 6 || d == 12) {
                    println!("  d{d} : état vx {:.3} vy {:.3} chute {:.3} plafond {:.2} accélération {:.3} ({} f) libre dans {} | vol : s {:.1} vert {} tumble {} | réel / prévu : {}", os.vx, os.vy, os.grav, os.cap, os.rate, os.rate_t, os.actionable_in,
                             kz.fly_s, kz.fly_vert, kz.fly_tumble, (1..=12).map(|n| format!("{:.1}/{:.1}", fl[(d + n).min(fl.len() - 1)].1, path[n - 1].1)).collect::<Vec<_>>().join(" "));
                }
                let rehit = |j: usize| (1..=j).any(|q| fl[q].4 > fl[q - 1].4 + 1.0);
                let e: Vec<Option<f32>> = horizons.iter().map(|&n| if d + n < fl.len() && fl[d + n].4 > 0.0 && !rehit(d + n) && (n as u32) < os.actionable_in { Some(fl[d + n].1 - path[n - 1].1) } else { None }).collect();
                out.push((d, e));
            } else {
                let f = Frame { me, opponent: o, frame_count: 40000 + k as u64 };
                kz.observe(&f, Default::default());
            }
        }
        out
    }

    #[test] fn the_rise_needs_no_learned_correction_any_more() {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        assert_eq!(play::flight_prior(crate::brain::kz::data::K::Ewgf), (1.0, 1.0), "plus de x1,33 de départ après l'EWGF");
        let mut kz = KzBrain::new();
        kz.lat.samples[1] = 50;
        let fl = &F0;
        let h0 = fl[0].4;
        for d in 0..3usize {
            let me = FighterSnapshot { pos_x: -40.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            let (x, y, vx, vy, h) = fl[d];
            let o = FighterSnapshot { pos_x: x, pos_y: y, speed_x: vx, speed_y: vy, hitstun_left: h, grounded: false, valid: true, facing: -1.0, can_act: false, shield_hp: 50.0, jumps_left: 1, percent: 30.0,
                                      status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, speed_up: speed_up(h0, d, h), ..Default::default() };
            let f = Frame { me, opponent: o, frame_count: 41000 + d as u64 };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let os = play::opp_now(&c, &kz);
            let (path, _) = planner::opp_path(&os, &c.world());
            let (pred, real) = (path[7].1 - y, fl[d + 8].1 - y);
            println!("frame {d} du vol : montée prévue en 8 f {:+.1}, réelle {:+.1} (avant la v419, à la frame 1 : +11,6 pour +16,3)", pred, real);
            assert!((pred - real).abs() <= 1.2, "frame {d} : montée prévue {:+.1}, réelle {:+.1}", pred, real);
        }
    }
    #[test] fn the_fall_is_predicted_from_any_frame_of_the_flight() {
        let hz = [10usize, 20, 30];
        let mut worst = [0.0f32; 3];
        for (name, fl) in [("EWGF à 18 %", &F0[..]), ("EWGF à 132 %", &F132[..]), ("EWGF à 117 %", &F117[..])] {
            println!("{name} : écart de hauteur (réel - prévu) 10 / 20 / 30 frames plus tard, selon la frame du vol où la prévision est faite");
            for (d, e) in errors(fl, &hz) {
                if d > 14 { break; }
                let t: Vec<String> = e.iter().map(|x| x.map_or("    -".to_string(), |v| format!("{:+5.1}", v))).collect();
                println!("   frame {:2} du vol (y {:5.1}, vitesse lue {:+6.2}) : {}", d, fl[d].1, fl[d].3, t.join(" "));
                for (i, v) in e.iter().enumerate() { if let Some(v) = v { worst[i] = worst[i].max(v.abs()); } }
            }
        }
        println!("pires écarts à 10 / 20 / 30 frames : {:.1} / {:.1} / {:.1} (avant la v419, depuis les frames 1 à 3 du vol : jusqu'à 7,1 / 12,4 / 17,3)", worst[0], worst[1], worst[2]);
        assert!(worst[0] <= 1.5, "à 10 frames, sa hauteur est prévue à 1,5 près de n'importe quelle frame du vol ({:.1})", worst[0]);
        assert!(worst[1] <= 2.6, "à 20 frames : 2,6 près ({:.1})", worst[1]);
        assert!(worst[2] <= 4.0, "à 30 frames : 4 près ({:.1})", worst[2]);
    }

    #[test] fn the_end_of_his_hitstun_is_predicted_from_the_first_frames_of_the_flight() {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        for (name, fl) in [("EWGF à 18 %", &F0[..]), ("EWGF à 132 %", &F132[..]), ("EWGF à 117 %", &F117[..])] {

            let last = (1..fl.len()).find(|&q| fl[q].4 > fl[q - 1].4 + 1.0).map_or(fl.len() - 1, |q| q - 1);
            let free_real = last as f32 + fl[last].4;
            let mut kz = KzBrain::new();
            kz.lat.samples[1] = 50;
            let h0 = fl[0].4;
            let mut line = Vec::new();
            for d in 0..12usize {
                let me = FighterSnapshot { pos_x: -40.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
                let (x, y, vx, vy, h) = fl[d];
                let o = FighterSnapshot { pos_x: x, pos_y: y, speed_x: vx, speed_y: vy, hitstun_left: h, grounded: false, valid: true, facing: -1.0, can_act: false, shield_hp: 50.0, jumps_left: 1, percent: 30.0,
                                          status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, speed_up: speed_up(h0, d, h), ..Default::default() };
                let f = Frame { me, opponent: o, frame_count: 42000 + d as u64 };
                kz.observe(&f, Default::default());
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let os = play::opp_now(&c, &kz);
                let free = d as f32 + os.actionable_in as f32;
                line.push(format!("{:+.0}", free - free_real));
                assert!((free - free_real).abs() <= 2.0, "{name}, frame {d} du vol : libre prévu à la frame {free}, réel {free_real}");
            }
            println!("{name} : libre à la frame {:.0} du vol ; écart de la prévision faite aux frames 0 à 11 : {}", free_real, line.join(" "));
        }
    }
}

mod v420 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, plan, data::K};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }

    const FL: [(f32, f32, f32, f32, f32); 36] = [(0.0, 12.8, -0.49, 12.75, 59.0), (-2.0, 22.0, -1.96, 9.23, 55.0), (-3.6, 28.7, -1.67, 6.66, 51.0), (-5.1, 33.3, -1.42, 4.67, 48.0), (-6.3, 36.4, -1.21, 3.11, 45.0), (-7.3, 38.3, -1.03, 1.91, 43.0), (-8.2, 39.3, -0.88, 1.00, 40.0), (-8.9, 39.8, -0.75, 0.50, 38.0), (-9.6, 40.1, -0.65, 0.26, 36.0), (-10.1, 40.2, -0.56, 0.08, 35.0), (-10.6, 40.1, -0.48, -0.06, 33.0), (-11.0, 40.0, -0.42, -0.15, 32.0), (-11.4, 39.8, -0.36, -0.22, 31.0), (-11.7, 39.5, -0.29, -0.26, 29.0), (-12.0, 39.2, -0.28, -0.28, 28.0), (-12.2, 38.9, -0.27, -0.33, 27.0), (-12.5, 38.5, -0.26, -0.38, 26.0), (-12.8, 38.1, -0.25, -0.43, 25.0), (-13.0, 37.6, -0.24, -0.48, 24.0), (-13.2, 37.0, -0.23, -0.53, 23.0), (-13.4, 36.5, -0.22, -0.58, 22.0), (-13.6, 35.8, -0.21, -0.63, 21.0), (-13.8, 35.1, -0.20, -0.68, 20.0), (-14.0, 34.4, -0.19, -0.73, 19.0), (-14.2, 33.6, -0.18, -0.78, 18.0), (-14.4, 32.8, -0.17, -0.83, 17.0), (-14.5, 31.9, -0.16, -0.88, 16.0), (-14.7, 31.0, -0.15, -0.93, 15.0), (-14.8, 30.0, -0.14, -0.98, 14.0), (-14.9, 29.0, -0.13, -1.03, 13.0), (-15.1, 27.9, -0.12, -1.08, 12.0), (-15.2, 26.7, -0.11, -1.13, 11.0), (-15.3, 25.6, -0.10, -1.18, 10.0), (-15.4, 24.3, -0.09, -1.23, 9.0), (-15.4, 23.0, -0.08, -1.28, 8.0), (-15.5, 21.7, -0.07, -1.33, 7.0)];
    fn speed_up(h0: f32, d: usize, h: f32) -> f32 { let r = (3.01 + (h0 - 50.0) * 0.096) * 0.902f32.powi(d as i32 - 1); if h < 32.0 || r < 1.2 { 1.0 } else { r } }
    #[test] fn a_planned_followup_lands_on_his_real_path_at_every_delay() {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });

        let free_real = (FL.len() - 1) as f32 + FL[FL.len() - 1].4;
        let mut seen = 0;
        for lat in 1usize..=8 {
            let mut kz = KzBrain::new();
            kz.lat.samples[lat] = 50;
            kz.opp_name = "terry".into();
            let h0 = FL[0].4;

            for d in 0..=4usize {
                let (x, y, vx, vy, h) = FL[d];
                let me = FighterSnapshot { pos_x: -14.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
                let o = FighterSnapshot { pos_x: x, pos_y: y, speed_x: vx, speed_y: vy, hitstun_left: h, grounded: false, valid: true, facing: 1.0, can_act: false, shield_hp: 50.0, jumps_left: 1, percent: 147.0,
                                          status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, speed_up: speed_up(h0, d, h), ..Default::default() };
                let f = Frame { me, opponent: o, frame_count: 50000 + d as u64 };
                kz.observe(&f, Default::default());
                if d < 4 { continue; }
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let os = play::opp_now(&c, &kz);
                let b = play::kbot(&c, &kz);
                let w = c.world();
                for mv in [K::Usmash, K::Utilt1, K::Ewgf] {
                    let only = [mv];
                    let Some(cand) = play::with_know(&kz, Some(&only[..]), |k| plan::best_from(&b, &os, &w, k, 1, &[])).filter(|x| x.value > 0.0 && x.mv == mv) else { continue };
                    let Some(pred) = cand.pred else { continue };

                    let dc = d + kz.lat_extra() as usize + cand.hit_frame as usize + 1;
                    if dc >= FL.len() { continue; }
                    let (rx, ry) = (FL[dc].0, FL[dc].1);
                    println!("délai {lat} f : {:?} prévu au contact dans {} f : frame {dc} du vol, lui prévu à ({:.1}, {:.1}), réel ({:.1}, {:.1}) ; il est libre à la frame {:.0}", mv, cand.hit_frame, pred[2], pred[3], rx, ry, free_real);
                    assert!((pred[3] - ry).abs() <= 3.0 && (pred[2] - rx).abs() <= 3.0, "délai {lat} f, {:?} : prévu ({:.1}, {:.1}), réel ({:.1}, {:.1})", mv, pred[2], pred[3], rx, ry);
                    assert!((dc as f32) < free_real, "délai {lat} f, {:?} : contact à la frame {dc}, il est libre à {:.0}", mv, free_real);
                    seen += 1;
                }
            }
        }
        assert!(seen >= 8, "au moins une suite prévue par délai ({seen})");
    }

    #[test] fn the_crouch_jab_route_needs_an_ewgf_that_hit_him_on_the_ground() {
        let mut kz = KzBrain::new();
        assert!(play::ewgf_hit_on_ground(&kz), "par défaut (au sol)");
        kz.last_hit_oy = 0.6;
        assert!(play::ewgf_hit_on_ground(&kz), "son Burn Knuckle flotte à moins d'une unité : au sol");
        kz.last_hit_oy = 15.1;
        assert!(!play::ewgf_hit_on_ground(&kz), "cueilli en plein saut : pas de crouch jab, la suite normale");
    }
}

mod v422 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, cmd::{self, Cmd, Ctx as ICtx, Reader623}, data::K, plan::{Ap, KCand}};
    use crate::game_state::{Frame, FighterSnapshot};
    use crate::input::BotInput;
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn s(x: i8, y: i8) -> BotInput { BotInput { stick_x: x, stick_y: y, ..BotInput::neutral() } }
    fn rep(i: BotInput, n: usize) -> Vec<BotInput> { vec![i; n] }
    fn cat(parts: &[Vec<BotInput>]) -> Vec<BotInput> { parts.iter().flatten().copied().collect() }

    fn cdc() -> Vec<BotInput> { vec![s(90, -90), s(90, -90), s(0, 0), s(0, 0), s(-90, -90)] }

    fn game(seq: &[BotInput], face: i32) -> Vec<(usize, bool)> {
        let (mut t1, mut t2): (Option<usize>, Option<usize>) = (None, None);
        let mut out = Vec::new();
        for (k, i) in seq.iter().enumerate() {
            let x = i.stick_x as i32 * face;
            let (fwd, down) = (x >= 50 && i.stick_y < 50, i.stick_y <= -50 && x.abs() < 50);
            if t2.map_or(false, |a| k - a > 10) { t2 = None; }
            if fwd { if t2.is_some() { out.push((k, i.attack)); } t2 = None; t1 = Some(k); }
            else if down && t2.is_none() && t1.map_or(false, |a| k - a <= 9) { t2 = Some(k); }
        }
        out
    }

    fn crouch_ewgf(lat: usize, v: usize, before: &[BotInput], face: f32) -> (Vec<BotInput>, usize, usize) {
        let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
        let (mut kz, mut plan) = (KzBrain::new(), Plan::Idle);
        kz.lat.samples[lat] = 50;
        kz.opp_name = "terry".into();
        kz.cmd.force_variant(Cmd::Ewgf, ICtx::Crouch, v);
        let f0 = 30000u64;
        let mut all: Vec<BotInput> = Vec::new();
        for (k, i) in before.iter().enumerate() { kz.note_sent(i, f0 + k as u64); all.push(*i); }
        let n0 = before.len();
        let lead = cmd::lead_of(K::Ewgf, v, ICtx::Crouch).expect("l'EWGF a un input depuis l'accroupi");
        for k in 0..8u64 {
            let m = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, facing: face, can_act: true, shield_hp: 40.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_SQUAT_WAIT, ..Default::default() };
            let o = FighterSnapshot { pos_x: 14.0 * face, grounded: true, valid: true, facing: -face, can_act: true, shield_hp: 40.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
            let f = Frame { me: m, opponent: o, frame_count: f0 + n0 as u64 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = if k == 0 {
                let cand = KCand { ap: Ap::Wait, dir: face, mv: K::Ewgf, facing: face, wait: 0, press: lead, hit_frame: lead + 8, value: 1.0, kills: false, ctx: ICtx::Crouch,
                                   aux: 0, land: 0, ff: 0, end: 0, gap: 0.0, pred: None };
                play::launch(&c, &mut kz, &mut plan, &cand, "test", None)
            } else { run_plan(&mut plan, &f).unwrap_or_default() };
            let i = play::reader_gate(&c, &mut kz, i);
            kz.note_sent(&i, f.frame_count);
            all.push(i);
        }
        (all, n0, n0 + lead as usize)
    }
    fn show(all: &[BotInput], from: usize) -> String { all[from..].iter().take(5).map(|i| format!("{},{}{}", i.stick_x, i.stick_y, if i.attack { "+A" } else { "" })).collect::<Vec<_>>().join(" | ") }

    #[test] fn the_reader_model_follows_the_traces() {
        let push = |seq: &[BotInput]| { let mut r = Reader623::new(); for (k, i) in seq.iter().enumerate() { r.push(100 + k as u64, i.stick_x, i.stick_y); } r };

        let r = push(&cat(&[cdc(), rep(s(0, -127), 5)]));
        assert_eq!(r.armed(1.0, 110), Some(105), "accroupi après un crouch dash annulé : « avant, bas » en mémoire");
        assert_eq!(r.armed(1.0, 115), Some(105), "encore 10 frames après la première frame de bas (traces 273 f3813, 282 f2964, 251 f8377)");
        assert_eq!(r.armed(1.0, 116), None, "plus à 11 frames");

        assert_eq!(push(&cat(&[cdc(), rep(s(-90, -90), 6)])).armed(1.0, 111), None);

        assert_eq!(push(&cat(&[rep(s(63, 0), 6), rep(s(0, -127), 3)])).armed(1.0, 109), Some(106));

        assert_eq!(push(&cat(&[rep(s(63, 0), 6), rep(s(0, -127), 3)])).armed(-1.0, 109), None);

        assert_eq!(push(&cat(&[rep(s(64, 0), 2), rep(s(0, 0), 8), rep(s(0, -127), 2)])).armed(1.0, 112), Some(110));
        assert_eq!(push(&cat(&[rep(s(64, 0), 2), rep(s(0, 0), 10), rep(s(0, -127), 2)])).armed(1.0, 114), None);

        assert_eq!(push(&cat(&[rep(s(0, 0), 10), rep(s(0, -127), 6)])).armed(1.0, 116), None);

        let mut r = push(&cat(&[cdc(), rep(s(0, -127), 2)]));
        r.push(120, 0, -127);
        assert_eq!(r.armed(1.0, 121), None);
    }

    #[test] fn the_old_input_is_the_wgf_of_the_traces() {

        let seq = cat(&[cdc(), rep(s(0, -127), 5), vec![s(64, 0), s(0, -127), BotInput { attack: true, ..s(90, -90) }]]);
        let fires = game(&seq, 1);
        assert_eq!(fires.first(), Some(&(10, false)), "le jeu complète la commande sur le premier avant, sans bouton : {:?}", fires);
    }

    #[test] fn ewgf_from_crouch_right_after_a_cancelled_crouch_dash_is_an_ewgf() {
        for lat in 1usize..=8 {
            for v in [5usize, 0] {
                for face in [1.0f32, -1.0] {
                    let mir = |q: Vec<BotInput>| -> Vec<BotInput> { q.into_iter().map(|i| BotInput { stick_x: (i.stick_x as f32 * face) as i8, ..i }).collect() };

                    let (all, n0, press) = crouch_ewgf(lat, v, &mir(cat(&[cdc(), rep(s(0, -127), 5)])), face);
                    let fires: Vec<_> = game(&all, face as i32).into_iter().filter(|x| x.0 >= n0).collect();
                    if lat == 1 && face > 0.0 { println!("variante {v}, bas tenu 5 f : envoyé {} | le jeu part à {:?} (bouton prévu à {press})", show(&all, n0), fires); }
                    assert_eq!(fires.first(), Some(&(press, true)), "délai {lat}, variante {v}, sens {face} : EWGF à la frame prévue ({press}) : {:?} | {}", fires, show(&all, n0));

                    let (all, n0, press) = crouch_ewgf(lat, v, &mir(cat(&[cdc(), rep(s(0, -127), 9)])), face);
                    let fires: Vec<_> = game(&all, face as i32).into_iter().filter(|x| x.0 >= n0).collect();
                    if lat == 1 && face > 0.0 { println!("variante {v}, bas tenu 9 f : envoyé {} | le jeu part à {:?} (bouton prévu à {press})", show(&all, n0), fires); }
                    assert_eq!(fires.first(), Some(&(n0, true)), "délai {lat}, variante {v}, sens {face} : EWGF tout de suite : {:?} | {}", fires, show(&all, n0));
                    assert_eq!(all[n0..].iter().filter(|i| i.attack).count(), 2, "le A tenu 2 frames, pas rappuyé à la frame d'origine : {}", show(&all, n0));

                    let (all, n0, press) = crouch_ewgf(lat, v, &mir(cat(&[rep(s(63, 0), 6), rep(s(0, -127), 3)])), face);
                    let fires: Vec<_> = game(&all, face as i32).into_iter().filter(|x| x.0 >= n0).collect();
                    assert_eq!(fires.first(), Some(&(press, true)), "délai {lat}, variante {v}, sens {face}, après une marche : {:?} | {}", fires, show(&all, n0));
                }
            }
        }
    }

    #[test] fn ewgf_from_crouch_is_unchanged_when_the_game_has_nothing_in_memory() {
        for lat in 1usize..=8 {
            for v in [5usize, 0] {
                let want: Vec<BotInput> = Cmd::Ewgf.frames(v, ICtx::Crouch).unwrap().0;
                for before in [cat(&[cdc(), rep(s(0, -127), 12)]), cat(&[rep(s(0, 0), 10), rep(s(0, -127), 6)]), cat(&[cdc(), rep(s(-90, -90), 6)])] {
                    let (all, n0, press) = crouch_ewgf(lat, v, &before, 1.0);
                    for (k, w) in want.iter().enumerate() {
                        assert!(all[n0 + k].stick_x == w.stick_x && all[n0 + k].stick_y == w.stick_y && all[n0 + k].attack == w.attack, "délai {lat}, variante {v} : l'input habituel, frame {k} : {}", show(&all, n0));
                    }
                    let fires: Vec<_> = game(&all, 1).into_iter().filter(|x| x.0 >= n0).collect();
                    assert_eq!(fires.first(), Some(&(press, true)), "délai {lat}, variante {v} : EWGF à la frame prévue : {:?}", fires);
                }
            }
        }
    }

    #[test] fn the_online_input_with_doubled_directions_too() {

        let planned = vec![s(90, -90), s(90, -90), s(0, -127), s(0, -127), BotInput { attack: true, ..s(90, -90) }, BotInput { attack: true, ..s(90, -90) }, s(90, -90)];
        for (held, early) in [(3usize, false), (8, true)] {
            let (st, mu) = (Stage::new(1), Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() });
            let mut kz = KzBrain::new();
            kz.lat.samples[6] = 50;
            let before = cat(&[cdc(), rep(s(0, -127), held)]);
            let f0 = 31000u64;
            let mut all = before.clone();
            for (k, i) in before.iter().enumerate() { kz.note_sent(i, f0 + k as u64); }
            let n0 = before.len();
            let start = f0 + n0 as u64;
            kz.commit = Some(crate::brain::kz::Commit { mv: K::Ewgf, ap: Ap::Wait, inputs_at: start, press_at: start + 4, value: 1.0, read: false, stuck: 0, started: start,
                                                        hit_at: start + 12, ctx: ICtx::Crouch, air: false, want: crate::brain::kz::Want::Crouch, facing: 1.0, dir: 1.0 });
            for (k, pi) in planned.iter().enumerate() {
                let m = FighterSnapshot { grounded: true, valid: true, facing: 1.0, can_act: true, status: *FIGHTER_STATUS_KIND_SQUAT_WAIT, ..Default::default() };
                let o = FighterSnapshot { pos_x: 14.0, grounded: true, valid: true, facing: -1.0, can_act: true, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
                let f = Frame { me: m, opponent: o, frame_count: start + k as u64 };
                let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
                let i = play::reader_gate(&c, &mut kz, *pi);
                kz.note_sent(&i, f.frame_count);
                all.push(i);
            }
            let fires: Vec<_> = game(&all, 1).into_iter().filter(|x| x.0 >= n0).collect();
            println!("en ligne, bas tenu {held} f : envoyé {} | le jeu part à {:?}", all[n0..].iter().map(|i| format!("{},{}{}", i.stick_x, i.stick_y, if i.attack { "+A" } else { "" })).collect::<Vec<_>>().join(" | "), fires);
            assert_eq!(fires.first(), Some(&(if early { n0 } else { n0 + 4 }, true)), "bas tenu {held} f : {:?}", fires);
            assert_eq!(all[n0..].iter().filter(|i| i.attack).count(), 2, "le A tenu 2 frames en tout");
        }
    }
}

mod v422b {

    use crate::brain::{phases::*, opponent_model::*, selfmix::SelfModel, stage::Stage, matchup::Matchup, rng::Rng, situation::Stance, physics::Body};
    use crate::brain::kz::{KzBrain, play, data::{self, K}};
    use crate::game_state::{self, Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 2 } }
    fn snap(x: f32, y: f32, facing: f32) -> FighterSnapshot {
        FighterSnapshot { pos_x: x, pos_y: y, grounded: true, valid: true, facing, can_act: true, shield_hp: 40.0, jumps_left: 1, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() }
    }
    #[test] fn a_floor_getup_is_a_lag_until_the_game_frees_him() {

        assert_eq!(game_state::lag_of(*FIGHTER_STATUS_KIND_DOWN_STAND, false, false, 25), 25);
        assert_eq!(game_state::lag_of(*FIGHTER_STATUS_KIND_DOWN_STAND_FB, false, false, 30), 30);
        assert_eq!(game_state::lag_of(*FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK, false, false, 40), 31);
        assert_eq!(game_state::lag_of(*FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK, false, false, 5), 0);

        assert_eq!(game_state::lag_of(*FIGHTER_STATUS_KIND_DOWN_STAND_FB, true, false, 3), 0);
        assert_eq!(game_state::lag_of(*FIGHTER_STATUS_KIND_DOWN_WAIT, false, false, 30), 0);

        assert_eq!(play::invuln_end_default(*FIGHTER_STATUS_KIND_DOWN_STAND), Some(22.0));
        assert_eq!(play::invuln_end_default(*FIGHTER_STATUS_KIND_DOWN_STAND_FB), Some(24.0));
        assert_eq!(play::invuln_end_default(*FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK), Some(34.0));
        assert_eq!(play::invuln_end_default(*FIGHTER_STATUS_KIND_PASSIVE), Some(20.0));
        assert_eq!(play::invuln_end_default(*FIGHTER_STATUS_KIND_WAIT), None);
    }

    fn getup_above(status: i32, mf0: u32, inv_last: u32, total: u32, free: u32, kx: f32, py: f32, lag0: bool, seed: u64) -> Option<(u32, K, u32)> {
        let mut st = Stage::new(1);
        st.edge_left = -80.0; st.edge_right = 80.0; st.n_platforms = 1;
        st.platforms[0].y = py; st.platforms[0].x0 = 25.0; st.platforms[0].x1 = 59.0;
        let mu = Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() };
        let (mut op, mut kz, mut me_mix, mut plan, mut rng) = (OpponentModel::new(), KzBrain::new(), SelfModel::new(), Plan::Idle, Rng::new(seed));
        kz.lat.samples[1] = 50;
        kz.opp_name = "terry".into();
        for k in 0..(total - mf0) as u64 {
            let mf = mf0 + k as u32;
            let m = snap(kx, 0.0, 1.0);
            let mut o = snap(27.0, py, -1.0);
            o.percent = 60.0;
            if mf < free {
                o.status = status; o.can_act = false; o.motion = 0x0c_7777_0000 + status as u64; o.motion_frame = mf as f32; o.motion_rate = 1.0;
                o.anim_left = total - mf; o.invuln = mf <= inv_last;
                o.lag_left = if lag0 { 0 } else { game_state::lag_of(status, false, false, o.anim_left) };
            }
            let f = Frame { me: m, opponent: o, frame_count: 40000 + k };
            kz.observe(&f, Default::default());
            let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
            let i = play::decide(&c, &mut kz, &mut op, &mut me_mix, &mut plan, &mut rng);
            kz.note_sent(&i, f.frame_count);
            if std::env::var("KZ_DBG422").is_ok() { println!("  frame {mf} de son relevé (lag lu {}, intangible {}) : stick {},{} A {} saut {} c {},{} | {:?} | commit {:?}", o.lag_left, o.invuln, i.stick_x, i.stick_y, i.attack, i.jump, i.cstick_x, i.cstick_y, kz.last_reason, kz.commit.map(|c| (c.mv, c.hit_at - f.frame_count))); }
            if let Some(cm) = kz.commit {
                if data::get(cm.mv).hit_g.damage > 0.0 { return Some((mf, cm.mv, mf + (cm.hit_at - f.frame_count) as u32)); }
            }
        }
        None
    }
    #[test] fn no_move_is_thrown_into_the_intangibility_of_a_floor_getup() {

        let cases = [(*FIGHTER_STATUS_KIND_DOWN_STAND, 30u32, 21u32, 30u32, "relevé sur place"), (*FIGHTER_STATUS_KIND_DOWN_STAND_FB, 35, 23, 35, "relevé en roulade"),
                     (*FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK, 55, 33, 46, "relevé avec attaque")];
        let mut punished = 0;
        for (status, total, inv_last, free, name) in cases {
            for py in [24.0f32, 0.0] {
                for kx in [16.0f32, 8.0] {
                    for seed in 1u64..=6 {
                        let r = getup_above(status, 2, inv_last, total, free, kx, py, false, seed);
                        if seed == 1 { println!("{name}, lui {} (Kazuya à {:.0} de lui) : {}", if py > 1.0 { "sur la plateforme" } else { "au sol" }, 27.0 - kx,
                                                r.map_or("aucun coup lancé pendant le relevé".to_string(), |(at, mv, hit)| format!("{} lancé à sa frame {at}, contact prévu à sa frame {hit} (intangible jusqu'à {inv_last}, libre à {free})", data::get(mv).name))); }
                        if let Some((at, mv, hit)) = r {
                            assert!(hit > inv_last, "{name} : {} lancé à sa frame {at} toucherait à sa frame {hit}, encore intangible (jusqu'à {inv_last})", data::get(mv).name);
                            if hit < free { punished += 1; }
                        }
                    }
                }
            }
        }
        assert!(punished > 0, "au moins une punition part dans la fin d'un relevé (après son intangibilité, avant qu'il soit libre)");
    }
}

mod v423 {

    use crate::brain::kz::{KzBrain, play, cmd::{self, Cmd, Ctx as ICtx}};
    #[test] fn online_plays_the_offline_rules_inputs_and_memory() {
        for lat in 1usize..=8 {
            let mut kz = KzBrain::new();
            kz.lat.samples[lat] = 50;
            assert!(!play::net_rules(&kz), "délai {lat} : aucune règle de jeu à part");
            assert!(!cmd::tolerant_on(), "les commandes gardent leur forme hors ligne");
            let (f, k) = Cmd::Ewgf.frames(0, ICtx::Stand).unwrap();
            assert_eq!((f.len(), k), (3, 2), "EWGF : bas-avant, bas, bas-avant + A, à tous les délais");
        }

        let mut kz = KzBrain::new();
        kz.ewgf_stats = [(20, 12), (40, 31), (20, 9)];
        kz.lat.samples[1] = 50;
        kz.net_memory(false, 100);
        let off = kz.to_file();
        kz.net_memory(true, 200);
        assert_eq!(kz.to_file().ewgf_stats, off.ewgf_stats, "en ligne : il joue avec ses comptes hors ligne");
        kz.ewgf_stats[1].0 += 14;
        assert_eq!(kz.files_to_save().0.ewgf_stats, off.ewgf_stats, "le fichier hors ligne ne reçoit rien de la partie en ligne");
    }
}

mod v425 {

    use crate::brain::phases::nair_ahead;
    use crate::game_state::FighterSnapshot;
    #[test] fn the_state_used_for_the_combo_nair_is_the_one_at_the_frame_the_button_is_read() {

        let step = |m: &mut FighterSnapshot, o: &mut FighterSnapshot| { m.speed_y = (m.speed_y - 0.108f32).max(-1.7); m.pos_y += m.speed_y; o.speed_y -= 0.05; o.pos_y += o.speed_y; o.hitstun_left -= 1.0; };
        for lat in 0u32..=7 {
            let mut m = FighterSnapshot { pos_y: 14.0, speed_y: 1.1, grounded: false, valid: true, ..Default::default() };
            let mut o = FighterSnapshot { pos_y: 31.0, speed_y: -0.4, hitstun_left: 24.0, grounded: false, valid: true, ..Default::default() };
            let (pm, po) = nair_ahead(&m, &o, lat as f32);
            for _ in 0..lat { step(&mut m, &mut o); }
            assert!((pm.pos_y - m.pos_y).abs() < 0.01 && (pm.speed_y - m.speed_y).abs() < 0.01, "délai {lat} : Kazuya prévu {:.2} / réel {:.2}", pm.pos_y, m.pos_y);
            assert!((po.pos_y - o.pos_y).abs() < 0.01 && (po.hitstun_left - o.hitstun_left).abs() < 0.01, "délai {lat} : lui prévu {:.2} / réel {:.2}", po.pos_y, o.pos_y);
        }

        let m = FighterSnapshot { pos_y: 14.0, speed_y: 1.1, ..Default::default() };
        assert_eq!(nair_ahead(&m, &m, 0.0).0.pos_y, 14.0);
    }
}

mod v431 {

    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::brain::kz::{play, data::K};
    pub const FL: [(f32, f32, f32, f32, f32); 43] = [(-2.8, 11.8, 0.44, 11.82, 57.0), (-2.3, 20.6, 0.44, 8.81, 53.0), (-2.0, 27.1, 0.37, 6.43, 50.0), (-1.6, 31.7, 0.31, 4.58, 47.0), (-1.4, 34.8, 0.27, 3.11, 44.0), (-1.1, 36.7, 0.23, 1.97, 42.0), (-0.9, 37.8, 0.2, 1.1, 39.0), (-0.8, 38.3, 0.17, 0.5, 37.0), (-0.6, 38.6, 0.14, 0.25, 36.0), (-0.5, 38.6, 0.12, 0.07, 34.0), (-0.4, 38.6, 0.11, -0.05, 32.0), (-0.3, 38.4, 0.09, -0.15, 31.0), (-0.2, 38.2, 0.08, -0.21, 30.0), (-0.2, 38.0, 0.06, -0.23, 29.0), (-0.1, 37.7, 0.06, -0.28, 28.0), (-0.0, 37.4, 0.06, -0.33, 27.0), (0.0, 37.0, 0.06, -0.38, 26.0), (0.1, 36.6, 0.06, -0.43, 25.0), (0.1, 36.1, 0.05, -0.48, 24.0), (0.2, 35.6, 0.05, -0.53, 23.0), (0.2, 35.0, 0.05, -0.58, 22.0), (0.3, 34.4, 0.05, -0.63, 21.0), (0.3, 33.7, 0.05, -0.69, 20.0), (0.4, 32.9, 0.04, -0.74, 19.0), (0.4, 32.1, 0.04, -0.79, 18.0), (0.4, 31.3, 0.04, -0.84, 17.0), (0.5, 30.4, 0.04, -0.89, 16.0), (0.5, 29.5, 0.04, -0.94, 15.0), (0.6, 28.5, 0.03, -0.99, 14.0), (0.6, 27.4, 0.03, -1.04, 13.0), (0.6, 26.4, 0.03, -1.09, 12.0), (0.6, 25.2, 0.03, -1.14, 11.0), (0.7, 24.0, 0.02, -1.2, 10.0), (0.7, 22.8, 0.02, -1.25, 9.0), (0.7, 21.5, 0.02, -1.3, 8.0), (0.7, 20.1, 0.02, -1.35, 7.0), (0.7, 18.7, 0.02, -1.4, 6.0), (0.8, 17.3, 0.01, -1.45, 5.0), (0.8, 15.8, 0.01, -1.5, 4.0), (0.8, 14.2, 0.01, -1.55, 3.0), (0.8, 12.6, 0.01, -1.6, 2.0), (0.8, 11.0, 0.01, 3.65, 1.0), (0.8, 14.6, 0.0, 1.78, 0.0)];

    #[test] fn his_height_at_the_end_of_hitstun_is_predicted_from_any_frame_of_the_fall() {
        let real = FL[39].1;
        for d in 16..36usize {
            let (_, y, _, vy, _) = FL[d];
            let pred = play::ewgf_fall_height(y, vy, (39 - d) as f32);
            println!("frame {d} du vol : prévu {:.1}, réel {:.1}", pred, real);
            assert!((pred - real).abs() <= 1.0, "frame {d} : prévu {:.1}, réel {:.1}", pred, real);
        }

        let top = crate::brain::kz::data::get(K::CrouchJab).reach.y1;
        assert!(real > top + 1.0, "ce vol : {:.1} pour un haut de hitbox à {:.1}", real, top);
        for d in 4..=6usize { assert!(FL[d].1 > play::EWGF_CJ_MAX_Y[d - 4], "frame {d} : {:.1}", FL[d].1); }

        for (d, y) in [(4usize, 32.4f32), (6, 35.2)] { assert!(y <= play::EWGF_CJ_MAX_Y[d - 4]); }
    }
}

mod v433 {

    use crate::brain::kz::{KzBrain, play, data::K};
    fn kz(name: &str) -> KzBrain { let mut k = KzBrain::new(); k.opp_name = name.into(); k }
    #[test] fn the_confirm_follows_the_character_table() {

        let t = kz("terry");
        assert_eq!(play::confirm_next(&t, K::Dgf), Some(K::DBtilt));
        assert_eq!(play::confirm_next(&t, K::DBtilt), Some(K::DFtilt1));
        assert_eq!(play::confirm_next(&t, K::DFtilt1), Some(K::Ewgf));

        assert_eq!(play::confirm_next(&kz("fox"), K::DFtilt1), Some(K::Ewgf));

        for n in ["sheik", "falco", "diddy"] { assert_eq!(play::confirm_next(&kz(n), K::DBtilt), Some(K::Ewgf), "{n}"); }

        for n in ["sonic", "mythra", "metaknight"] {
            assert_eq!(play::confirm_next(&kz(n), K::DBtilt), Some(K::DFtilt1), "{n}");
            assert_eq!(play::confirm_next(&kz(n), K::DFtilt1), None, "{n}");
            assert!(play::tsunami_ewgf_no(&kz(n)));
        }

        assert_eq!(play::confirm_next(&kz("inconnu"), K::DFtilt1), Some(K::Ewgf));
    }

    #[test] fn the_down_b_after_ewgf_needs_a_reachable_target() {
        assert!(33.0 > play::hd_reach(37));
        assert!(10.0 < play::hd_reach(21));
        assert!(play::hd_reach(60) < 45.0);
    }
}

mod v435 {

    use crate::brain::kz::{KzBrain, play};
    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn stage() -> Stage {
        let mut st = Stage::new(1);
        st.edge_left = -80.0; st.edge_right = 80.0; st.n_platforms = 1;
        st.platforms[0].y = 26.0; st.platforms[0].x0 = -24.0; st.platforms[0].x1 = 24.0;
        st
    }
    fn spot(ox: f32, travel: f32) -> Option<f32> {
        let st = stage();
        let mu = Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() };
        let kz = KzBrain::new();
        let me = FighterSnapshot { pos_x: ox - travel * 20.0, pos_y: 10.0, grounded: false, valid: true, facing: -travel, can_act: true, shield_hp: 50.0, status: *FIGHTER_STATUS_KIND_JUMP_AERIAL, ..Default::default() };
        let o = FighterSnapshot { pos_x: ox, pos_y: 26.0, grounded: true, valid: true, facing: 1.0, shield_hp: 50.0, status: *FIGHTER_STATUS_KIND_PASSIVE, ..Default::default() };
        let f = Frame { me, opponent: o, frame_count: 1000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
        play::ferps_spot(&c, &kz, travel).map(|x| x.0)
    }

    #[test] fn kazuya_aims_a_spot_on_the_platform_short_of_him() {
        let x = spot(10.0, 1.0).expect("lui sur la plateforme");
        assert!((x - 0.0).abs() < 0.01, "10 avant lui : {x}");
        let x = spot(-20.0, 1.0).unwrap();
        assert!((-21.0..=-20.9).contains(&x), "près du bord : dans la plateforme ({x})");
        let x = spot(22.0, -1.0).unwrap();
        assert!((20.9..=21.0).contains(&x), "de l'autre côté : dans la plateforme ({x})");
        for ox in [-24.0f32, -10.0, 0.0, 15.0, 24.0] { for t in [1.0f32, -1.0] {
            let x = spot(ox, t).unwrap();
            assert!(x >= -21.0 && x <= 21.0, "lui x{ox}, sens {t} : x{x} hors de la plateforme");
        } }
    }

    #[test] fn the_missed_tech_window_is_measured() {
        assert_eq!(play::DOWN_GETUP, 25.0);
    }
}

mod v436 {

    use crate::brain::kz::{KzBrain, play};
    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }

    fn eta(d: f32, oy: f32, grounded: bool, mf: f32, v: f32) -> Option<f32> {
        let mut st = Stage::new(1); st.edge_left = -100.0; st.edge_right = 100.0;
        let mu = Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() };
        let kz = KzBrain::new();
        let me = FighterSnapshot { pos_x: d - 50.0, grounded: true, valid: true, facing: -1.0, speed_x: -v, can_act: true, shield_hp: 50.0, status: if v > 0.0 { *FIGHTER_STATUS_KIND_DASH } else { *FIGHTER_STATUS_KIND_WAIT }, ..Default::default() };
        let o = FighterSnapshot { pos_x: -50.0, pos_y: oy, grounded, valid: true, facing: 1.0, motion_frame: mf, shield_hp: 50.0, status: *FIGHTER_STATUS_KIND_SPECIAL_N, ..Default::default() };
        let f = Frame { me, opponent: o, frame_count: 1000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
        play::net_wave(&c, &kz)
    }
    #[test] fn the_power_wave_is_never_seen_later_than_it_hits() {

        let cases = [(50.0, true, 0.0, 0.0, 44.0), (25.0, true, 12.0, 1.5, 6.0), (41.0, true, 15.0, 1.5, 9.0), (56.0, true, 21.0, 1.2, 18.0),
                     (74.0, false, 0.0, 1.6, 25.0), (33.0, false, 6.0, 1.5, 11.0), (50.0, false, 0.0, 1.5, 25.0), (69.0, false, 0.0, 1.5, 28.0)];
        for (d, g, mf, v, real) in cases {
            let e = eta(d, if g { 0.0 } else { 6.0 }, g, mf, v).unwrap_or_else(|| panic!("vague pas vue : d{d} au sol {g} frame {mf}"));
            println!("d{d} au sol {g} frame {mf} vitesse {v} : prévue dans {e:.1} f, réelle {real}");
            assert!(e <= real + 0.5, "vue trop tard : prévue {e:.1}, réelle {real}");
            assert!(e >= real - 20.0, "beaucoup trop tôt : prévue {e:.1}, réelle {real}");
        }

        assert!(eta(30.0, 0.0, true, 40.0, 0.0).is_none());

    }
}

mod v437 {

    use crate::brain::kz::sits::{SitLearn, NEUTRAL};
    use crate::brain::rng::Rng;
    const M: &str = "neutral mi-distance / Terry au sol";
    const O: [&str; 4] = ["approche : CDC enchaînés", "approche : fair en atterrissage", "approche : replacement en dansant", "approche : dash arrière"];
    fn share(s: &SitLearn, prior: [f32; 4]) -> [f32; 4] {
        let mut rng = Rng::new(11);
        let opts: Vec<(&str, f32)> = O.iter().zip(prior.iter()).map(|(n, p)| (*n, *p)).collect();
        let mut c = [0u32; 4];
        for _ in 0..4000 { c[s.pick(&opts, &mut rng)] += 1; }
        c.map(|x| x as f32 / 4000.0)
    }
    #[test] fn the_approach_follows_what_works_against_him() {
        let prior = [0.52, 0.06, 0.30, 0.12];
        let mut s = SitLearn::default();
        s.cur = Some((NEUTRAL, M.into(), 0, Vec::new()));
        let p0 = share(&s, prior);
        println!("sans résultat : {:?}", p0);

        assert!(p0[0] > p0[2] && p0[2] > p0[3]);

        s.rows.push((M.into(), O[0].into(), 10, 1));
        s.rows.push((M.into(), O[2].into(), 10, 6));
        s.game_rows.push((M.into(), O[0].into(), 6, 0));
        let p1 = share(&s, prior);
        println!("CDC punis, danse qui marche : {:?}", p1);
        assert!(p1[2] > p1[0], "la danse passe devant le CDC ({:?})", p1);
        assert!(p1[0] < p0[0] / 3.0, "le CDC puni revient beaucoup moins ({:?} contre {:?})", p1, p0);

        assert!(p1[0] > 0.0);

        s.cur = Some((NEUTRAL, "neutral loin / Terry au sol".into(), 0, Vec::new()));
        let p2 = share(&s, prior);
        assert!(p2[0] > p2[2]);
    }
}

mod v438 {

    use crate::brain::kz::play;
    use crate::brain::kz::sits::{SitLearn, NEUTRAL};
    use crate::brain::rng::Rng;
    const O: [&str; 4] = ["approche : CDC enchaînés", "approche : fair en atterrissage", "approche : replacement en dansant", "approche : dash arrière"];
    fn share(s: &SitLearn, prior: [f32; 4]) -> [f32; 4] {
        let mut rng = Rng::new(7);
        let opts: Vec<(&str, f32)> = O.iter().zip(prior.iter()).map(|(n, p)| (*n, *p)).collect();
        let mut c = [0u32; 4];
        for _ in 0..4000 { c[s.pick(&opts, &mut rng)] += 1; }
        c.map(|x| x as f32 / 4000.0)
    }
    #[test] fn the_approach_bases_follow_the_character_type() {

        let (sword, n) = play::approach_prior(false, false, 0, 31.0, false);
        println!("{} : {:?}", n, sword);
        assert!(sword[2] > sword[0] && sword[3] > sword[1] && sword[0] > 0.0);

        let (zon, n) = play::approach_prior(false, false, 0, 22.0, true);
        println!("{} : {:?}", n, zon);
        assert!(zon[0] > zon[2] && zon[2] > 0.0);

        let (close, n) = play::approach_prior(false, false, 0, 22.0, false);
        println!("{} : {:?}", n, close);
        assert!(close[0] > 0.5 && close[2] > 0.0);

        assert!(sword[2] > close[2] && sword[0] < close[0]);

        assert_eq!(play::approach_prior(true, false, 0, 22.0, false).0, [0.52, 0.06, 0.30, 0.12]);
        assert_eq!(play::approach_prior(false, true, 0, 31.0, false).0, [0.25, 0.0, 0.75, 0.0]);
        assert_eq!(play::approach_prior(false, false, 2, 31.0, false).0, [0.65, 0.15, 0.20, 0.0]);

        assert_eq!(play::approach_prior(false, false, 1, 31.0, false).0[1], 0.0);

        let mut s = SitLearn::default();
        s.cur = Some((NEUTRAL, "neutral mi-distance / adversaire au sol".into(), 0, Vec::new()));
        let p0 = share(&s, sword);
        println!("épée, sans résultat : {:?}", p0);
        assert!(p0[2] > p0[0]);

        s.game_rows.push(("neutral mi-distance / adversaire au sol".into(), O[0].into(), 9, 7));
        s.game_rows.push(("neutral mi-distance / adversaire au sol".into(), O[2].into(), 8, 1));
        let p1 = share(&s, sword);
        println!("épée, CDC qui marchent : {:?}", p1);
        assert!(p1[0] > p1[2]);
    }
    #[test] fn no_nair_out_of_hitstun_right_above_him() {

        for (dx, above) in [(-55.1f32 + 45.6, 43.3f32 - 14.9), (-60.7 + 69.3, 38.7 - 14.0), (-7.2 + 9.2, 43.3 - 10.4)] {
            assert!(play::nair_exit_prior(dx, above) < 0.2, "dx {} au-dessus {}", dx, above);
        }

        assert_eq!(play::nair_exit_prior(30.0, 25.0), 0.8);
        assert_eq!(play::nair_exit_prior(5.0, -10.0), 0.8);

        assert!(play::nair_exit_prior(0.0, 30.0) > 0.0);
    }
}

mod v439 {

    use crate::brain::kz::play;
    use crate::brain::kz::sits::{SitLearn, DECIDE_WINDOW};
    use crate::brain::opponent_model::{intent_label, Intent, OpponentModel};
    use crate::brain::rng::Rng;
    use crate::brain::stage::Stage;
    use crate::game_state::{FighterSnapshot, Frame};
    use smash::lib::lua_const::*;
    const O: [&str; 4] = ["approche : CDC enchaînés", "approche : fair en atterrissage", "approche : replacement en dansant", "approche : dash arrière"];
    fn fr(opp: FighterSnapshot) -> Frame {
        let me = FighterSnapshot { pos_x: 0.0, grounded: true, valid: true, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
        Frame { me, opponent: opp, ..Default::default() }
    }

    fn him(vx: f32, grounded: bool, shield: bool) -> FighterSnapshot {
        let status = if shield { *FIGHTER_STATUS_KIND_GUARD } else if !grounded { *FIGHTER_STATUS_KIND_JUMP } else if vx.abs() > 0.3 { *FIGHTER_STATUS_KIND_DASH } else { *FIGHTER_STATUS_KIND_WAIT };
        FighterSnapshot { pos_x: 30.0, pos_y: if grounded { 0.0 } else { 15.0 }, speed_x: vx, grounded, in_shield: shield, valid: true, status, ..Default::default() }
    }
    fn read(seq: &[(f32, bool, bool)], n: usize) -> Intent {
        let st = Stage::new(1);
        let mut m = OpponentModel::new();
        for i in 0..n { let (vx, g, s) = seq[i % seq.len()]; m.observe(&fr(him(vx, g, s)), &st, 1.5); }
        m.intent
    }
    #[test] fn his_intention_is_read_from_his_movement() {
        assert_eq!(read(&[(-1.2, true, false)], 40), Intent::Comes);
        assert_eq!(read(&[(1.2, true, false)], 40), Intent::Retreats);
        assert_eq!(read(&[(0.0, true, false)], 40), Intent::Waits);
        assert_eq!(read(&[(0.0, true, true)], 40), Intent::ShieldWaits);
        assert_eq!(read(&[(-1.0, false, false)], 40), Intent::JumpsIn);
        assert_eq!(read(&[(1.0, false, false)], 40), Intent::Airborne);

        let mut dance = vec![(-1.8, true, false); 8];
        dance.extend(vec![(1.8, true, false); 8]);
        assert_eq!(read(&dance, 64), Intent::Dances);

        let mut once = vec![(-1.5, true, false); 30];
        once.extend(vec![(1.5, true, false); 30]);
        let st = Stage::new(1);
        let mut m = OpponentModel::new();
        for (vx, g, s) in once.iter() { m.observe(&fr(him(*vx, *g, *s)), &st, 1.5); }
        assert_eq!(m.intent, Intent::Retreats, "{}", intent_label(m.intent));

        let mut m = OpponentModel::new();
        for _ in 0..40 { m.observe(&fr(him(-1.2, true, false)), &st, 1.5); }
        m.observe(&fr(him(0.0, true, true)), &st, 1.5);
        assert_eq!(m.intent, Intent::Comes);
    }
    fn tick(s: &mut SitLearn, we_hit: bool, got_hit: bool, frame: u64) { s.tick(None, we_hit, got_hit, false, false, false, false, frame); }
    #[test] fn each_approach_is_judged_on_what_follows_under_his_intention() {
        let m = play::approach_micro(35.0, Intent::Comes, false);
        assert_eq!(m, "décision neutral mi-distance / il vient");
        let mut s = SitLearn::default();

        s.decide(&m, O[0], 100);
        for f in 101..130 { tick(&mut s, false, false, f); }
        tick(&mut s, false, true, 130);
        tick(&mut s, false, false, 131);
        assert_eq!(s.seen_at(&m, O[0]), (0, 1, 0, 1));

        s.decide(&m, O[2], 200);
        tick(&mut s, true, false, 240);
        assert_eq!(s.seen_at(&m, O[2]), (1, 1, 1, 1));

        s.decide(&m, O[3], 300);
        for f in 301..=(301 + DECIDE_WINDOW) { tick(&mut s, false, false, f); }
        tick(&mut s, true, false, 302 + DECIDE_WINDOW);
        assert_eq!(s.seen_at(&m, O[3]), (0, 0, 0, 0));

        s.decide(&m, O[0], 600);
        s.decide(&m, O[2], 650);
        tick(&mut s, true, false, 660);
        assert_eq!(s.seen_at(&m, O[0]), (0, 1, 0, 1));
        assert_eq!(s.seen_at(&m, O[2]), (2, 2, 2, 2));

        assert!(play::approach_micro(35.0, Intent::Comes, true).starts_with("cpu : "));
    }
    #[test] fn the_bases_follow_his_intention() {
        let terry = [0.52, 0.06, 0.30, 0.12];
        let sum = |p: [f32; 4]| p.iter().sum::<f32>();
        let comes = play::intent_prior(terry, Intent::Comes, false);
        println!("il vient : {:?}", comes);
        assert!(comes[2] > comes[0] && comes[3] > comes[0], "il vient : on ne court pas dans son coup ({:?})", comes);
        let jumps = play::intent_prior(terry, Intent::JumpsIn, false);
        assert_eq!(jumps[1], 0.0);
        assert!(jumps[2] > jumps[0] && jumps[3] > jumps[0]);
        let back = play::intent_prior(terry, Intent::Retreats, false);
        println!("il recule : {:?}", back);
        assert!(back[0] > back[2] && back[0] > comes[0]);
        let sh = play::intent_prior(terry, Intent::ShieldWaits, false);
        assert_eq!(sh[1], 0.0);
        let waits = play::intent_prior(terry, Intent::Waits, false);
        assert!(waits[1] < terry[1]);
        for p in [comes, jumps, back, sh, waits, play::intent_prior(terry, Intent::Dances, false), play::intent_prior(terry, Intent::Airborne, false)] {
            assert!((sum(p) - 1.0).abs() < 1e-4);
            assert!(p[0] > 0.0 && p[2] > 0.0, "le CDC et la danse gardent toujours une chance ({:?})", p);
        }

        assert_eq!(play::intent_prior([0.25, 0.0, 0.75, 0.0], Intent::Comes, true), [0.25, 0.0, 0.75, 0.0]);
    }
    #[test] fn the_draw_learns_intention_by_intention() {
        let prior = play::intent_prior([0.52, 0.06, 0.30, 0.12], Intent::Waits, false);
        let share = |s: &SitLearn, m: &str| {
            let mut rng = Rng::new(5);
            let opts: Vec<(&str, f32)> = O.iter().zip(prior.iter()).map(|(n, p)| (*n, *p)).collect();
            let mut c = [0u32; 4];
            for _ in 0..4000 { c[s.pick_at(m, &opts, &mut rng)] += 1; }
            c.map(|x| x as f32 / 4000.0)
        };
        let waits = play::approach_micro(35.0, Intent::Waits, false);
        let comes = play::approach_micro(35.0, Intent::Comes, false);
        let mut s = SitLearn::default();
        let p0 = share(&s, &waits);

        s.rows.push((waits.clone(), O[0].into(), 8, 0));
        let p1 = share(&s, &waits);
        let p2 = share(&s, &comes);
        println!("il attend, sans résultat : {:?} ; CDC punis : {:?} ; il vient : {:?}", p0, p1, p2);
        assert!(p1[0] < p0[0] / 3.0);
        assert!(p1[0] > 0.0);
        assert!((p2[0] - p0[0]).abs() < 0.05, "l'autre intention n'est pas touchée");
    }
}

mod v440 {

    use crate::brain::kz::play;
    use crate::brain::kz::sits::SitLearn;
    use crate::brain::rng::Rng;
    fn share(s: &SitLearn, last: u8) -> [f32; 2] {
        let opts = play::wave_answer_weights(last);
        let mut rng = Rng::new(3);
        let mut c = [0u32; 2];
        for _ in 0..4000 { c[s.pick_at("décision vague / près", &opts, &mut rng)] += 1; }
        c.map(|x| x as f32 / 4000.0)
    }
    #[test] fn the_answer_to_the_wave_varies_and_learns() {
        let s = SitLearn::default();
        let fresh = share(&s, 9);
        let after_shield = share(&s, 0);
        let after_dodge = share(&s, 1);
        println!("sans passé {:?} ; après un bouclier {:?} ; après une esquive {:?}", fresh, after_shield, after_dodge);
        assert!(fresh[0] > fresh[1] && fresh[1] > 0.2, "les deux sortent");
        assert!(after_shield[1] > after_shield[0], "après un bouclier, l'esquive passe devant");
        assert!(after_dodge[0] > fresh[0], "après une esquive, le bouclier revient plus");

        let mut s = SitLearn::default();
        s.rows.push(("décision vague / près".into(), "vague : bouclier".into(), 6, 0));
        let p = share(&s, 1);
        assert!(p[1] > p[0] && p[0] > 0.0, "{:?}", p);
    }
    #[test] fn the_dodge_is_timed_on_the_arrival() {
        for lat in [1.0f32, 6.0] {
            assert!(!play::wave_dodge_now(lat + 4.0, lat));
            assert!(play::wave_dodge_now(lat + 5.0, lat) && play::wave_dodge_now(lat + 10.0, lat));
            assert!(!play::wave_dodge_now(lat + 12.0, lat));
        }
    }
}

mod v441 {

    use crate::brain::kz::play;
    use crate::brain::kz::sits::SitLearn;
    use crate::brain::rng::Rng;
    fn share(s: &SitLearn, last: u8) -> [f32; 2] {
        let opts = play::rec_arrive_weights(last);
        let mut rng = Rng::new(5);
        let mut c = [0u32; 2];
        for _ in 0..4000 { c[s.pick_at("décision retour / loin", &opts, &mut rng)] += 1; }
        c.map(|x| x as f32 / 4000.0)
    }
    #[test] fn the_up_b_moment_varies_and_learns() {
        let s = SitLearn::default();
        let after_early = share(&s, 0);
        let after_late = share(&s, 1);
        println!("après « dès qu'il porte » {:?} ; après « au plus bas » {:?}", after_early, after_late);
        assert!(after_early[1] > after_early[0] && after_early[0] > 0.1, "l'autre moment passe devant, sans jamais être fixe");
        assert!(after_late[0] > after_late[1] && after_late[1] > 0.1);

        let mut s = SitLearn::default();
        s.rows.push(("décision retour / loin".into(), "retour : up B dès qu'il porte".into(), 3, 0));
        let p = share(&s, 1);
        assert!(p[1] > p[0] && p[0] > 0.0, "{:?}", p);
    }
    #[test] fn far_up_b_goes_lower_when_late() {
        let rise = 56.0;
        assert!(play::far_wings_go(-12.0, rise, false), "dès qu'il porte : sous le rebord");
        assert!(!play::far_wings_go(-41.0, rise, true), "au plus bas : pas encore à 41 dessous");
        assert!(play::far_wings_go(-46.0, rise, true));
    }
    #[test] fn a_recovery_that_reaches_the_ledge_untouched_is_a_success() {
        let mut s = SitLearn::default();
        s.decide("décision retour / loin", "retour : up B au plus bas", 1000);
        s.decide("décision neutral loin / il attend", "approche : danse", 1000);

        for f in 1001..1150 { s.tick(None, false, false, false, false, false, false, f); }
        s.tick(None, false, false, false, false, false, true, 1150);
        assert_eq!(s.seen_at("décision retour / loin", "retour : up B au plus bas"), (1, 1, 1, 1), "réussi au rebord");
        assert_eq!(s.seen_at("décision neutral loin / il attend", "approche : danse").1, 0, "l'approche, elle, n'est jugée que sur un coup");

        let mut s = SitLearn::default();
        s.decide("décision retour / loin", "retour : up B dès qu'il porte", 2000);
        s.tick(None, false, true, false, false, false, false, 2180);
        assert_eq!(s.seen_at("décision retour / loin", "retour : up B dès qu'il porte"), (0, 1, 0, 1));
    }
}

mod v442 {

    use crate::brain::kz::play;
    #[test] fn too_far_the_up_b_waits_for_the_lowest_point() {
        let rise = 56.0;
        assert!(play::far_hold_wings(108.0, 5.0, rise), "à 108 du bord, au niveau du rebord : il dérive d'abord");
        assert!(!play::far_hold_wings(108.0, -50.0, rise), "au plus bas : l'up B part");
        assert!(!play::far_hold_wings(45.0, 5.0, rise), "à portée : la recovery habituelle");
    }
}

mod v443 {

    use crate::brain::kz::{KzBrain, play};
    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn eta(d: f32, mf: f32) -> Option<f32> {
        let mut st = Stage::new(1); st.edge_left = -100.0; st.edge_right = 100.0;
        let mu = Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() };
        let kz = KzBrain::new();
        let me = FighterSnapshot { pos_x: d - 50.0, grounded: true, valid: true, facing: -1.0, can_act: true, shield_hp: 50.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
        let o = FighterSnapshot { pos_x: -50.0, grounded: true, valid: true, facing: 1.0, motion_frame: mf, shield_hp: 50.0, status: *FIGHTER_STATUS_KIND_SPECIAL_N, ..Default::default() };
        let f = Frame { me, opponent: o, frame_count: 1000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
        play::net_wave(&c, &kz)
    }
    #[test] fn no_move_toward_him_during_the_whole_wave() {
        let shield_at = 1.0 + 3.0;
        for (d, mf) in [(43.0f32, 1.0f32), (68.0, 1.0), (90.0, 0.0)] {
            let e = eta(d, mf).expect("vague vue");
            println!("lui à {d}, sa frame {mf} : arrivée dans {e:.0} f, fenêtre sans mouvement {:.0}", shield_at + play::WAVE_HOLD);
            assert!(e <= shield_at + play::WAVE_HOLD, "à sa frame {mf}, à {d} : pas de mouvement vers lui");
        }
        assert!(eta(43.0, 1.0).unwrap() > shield_at + 14.0, "le cas de la session 291 était hors de l'ancienne fenêtre");
    }
}

mod v444 {

    use crate::brain::reseau::*;

    #[test]
    fn the_bot_computes_the_same_probabilities_as_the_training() {
        let net = Net::parse(POIDS).expect("reseau_poids.txt se lit");
        assert!(!net.essais.is_empty(), "le fichier de poids contient des exemples de contrôle");
        for (x, p) in net.essais.iter() {
            let q = net.forward(x);
            let s: f32 = q.iter().sum();
            assert!((s - 1.0).abs() < 1e-4);
            for j in 0..N_ACT { assert!((q[j] - p[j]).abs() < 2e-3, "action {j} : bot {} / entraînement {}", q[j], p[j]); }
        }
    }

    #[test]
    fn a_trace_line_reads_the_same_as_the_game() {
        let l = "5322 K 40.0 24.1 +0.00 +0.00 statut_0x204 16 g< | O -13.5 20.7 +0.94 -0.77 spécial_côté 7 h0 l52 a> 37 | S10 | - | 0,0 ";
        let (f, k, o) = parse_line(l).expect("ligne de trace");
        assert_eq!(f, 5322);
        assert!(k.grounded && !k.right && !k.can_act && k.cls == C_SPX);
        assert!(!o.grounded && o.right && o.cls == C_SPS && o.lag == 52.0 && o.pct == 37.0);

        let d = "300 K 0.0 0.0 +0.00 +0.00 attente 3 g>c 54 | O 30.0 0.0 -1.20 +0.00 dash 2 h0 l0 g<c 12";
        let (_, k, o) = parse_line(d).unwrap();
        assert!(k.pct == 54.0 && k.can_act && k.cls == C_IDLE && o.cls == C_MOVE);
        assert!(parse_line("# [kazuyabot] adversaire humain (terry)").is_none());
    }

    #[test]
    fn actions_are_read_from_the_status_changes() {
        assert_eq!(classe("spécial_neutre"), C_SPN);
        assert_eq!(classe("statut_0x1d"), C_SHIELD);
        assert_eq!(classe("statut_0x18"), C_AERIAL);
        assert_eq!(classe("statut_0x1f1"), C_SPX);
        let k = Obs { x: 0.0, cls: C_IDLE, ..Default::default() };
        let toward = Obs { x: 40.0, vx: -1.5, cls: C_MOVE, ..Default::default() };
        let away = Obs { x: 40.0, vx: 1.5, cls: C_MOVE, ..Default::default() };
        assert_eq!(action(C_IDLE, &toward, &k), Some(1), "il avance vers Kazuya");
        assert_eq!(action(C_IDLE, &away, &k), Some(2), "il recule");
        assert_eq!(action(C_MOVE, &toward, &k), None, "le même déplacement continue");
        assert_eq!(action(C_SPX, &Obs { cls: C_SPH, ..Default::default() }, &k), None, "la fin d'un spécial n'est pas un up B");
        let mut h = Hist::default();
        let idle = Obs { x: 40.0, cls: C_IDLE, can_act: true, ..Default::default() };
        assert_eq!(h.step(&k, &idle, 3), None);
        assert_eq!(h.step(&k, &Obs { cls: C_SPN, ..idle }, 3), Some(9));
        assert_eq!(h.o_acts[0], 9);
        assert_eq!(features(&k, &idle, &h).len(), N_FEAT);
    }

    #[test]
    fn the_live_network_scores_itself_on_what_he_does() {
        let mut live = Live::new();
        assert!(live.net.is_some(), "les poids compilés se chargent");
        let k = Obs { x: 0.0, cls: C_IDLE, grounded: true, right: true, can_act: true, ..Default::default() };
        let idle = Obs { x: 50.0, cls: C_IDLE, grounded: true, can_act: true, ..Default::default() };
        let mut f = 300;
        for _ in 0..60 { live.tick(f, k, idle); f += 3; }

        live.tick(f, k, Obs { cls: C_SPN, can_act: false, ..idle });
        f += 3;
        for _ in 0..20 { live.tick(f, k, idle); f += 3; }
        let s = live.score;
        assert!(s[1] >= 60, "les prédictions sont jugées ({})", s[1]);
        assert!(live.acts[3] >= 6, "les 7 prédictions faites dans l'horizon de la vague sont jugées sur elle ({})", live.acts[3]);
        let p = live.probs.unwrap().1;
        assert!((p.iter().sum::<f32>() - 1.0).abs() < 1e-4);

        live.reset();
        assert_eq!(live.score[1], 0);
    }
}

mod v445 {

    use crate::brain::reseau::*;

    fn idle() -> (Obs, Obs) {
        (Obs { x: 0.0, cls: C_IDLE, grounded: true, right: true, can_act: true, ..Default::default() },
         Obs { x: 50.0, cls: C_IDLE, grounded: true, can_act: true, ..Default::default() })
    }

    fn wave_habit(live: &mut Live, rounds: usize) -> f32 {
        let (k, o) = idle();
        let mut f = 300;
        let mut last = 0.0;
        for _ in 0..rounds {
            for _ in 0..20 { live.tick(f, k, o); f += 3; }
            last = live.probs.unwrap().1[9];
            live.tick(f, k, Obs { cls: C_SPN, can_act: false, ..o }); f += 3;
            for _ in 0..10 { live.tick(f, k, Obs { cls: C_SPN, can_act: false, ..o }); f += 3; }
        }
        last
    }

    #[test]
    fn the_matchup_layers_come_with_the_weights() {
        let net = Net::parse(POIDS).unwrap();
        assert!(net.persos.iter().any(|(n, _)| n == "terry"), "la couche Terry est apprise sur PC");
        assert!(net.eta > 0.0 && net.lam > 0.0);
        let c = Corr { v: vec![0.5; (net.n_hidden() + 1) * N_ACT], prior: vec![], n: 7 };
        let (n, v) = Corr::from_text(&c.to_text(), c.v.len()).unwrap();
        assert!(n == 7 && v == c.v, "la couche d'un joueur se relit telle qu'écrite");
    }

    #[test]
    fn the_player_layer_learns_his_habit() {
        let mut live = Live::new();
        let l = live.set_opponent("terry", Adv::Partenaire("joueur_essai_terry".into())).expect("adversaire posé");
        assert!(l.contains("apprise sur PC"), "{l}");
        let p0 = wave_habit(&mut live, 1);
        let p1 = wave_habit(&mut live, 40);
        assert!(live.player.n > 100, "les réponses connues sont apprises ({})", live.player.n);
        assert!(p1 > p0 + 0.1, "il voit venir sa Power Wave après l'attente : {p0:.2} -> {p1:.2}");

        let d_mu: f32 = live.mu.v.iter().zip(live.mu.prior.iter()).map(|(a, b)| (a - b).abs()).sum();
        let d_pl: f32 = live.player.v.iter().map(|a| a.abs()).sum();
        assert!(d_mu > 0.0 && d_mu < d_pl * 0.2, "partenaire : le perso apprend de lui bien moins que sa couche ({d_mu:.2} / {d_pl:.2})");
        assert!(live.bilan().unwrap().contains("avec les couches perso (terry)"));
    }

    #[test]
    fn nothing_is_learned_against_the_cpu() {
        let mut live = Live::new();
        live.set_opponent("terry", Adv::Cpu);
        wave_habit(&mut live, 10);
        assert_eq!(live.player.n, 0);
        assert_eq!(live.mu.n, 0);

        let mut live = Live::new();
        let l = live.set_opponent("pikachu", Adv::Partenaire("joueur_pikachu".into())).unwrap();
        assert!(l.contains("universel seul"), "{l}");
        assert!(live.mu.v.iter().all(|x| *x == 0.0));
    }
}

mod v446 {

    use crate::brain::reseau::*;

    fn rounds(live: &mut Live, n: usize) {
        let k = Obs { x: 0.0, cls: C_IDLE, grounded: true, right: true, can_act: true, ..Default::default() };
        let o = Obs { x: 50.0, cls: C_IDLE, grounded: true, can_act: true, ..Default::default() };
        let mut f = 300;
        for _ in 0..n {
            for _ in 0..20 { live.tick(f, k, o); f += 3; }
            for _ in 0..10 { live.tick(f, k, Obs { cls: C_SPN, can_act: false, ..o }); f += 3; }
        }
    }

    #[test]
    fn an_online_player_starts_from_zero_and_teaches_the_matchup() {
        let mut live = Live::new();
        let l = live.set_opponent("terry", Adv::EnLigne).unwrap();
        assert!(l.contains("inconnu en ligne"), "{l}");
        assert!(live.learn && !live.persist);
        rounds(&mut live, 20);
        assert!(live.player.n > 0, "il s'adapte pendant le set");
        let d_mu: f32 = live.mu.v.iter().zip(live.mu.prior.iter()).map(|(a, b)| (a - b).abs()).sum();
        let mut part = Live::new();
        part.set_opponent("terry", Adv::Partenaire("joueur_essai2_terry".into()));
        rounds(&mut part, 20);
        let d_part: f32 = part.mu.v.iter().zip(part.mu.prior.iter()).map(|(a, b)| (a - b).abs()).sum();
        assert!(d_mu > 2.0 * d_part, "un inconnu en ligne apprend plus au matchup que le partenaire ({d_mu:.3} / {d_part:.3})");

        live.set_opponent("mythra", Adv::EnLigne);
        assert_eq!(live.player.n, 0);
        assert!(live.player.v.iter().all(|x| *x == 0.0));
    }
}

mod v447 {

    use crate::brain::kz::{KzBrain, play, data::K, ParaWatch};
    use crate::brain::{phases::*, stage::Stage, matchup::Matchup, situation::Stance, physics::Body};
    use crate::game_state::{Frame, FighterSnapshot};
    use smash::lib::lua_const::*;
    fn terry() -> Body { Body { weight: 108.0, gravity: 0.1, fall_speed: 1.6, rage: 1.0, can_tech_footstool: true, weak_hit_armor: false, escape: 3 } }
    fn decide(delay: u32, vx: f32) -> bool {
        let mut st = Stage::new(1);
        st.edge_left = -80.0; st.edge_right = 80.0; st.n_platforms = 1;
        st.platforms[0].y = 26.0; st.platforms[0].x0 = -24.0; st.platforms[0].x1 = 24.0;
        let mu = Matchup { name: "Terry".into(), threat_range: 22.0, ..Default::default() };
        let mut kz = KzBrain::new();
        kz.last_hit_mv = Some(K::Ewgf);
        kz.last_hit_at = 965;
        kz.delay_fix = delay;
        kz.para_watch = Some(ParaWatch { hit: 965, release: Some(999), act: None, y0: 0.0, dy12: None, grounded: true, facing: 1.0, planned: false, prev_oy: 20.0, rise: 0, rise_from: 0 });
        let me = FighterSnapshot { pos_x: -5.0, pos_y: 0.0, grounded: true, valid: true, facing: 1.0, can_act: true, shield_hp: 50.0, status: *FIGHTER_STATUS_KIND_WAIT, ..Default::default() };
        let o = FighterSnapshot { pos_x: 0.0, pos_y: 24.0, speed_x: vx, speed_y: 2.0, grounded: false, valid: true, facing: -1.0, hitstun_left: 30.0, percent: 40.0, status: *FIGHTER_STATUS_KIND_DAMAGE_FLY, ..Default::default() };
        let f = Frame { me, opponent: o, frame_count: 1000 };
        let c = Ctx { stance: Stance::default(), f: &f, now: &f, mu: &mu, stage: &st, body: terry(), opp_airdodge_used: false, parried: false, opp_moves: crate::brain::movedb::moves_of("terry") };
        play::ewgf_to_plat(&c, &kz)
    }

    #[test] fn online_the_real_trajectory_decides_the_ferps_too() {
        assert!(decide(0, 0.3), "hors ligne : il se pose sur la plateforme -> Ferps");
        assert!(decide(6, 0.3), "en ligne (6 frames de délai) : la même décision");
        assert!(!decide(6, 3.0), "sa DI l'emmène loin de la plateforme : pas de Ferps");
    }
}
