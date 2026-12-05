
pub mod contact;
pub mod di;
pub mod endlag;
pub mod fiches;
pub mod goals;
pub mod human;
pub mod ident;
pub mod inputcheck;
pub mod kz;
pub mod lab;
pub mod matchup;
pub mod movedb;
pub mod moves;
pub mod opponent_model;
pub mod outcomes;
pub mod parry;
pub mod phases;
pub mod physics;
pub mod planner;
pub mod projectiles;
pub mod reseau;
pub mod rng;
pub mod roster;
pub mod selfmix;
pub mod situation;
pub mod stage;
pub mod tech;

use crate::config::*;
use crate::game_state::{FighterSnapshot, Frame};
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use std::sync::Mutex;

pub struct Brain {
    pub bot_entry: Option<i32>,

    pub ident: ident::Ident,
    pub latest: Frame,
    pub perception: human::Perception,
    pub opponent: opponent_model::OpponentModel,

    pub matchup: Option<std::sync::Arc<matchup::Matchup>>,
    pub stage: Option<stage::Stage>,
    pub plan: phases::Plan,
    pub rng: rng::Rng,
    last_hook_frame: u64,
    opp_kind: Option<i32>,

    pub me_mix: selfmix::SelfModel,

    pub match_state: situation::MatchState,
    prev_bot_dead: bool,
    prev_opp_dead: bool,
    prev_dead: bool,

    death_save_at: u64,

    save_pending: bool,
    slow_logged_at: u64,
    other_player: bool,

    net_play: bool,

    spar: [f32; 6],
    last_opp_pos: (f32, f32),

    opp_airdodge_used: bool,

    pub opp_moves: &'static [movedb::OppMove],

    danger: Option<(i32, i32, f32, f32)>,

    stats: MatchStats,
    last_bot_pct: f32,

    pub parry: parry::Parry,
    pub shield_bridge: parry::ShieldBridge,

    was_controlling: bool,

    opp_cpu_checked: bool,

    pub endlag: endlag::EndlagLearner,

    pub inputs: inputcheck::InputCheck,

    pub outcomes: outcomes::Outcomes,

    opp_entry: Option<i32>,

    bot_is_cpu: Option<bool>,

    pub kz: kz::KzBrain,
    kz_flags: kz::Flags,

    ctrl_match: u32,
    ctrl_mismatch: u32,

    prev_status: i32,

    pending: bool,

    no_poll: u32,

    last_poll_seen: u64,

    sync: SyncStats,

    pub lab: lab::Lab,
    pub bench: Option<kz::bench::Bench>,

    pub bench_mode: u32,

    pub live: bool,

    results: bool,
    was_live: bool,
    was_live_lat: bool,
    not_live: u32,

    trace_header: bool,

    pub nn: reseau::Live,

    goal_base: (u32, u32, u32),
    goal_def: (u32, u32),
}

#[derive(Default, Clone, Copy)]
struct SyncStats { at_poll: u64, fallback: u64, dup_callbacks: u64, us_sum: u64, us_max: u64 }

pub static BRAIN: Mutex<Option<Brain>> = Mutex::new(None);

fn now_us() -> u64 { let t = unsafe { skyline::nn::os::GetSystemTick() }; t / 19 }

pub fn tick_from_hook() {
    let Ok(mut g) = BRAIN.lock() else { return };
    let Some(b) = g.as_mut() else { return };
    if !b.pending { return; }
    b.pending = false;
    let t0 = now_us();
    crate::log::SAVED.store(false, std::sync::atomic::Ordering::Relaxed);
    b.run_tick();
    let dt = now_us().saturating_sub(t0);
    let saved = crate::log::SAVED.swap(false, std::sync::atomic::Ordering::Relaxed);
    b.sync.at_poll += 1;
    b.sync.us_sum += dt;
    b.sync.us_max = b.sync.us_max.max(dt);

    if dt > 6000 {
        let f = b.latest.frame_count;
        if f >= b.slow_logged_at + 60 {
            b.slow_logged_at = f;
            crate::log!("[kazuyabot] f{} DÉCISION LENTE : {} µs ({:.1} frame) | dernière raison : {} | plan : {} | labo : {}{}", f, dt, dt as f32 / 16667.0,
                        b.kz.last_reason.unwrap_or("?"), if matches!(b.plan, phases::Plan::Running { .. }) { "en cours" } else { "aucun" },
                        crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed),
                        if saved { " | SAUVEGARDE pendant cette décision" } else { "" });
        }
    }
}

extern "C" {

    #[link_name = "\u{1}_ZN3app8lua_bind31ModelModule__set_color_rgb_implEPNS_26BattleObjectModuleAccessorEfffNS_16MODEL_COLOR_TYPEE"]
    fn set_color_rgb_2(boma: *mut smash::app::BattleObjectModuleAccessor, r: f32, g: f32, b: f32, kind: i32);
}

const NOT_LIVE_MAX: u32 = 900;

#[derive(Default)]
struct MatchStats { frames: u64, kills: u32, deaths: u32, dmg_dealt: f32, dmg_taken: f32, prev_opp: f32, prev_bot: f32 }

unsafe fn fighter_manager() -> Option<*mut smash::app::FighterManager> {
    static MGR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let mut addr = MGR.load(std::sync::atomic::Ordering::Relaxed);
    if addr == 0 {
        skyline::nn::ro::LookupSymbol(&mut addr, "_ZN3lib9SingletonIN3app14FighterManagerEE9instance_E\0".as_ptr());
        MGR.store(addr, std::sync::atomic::Ordering::Relaxed);
    }
    if addr == 0 { return None; }
    let mgr = *(addr as *mut *mut smash::app::FighterManager);
    if mgr.is_null() { None } else { Some(mgr) }
}

unsafe fn match_state() -> Option<(bool, bool)> {
    let mgr = fighter_manager()?;
    Some((smash::app::lua_bind::FighterManager::is_ready_go(mgr), smash::app::lua_bind::FighterManager::is_result_mode(mgr)))
}

unsafe fn is_cpu(entry_id: i32) -> Option<bool> {
    let mgr = fighter_manager()?;
    let info = smash::app::lua_bind::FighterManager::get_fighter_information(mgr, smash::app::FighterEntryID(entry_id));
    if info.is_null() { return None; }
    Some(smash::app::lua_bind::FighterInformation::is_operation_cpu(info))
}

unsafe fn ground_ray(boma: *mut smash::app::BattleObjectModuleAccessor, x: f32, y: f32, dx: f32, dy: f32, plat: bool) -> Option<(f32, f32)> {
    let mut pos = smash::phx::Vector2f { x: 0.0, y: 0.0 };
    let mut normal = smash::phx::Vector2f { x: 0.0, y: 0.0 };
    let hit = smash::app::lua_bind::GroundModule::ray_check_hit_pos_normal_no_culling(
        boma, &smash::phx::Vector2f { x, y }, &smash::phx::Vector2f { x: dx, y: dy }, &mut pos, &mut normal, plat);

    (hit != 0 && normal.y > 0.4).then_some((pos.x, pos.y))
}

unsafe fn stage_ray(boma: *mut smash::app::BattleObjectModuleAccessor, x: f32, y: f32, dx: f32, dy: f32, plat: bool) -> Option<(f32, f32, f32, f32)> {
    let mut pos = smash::phx::Vector2f { x: 0.0, y: 0.0 };
    let mut normal = smash::phx::Vector2f { x: 0.0, y: 0.0 };
    let hit = smash::app::lua_bind::GroundModule::ray_check_hit_pos_normal_no_culling(
        boma, &smash::phx::Vector2f { x, y }, &smash::phx::Vector2f { x: dx, y: dy }, &mut pos, &mut normal, plat);
    (hit != 0).then_some((pos.x, pos.y, normal.x, normal.y))
}

unsafe extern "C" fn on_fighter_frame(fighter: &mut L2CFighterCommon) {

    crate::input::ensure_hook();
    crate::input::show_pending_notice();
    let boma = fighter.module_accessor;
    static ENTERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !ENTERED.swap(true, std::sync::atomic::Ordering::Relaxed) { crate::log!("[kazuyabot] trace : entrée dans la frame, lecture de l'état"); }
    let snap = FighterSnapshot::read(boma);
    let kind = smash::app::utility::get_kind(&mut *boma);

    static FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    let first = FIRST.swap(false, std::sync::atomic::Ordering::Relaxed);
    if first { crate::log!("[kazuyabot] trace : première frame de combattant (kind {}, entry {})", kind, snap.entry_id); }
    let mut guard = BRAIN.lock().unwrap();
    if guard.is_none() { crate::log!("[kazuyabot] trace : création du cerveau"); crate::input::on_match_start(); }
    let brain = guard.get_or_insert_with(Brain::new);
    if first { crate::log!("[kazuyabot] trace : cerveau prêt"); }

    let hf = crate::input::HOOK_FRAMES.load(std::sync::atomic::Ordering::Relaxed);
    if brain.last_hook_frame != 0 && hf > brain.last_hook_frame + 300 { brain.new_match(); }
    brain.last_hook_frame = hf;

    let stage_id = smash::app::stage::get_stage_id();
    if brain.stage.map_or(true, |s| s.id != stage_id) {
        crate::log!("[kazuyabot] trace : stage {}", stage_id);
        if let Some(old) = &brain.stage { old.save(); }

        brain.report("FIN DE PARTIE");

        brain.goal_roll();
        brain.stats = MatchStats::default();
        brain.outcomes = outcomes::Outcomes::new();
        brain.stage = Some(stage::Stage::load(stage_id));
    }

    let bot_kind = kind == *FIGHTER_KIND_DEMON;

    {
        use std::sync::atomic::Ordering::Relaxed;
        let t = crate::input::HOOK_FRAMES.load(Relaxed);
        brain.ident.observe(t, snap.entry_id, kind, (snap.stick_x, snap.stick_y));
        if brain.ident.needs_cpu_check(snap.entry_id) {
            if let Some(cpu) = is_cpu(snap.entry_id) { brain.ident.set_cpu(snap.entry_id, cpu); }
        }
        let ctrl = crate::input::BOT_INDEX.load(Relaxed);
        brain.ident.vote(t, ctrl, &crate::input::bot_controller_sticks());
        let want = BOT_ENTRY_ID.or_else(|| brain.ident.bot_entry(ctrl, *FIGHTER_KIND_DEMON, t));
        if want != brain.bot_entry {
            match want {
                Some(e) => {
                    kz::set_kazuya(true);
                    crate::log!("[kazuyabot] le bot joue KAZUYA (combattant {}, manette {})", e, ctrl);
                }
                None => {
                    crate::input::BOT_PLAYING.store(false, Relaxed);
                    if let Some((e, k)) = brain.ident.driven(ctrl) {
                        crate::log!("[kazuyabot] la manette {} pilote le combattant {} ({}) : pas un Kazuya à toi, le bot ne joue pas",
                                    ctrl, e, if k == *FIGHTER_KIND_DEMON { "Kazuya CPU ou pas encore vu" } else { "un autre perso" });
                    }
                }
            }
            brain.bot_entry = want;
            brain.bot_is_cpu = want.map(|_| false);
            if brain.opp_entry.is_some() && brain.opp_entry == want { brain.opp_entry = None; brain.matchup = None; brain.opp_kind = None; }
        }
    }
    if let Some(s) = brain.stage.as_mut() { s.observe(&snap); }

    if Some(snap.entry_id) == brain.bot_entry && bot_kind {
        let frame = brain.latest.frame_count;
        if let Some(s) = brain.stage.as_mut() {
            if s.wants_scan(frame) {
                let first = s.scans == 0;
                let mut ray = |x: f32, y: f32, dx: f32, dy: f32, plat: bool| ground_ray(boma, x, y, dx, dy, plat);
                let ok = s.scan(&mut ray, frame);
                if first && ok {
                    crate::log!("[kazuyabot] stage {} ({}) lu dans le jeu : {}", s.id, stage::known_name(s.id).unwrap_or("hors ruleset européen"), s.describe());
                } else if first && !ok && !s.reject_logged && frame > 30 {
                    s.reject_logged = true;
                    match s.rejected {
                        Some((l, r)) => crate::log!("[kazuyabot] stage {} ({}) : géométrie lue refusée (sol lu {:.0} .. {:.0}, pas vraisemblable) : rebords gardés {:.1} .. {:.1}, plateformes apprises en jouant",
                                                    s.id, stage::known_name(s.id).unwrap_or("hors ruleset européen"), l, r, s.edge_left, s.edge_right),
                        None => crate::log!("[kazuyabot] stage {} : lecture de la géométrie impossible, apprentissage en jouant", s.id),
                    }
                }
            }
        }
    }

    if Some(snap.entry_id) == brain.bot_entry {
        if !bot_kind { return; }

        let pulse = crate::input::pulse_color(true);
        if crate::config::COLOR_FEEDBACK {
            if let Some((r, g, b)) = pulse {
                set_color_rgb_2(boma, r, g, b, *MODEL_COLOR_TYPE_COLOR_BLEND);
            } else if crate::input::bot_in_control() && brain.latest.frame_count % 60 < 8 {
                set_color_rgb_2(boma, 0.2, 1.0, 0.2, *MODEL_COLOR_TYPE_COLOR_BLEND);
            }
        }
        let mut snap = snap;

        if kz::free_status(snap.status) { snap.can_act = true; }

        tech::read_from_game(boma);

        {
            let f_next = brain.latest.frame_count + 1;
            let fl = &mut brain.me_mix.flight;
            fl.observe(f_next, &snap);
            fl.contact = None;
            if (!snap.grounded || snap.in_hitlag) && (snap.in_hitstun() || snap.is_tumbling()) {
                let path = if snap.in_hitlag { fl.hitlag_path.clone() }
                           else { fl.flight_path(f_next, &snap, kz::data::stats::GRAVITY, kz::data::stats::FALL_SPEED) };
                if let Some(p) = path {
                    let mut ray = |x: f32, y: f32, dx: f32, dy: f32, plat: bool| stage_ray(boma, x, y, dx, dy, plat);
                    fl.contact = contact::find(&p, &mut ray);
                }
            }
        }
        brain.kz_flags = kz::read_flags(boma, snap.status);
        let (go, results) = match_state().unwrap_or((true, false));
        brain.live = go && !results;

        if go && crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed) && !smash::app::smashball::is_training_mode() {
            crate::input::LAB_ON.store(false, std::sync::atomic::Ordering::Relaxed);
            crate::log!("[kazuyabot] labo coupé : ce match n'est pas un entraînement (match normal / en ligne)");
        }
        brain.results = results;
        if results { crate::rematch::note_results(); } else if go { crate::rematch::note_live(); }
        crate::rematch::flush_log();

        if let Some(st) = brain.kz.rescue_req.take() {
            if snap.status != st && crate::input::bot_in_control() {
                smash::app::lua_bind::StatusModule::change_status_request_from_script(boma, st, true);
            }
        }

        if let Some(opp) = brain.opp_entry {
            if is_cpu(opp) == Some(true) { lab_teleport(boma, &mut brain.kz, true); }
        }
        brain.latest.me = snap;
        let polls = crate::input::bot_polls();
        if polls != brain.last_poll_seen { brain.no_poll = 0; } else {
            brain.no_poll += 1;
            if brain.pending { brain.sync.dup_callbacks += 1; }
        }
        brain.last_poll_seen = polls;

        if crate::input::sync_ok() && brain.no_poll < 3 {
            brain.pending = true;
            return;
        }
        if crate::input::sync_ok() { brain.sync.fallback += 1; }
        brain.pending = false;
        brain.run_tick();
    } else if kind == *FIGHTER_KIND_NANA {

    } else {

        if brain.opp_entry.is_none() { brain.opp_entry = Some(snap.entry_id); }
        if brain.opp_entry != Some(snap.entry_id) { return; }

        if brain.opp_kind != Some(kind) {
            if brain.opp_kind.is_some() { brain.save_all(); }
            brain.opp_kind = Some(kind);
            kz::set_opp_facer([*FIGHTER_KIND_RYU, *FIGHTER_KIND_KEN, *FIGHTER_KIND_DOLLY, *FIGHTER_KIND_DEMON].contains(&kind));
            brain.matchup = None;
            brain.opponent = opponent_model::OpponentModel::new();
            brain.endlag.save();
            brain.endlag = match roster::file_name(kind) { Some(f) => endlag::EndlagLearner::load(f), None => endlag::EndlagLearner::default() };
        }
        if brain.matchup.is_none() {
            let mu = matchup::Matchup::load(kind).unwrap_or_default();
            crate::log!("[kazuyabot] matchup {}", mu.name);
            crate::log!("[kazuyabot]   fuite la plus rapide en hitstun : {} frame {} (airdodge frame {}) | EWGF sur son bouclier {:+}",
                mu.escape_option, mu.escape_frame, mu.airdodge_frame, mu.kazuyamishima.ewgf_block_adv);
            crate::log!("[kazuyabot]   OOS le plus rapide : {} (frame {}){}{}{}{}", mu.fastest_oos_move, mu.fastest_oos_frame,
                if mu.counter { " | contre : on grab, on ne frappe pas dedans" } else { "" },
                if mu.reflects_projectiles { " | réflecteur : pas de devil blaster" } else { "" },
                if mu.command_grab { " | command grab : moins de bouclier" } else { "" },
                if mu.weak_hit_armor { " | encaisse les petits coups" } else { "" });
            brain.opp_moves = roster::file_name(kind).map(movedb::moves_of).unwrap_or(&[]);

            if brain.parry.set_moves(brain.opp_moves) {
                if let Some(f) = roster::file_name(kind) {
                    if let Ok(t) = std::fs::read_to_string(format!("sd:/ultimate/kazuyabot/learned/parry_{}.txt", f)) {
                        let n = brain.parry.load_text(&t);
                        crate::log!("[kazuyabot] parry : timings appris sur {} relus ({} coups)", f, n);
                    }
                }
            }
            if let Some(fiche) = roster::file_name(kind) { brain.kz.opp_size = kz::data::hurtbox(fiche); brain.kz.opp_name = fiche.to_string(); }

            brain.kz.flight_sx = 1.0; brain.kz.flight_sy = 1.0; brain.kz.flight_n = 0; brain.kz.flight_watch = None; brain.kz.flight_by.clear();
            planner::set_flight_fix(1.0, 1.0);
            crate::log!("[kazuyabot]   enchaînements réels déjà mesurés sur lui : {}", brain.kz.links.summary(&brain.kz.opp_name));
            brain.kz.facts = mu.kazuyamishima.facts();

            for (what, v) in [("danger", &mu.plan.danger), ("neutral", &mu.plan.neutral), ("rebord", &mu.plan.edgeguard)] {
                if let Some(l) = v.first() { crate::log!("[kazuyabot]   {} : {}", what, l); }
            }
            let k = &mu.kazuyamishima;
            let never: Vec<&str> = [("dthrow > EWGF", k.dthrow_ewgf), ("nair > EWGF", k.nair_ewgf), ("nair > utilt", k.nair_utilt),
                ("nair > crouch jab", k.nair_cjab), ("trip > EWGF", k.trip_ewgf), ("trip > utilt", k.trip_utilt),
                ("crouch jab > EWGF", k.cjab_ewgf), ("tsunami > EWGF", k.tsunami_ewgf), ("DGF > fsmash", k.dgf_fsmash)]
                .iter().filter(|(_, v)| *v == 0).map(|(n, _)| *n).collect();
            if !never.is_empty() { crate::log!("[kazuyabot]   ne marche pas sur lui (kazuyamishima) : {}", never.join(", ")); }
            crate::log!("[kazuyabot]   {} coups connus (scripts du jeu)", brain.opp_moves.len());
            brain.matchup = Some(std::sync::Arc::new(mu));
        }
        if !brain.opp_cpu_checked {
            brain.opp_cpu_checked = true;
            let cpu = is_cpu(snap.entry_id);
            crate::input::OPP_IS_CPU.store(match cpu { Some(true) => 1, Some(false) => 2, None => 0 }, std::sync::atomic::Ordering::Relaxed);
            crate::log!("[kazuyabot] adversaire : {}", match cpu { Some(true) => "CPU", Some(false) => "humain", None => "inconnu" });

            if let Some(f) = brain.opp_kind.and_then(roster::file_name) {

                let adv = match (cpu, brain.net_play) {
                    (Some(false), false) => reseau::Adv::Partenaire(format!("joueur_{}", f)),
                    (Some(false), true) => reseau::Adv::EnLigne,
                    _ => reseau::Adv::Cpu,
                };
                if let Some(l) = brain.nn.set_opponent(f, adv) { crate::log!("[kazuyabot] {}", l); }
            }

            if cpu == Some(false) {
                if let Some(f) = brain.opp_kind.and_then(roster::file_name) {

                    if let Ok(t) = std::fs::read_to_string(habits_path(f, brain.net_play)) {
                        let n = brain.opponent.load_text(&t);
                        crate::log!("[kazuyabot] adversaire humain ({}{}) : ses habitudes des parties d'avant relues ({} observations)", f, if brain.net_play { ", en ligne" } else { "" }, n);
                    } else {
                        crate::log!("[kazuyabot] adversaire humain ({}) : première partie, j'apprends ses habitudes (gardées pour la suite)", f);
                    }
                }
            }
        }

        let mut snap = snap;
        brain.endlag.observe(&mut snap);
        brain.kz.opp_object = snap.object_id;
        if is_cpu(snap.entry_id) == Some(true) { lab_teleport(boma, &mut brain.kz, false); }
        brain.latest.opponent = snap;
    }
}

unsafe extern "C" fn on_weapon_frame(weapon: &mut smash::lua2cpp::L2CWeaponCommon) {
    if !kz::is_kazuya() { return; }
    let boma = weapon.module_accessor;
    if boma.is_null() { return; }
    use smash::app::lua_bind::{AttackModule, PostureModule, WorkModule};
    let id = (*boma).battle_object_id;
    let kind = smash::app::utility::get_kind(&mut *boma);
    let x = PostureModule::pos_x(boma);
    let y = PostureModule::pos_y(boma);
    let owner = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_ACTIVATE_FOUNDER_ID) as u32;
    let hitbox = (0..4).any(|i| AttackModule::is_attack(boma, i, false));
    let now = crate::input::BRAIN_TICKS.load(std::sync::atomic::Ordering::Relaxed);
    projectiles::observe(id, kind, x, y, owner, hitbox, now);
}

unsafe fn lab_teleport(boma: *mut smash::app::BattleObjectModuleAccessor, kz: &mut kz::KzBrain, me: bool) {
    use smash::app::lua_bind::{DamageModule, KineticModule, PostureModule, StatusModule};
    if !crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed) { kz.lab_reset = None; kz.lab_offstage = None; return; }

    if me {

        let st_now = StatusModule::status_kind(boma);
        let safe = ![*FIGHTER_STATUS_KIND_REBIRTH, *FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_ENTRY, *FIGHTER_STATUS_KIND_STANDBY,
                     *FIGHTER_STATUS_KIND_CLIFF_CATCH, *FIGHTER_STATUS_KIND_CLIFF_WAIT, *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *FIGHTER_STATUS_KIND_CAPTURE_WAIT].contains(&st_now);
        if kz.lab_offstage.is_some() && !safe { return; }
        if let Some((x, y)) = kz.lab_offstage.take() {
            use smash::app::lua_bind::{GroundModule, WorkModule};
            DamageModule::heal(boma, -DamageModule::damage(boma, 0), 0);
            DamageModule::add_damage(boma, 60.0, 0);
            GroundModule::set_attach_ground(boma, false);
            StatusModule::set_situation_kind(boma, smash::app::SituationKind(*SITUATION_KIND_AIR), true);
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            PostureModule::set_pos(boma, &smash::phx::Vector3f { x, y, z: 0.0 });
            PostureModule::set_lr(boma, if x > 0.0 { -1.0 } else { 1.0 });
            PostureModule::update_rot_y_lr(boma);
            KineticModule::clear_speed_all(boma);
            WorkModule::set_int(boma, 1, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
            StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_FALL, false);
            return;
        }
    }

    if let Some((kx, cx2, py)) = kz.lab_plat_spot {
        let bit = if me { 4u8 } else { 8u8 };
        if kz.lab_plat_done & bit == 0 {
            use smash::app::lua_bind::GroundModule;
            let st_now = StatusModule::status_kind(boma);
            if [*FIGHTER_STATUS_KIND_REBIRTH, *FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_ENTRY].contains(&st_now) { return; }
            DamageModule::heal(boma, -DamageModule::damage(boma, 0), 0);
            if !me && kz.lab_pct > 0.5 { DamageModule::add_damage(boma, kz.lab_pct, 0); }
            GroundModule::set_attach_ground(boma, false);
            StatusModule::set_situation_kind(boma, smash::app::SituationKind(*SITUATION_KIND_AIR), true);
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            let x = if me { kx } else { cx2 };
            PostureModule::set_pos(boma, &smash::phx::Vector3f { x, y: py + 3.0, z: 0.0 });

            let toward_cpu = if cx2 >= kx { 1.0 } else { -1.0 };
            PostureModule::set_lr(boma, if me { toward_cpu } else { -toward_cpu });
            PostureModule::update_rot_y_lr(boma);
            KineticModule::clear_speed_all(boma);
            StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_FALL, false);
            kz.lab_plat_done |= bit;
            if kz.lab_plat_done & 12 == 12 { crate::log!("[kazuyabot] labo : Wind God Step : posés sur la plateforme (Kazuya x{:.0}, CPU x{:.0}, CPU à {:.0} %)", kx, cx2, kz.lab_pct); }
        }
        return;
    }
    kz.lab_plat_done = 0;
    let Some((cx, y, done)) = kz.lab_reset else { return };
    let bit = if me { 1u8 } else { 2u8 };
    if done & bit != 0 { return; }

    let dir = if kz.lab_dir >= 0.0 { 1.0 } else { -1.0 };
    let gap = if kz.lab_gap > 0.5 { kz.lab_gap } else { 11.0 };

    let (bl, br) = kz.lab_bounds;
    let (lo, hi) = if br - bl > 40.0 { (bl + 15.0, br - 15.0) } else { (-1.0e6, 1.0e6) };
    let gap = gap.min((hi - lo - 1.0).max(4.0));
    let cx = { let o = cx + dir * gap; if o > hi { cx - (o - hi) } else if o < lo { cx + (lo - o) } else { cx } }.clamp(lo, hi);
    let cpu_x = (cx + dir * gap).clamp(lo, hi);

    let (el, er) = kz.stage_edges;
    let cpu_x = if er - el > 40.0 { cpu_x.clamp(el + 15.0, er - 15.0) } else { cpu_x };
    let cx = if er - el > 40.0 { cx.clamp(el + 15.0, er - 15.0) } else { cx };
    let y = if y.abs() > 6.0 { 0.0 } else { y };
    let (x, lr) = if me { (cx, dir) } else { (cpu_x, -dir) };
    DamageModule::heal(boma, -DamageModule::damage(boma, 0), 0);
    if !me && kz.lab_pct > 0.5 { DamageModule::add_damage(boma, kz.lab_pct, 0); }
    if me && kz.lab_self_pct > 0.5 { DamageModule::add_damage(boma, kz.lab_self_pct, 0); }

    if PostureModule::pos_y(boma) > y + 3.0 {
        let (px, py) = (PostureModule::pos_x(boma), PostureModule::pos_y(boma));
        let grounded = StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND;
        if let Some(&(_, x0, x1)) = kz.lab_plats.iter().find(|p| (py - p.0).abs() < 4.0 && px >= p.1 - 2.0 && px <= p.2 + 2.0) {
            if grounded {
                let out = if (px - (x0 - 6.0)).abs() <= (px - (x1 + 6.0)).abs() { x0 - 6.0 } else { x1 + 6.0 };
                use smash::app::lua_bind::GroundModule;
                GroundModule::set_attach_ground(boma, false);
                StatusModule::set_situation_kind(boma, smash::app::SituationKind(*SITUATION_KIND_AIR), true);
                GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
                PostureModule::set_pos(boma, &smash::phx::Vector3f { x: out, y: py + 2.0, z: 0.0 });
                KineticModule::clear_speed_all(boma);
                StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_FALL, false);
            }
            kz.lab_tp_tries += 1;
            if kz.lab_tp_tries < 120 { return; }
        } else if !grounded && kz.lab_tp_tries < 120 { kz.lab_tp_tries += 1; return; }
    }
    let high = PostureModule::pos_y(boma) > y + 3.0;

    if high {
        use smash::app::lua_bind::GroundModule;
        GroundModule::set_attach_ground(boma, false);
        GroundModule::set_correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        StatusModule::set_situation_kind(boma, smash::app::SituationKind(*SITUATION_KIND_AIR), true);
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    }
    PostureModule::set_pos(boma, &smash::phx::Vector3f { x, y: if high { y + 1.0 } else { y }, z: 0.0 });
    PostureModule::set_lr(boma, lr);
    PostureModule::update_rot_y_lr(boma);
    KineticModule::clear_speed_all(boma);
    StatusModule::change_status_request_from_script(boma, if high { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT }, false);
    if high {
        kz.lab_tp_tries += 1;
        if kz.lab_tp_tries < 30 { return; }
        crate::log!("[kazuyabot] labo : {} toujours en hauteur après 30 remises", if me { "Kazuya" } else { "le CPU" });
    }
    kz.lab_tp_tries = 0;
    let done = done | bit;
    kz.lab_reset = if done == 3 { crate::log!("[kazuyabot] labo : positions remises (Kazuya x{:.0}, CPU x{:.0}, CPU à {:.0} %)", cx, cpu_x, kz.lab_pct); None } else { Some((cx, y, done)) };
}

pub fn install() {
    smashline::Agent::new("fighter")
        .on_line(smashline::Main, on_fighter_frame)
        .install();
    smashline::Agent::new("weapon")
        .on_line(smashline::Main, on_weapon_frame)
        .install();
}

impl Brain {
    fn new() -> Self {
        Self {
            bot_entry: None,
            ident: ident::Ident::new(),
            latest: Frame::default(),
            perception: human::Perception::new(),
            opponent: opponent_model::OpponentModel::new(),
            matchup: None,
            stage: None,
            plan: phases::Plan::Idle,
            rng: rng::Rng::new(0x1CE_C11B),
            last_hook_frame: 0,
            opp_kind: None,
            me_mix: selfmix::SelfModel::new(),
            match_state: situation::MatchState::new(),
            prev_bot_dead: false,
            prev_opp_dead: false,
            prev_dead: false,
            death_save_at: 0,
            save_pending: false,
            slow_logged_at: 0,
            other_player: false,
            net_play: false,
            spar: [0.0; 6],
            last_opp_pos: (0.0, 0.0),
            opp_airdodge_used: false,
            opp_moves: &[],
            danger: None,
            stats: MatchStats::default(),
            last_bot_pct: 0.0,
            parry: parry::Parry::default(),
            shield_bridge: parry::ShieldBridge::default(),
            was_controlling: false,
            opp_cpu_checked: false,
            endlag: endlag::EndlagLearner::default(),
            inputs: {
                let mut c = inputcheck::InputCheck::load();
                crate::log!("[kazuyabot] méthodes d'input : {}", c.summary());
                c.apply();
                c
            },
            outcomes: outcomes::Outcomes::new(),
            opp_entry: None,
            bot_is_cpu: None,
            kz: kz::KzBrain::load(),
            kz_flags: kz::Flags::default(),
            ctrl_match: 0,
            ctrl_mismatch: 0,
            prev_status: -1,
            pending: false,
            no_poll: 0,
            last_poll_seen: 0,
            sync: SyncStats::default(),
            lab: lab::Lab::new(),
            bench: None,
            bench_mode: 0,
            live: true,
            results: false,
            was_live: true, was_live_lat: true,
            not_live: 0,
            trace_header: false,
            nn: reseau::Live::new(),
            goal_base: (0, 0, 0),
            goal_def: (0, 0),
        }
    }

    fn run_tick(&mut self) {

        crate::brain::kz::plan::start_budget();
        self.latest.frame_count += 1;
        if self.latest.frame_count == 1 { crate::log!("[kazuyabot] trace : premier tick du bot"); }
        self.tick();
        if self.latest.frame_count == 1 { crate::log!("[kazuyabot] trace : premier tick terminé"); }
    }

    fn sync_report(&mut self) -> String {
        let s = self.sync;
        self.sync = SyncStats::default();
        let avg = if s.at_poll > 0 { s.us_sum / s.at_poll } else { 0 };
        format!("{} décisions au moment de la lecture de la manette (durée moyenne {} µs, max {} µs), {} en secours dans le callback, {} callbacks en double dans une même frame (ignorés)",
                s.at_poll, avg, s.us_max, s.fallback, s.dup_callbacks)
    }

    fn report(&mut self, title: &str) {
        let st = &self.stats;
        if st.frames < 600 { return; }
        let piloted = crate::input::OVERRIDE_FRAMES.load(std::sync::atomic::Ordering::Relaxed);
        crate::log!("[kazuyabot] === {} : {} s | bot aux commandes {} s | kills {} morts {} | dégâts infligés {:.0}% reçus {:.0}% | parry {}/{} ===",
            title, st.frames / 60, piloted / 60, st.kills, st.deaths, st.dmg_dealt, st.dmg_taken, self.parry.successes, self.parry.attempts);

        if let Some(b) = self.nn.bilan() { crate::log!("[kazuyabot] {}", b); }
        if title == "FIN DE PARTIE" { self.nn.save(); }

        if title == "FIN DE PARTIE" {
            let sp = &mut self.spar;
            sp[0] += 1.0; if st.kills > st.deaths { sp[1] += 1.0; }
            sp[2] += st.kills as f32; sp[3] += st.deaths as f32; sp[4] += st.dmg_dealt; sp[5] += st.dmg_taken;
            let (ok, ko) = self.kz.dash_ewgf_stats;
            crate::log!("[kazuyabot] === CUMUL DEPUIS LE LANCEMENT ({}) : {} parties, {} gagnées | kills {} morts {} | dégâts infligés {:.0}% reçus {:.0}% (ratio {:.2}) | parry {}/{} | EWGF en dash {}/{} ===",
                if crate::input::OPP_IS_CPU.load(std::sync::atomic::Ordering::Relaxed) == 1 { "contre le CPU" } else { "contre un humain" },
                sp[0], sp[1], sp[2], sp[3], sp[4], sp[5], sp[4] / sp[5].max(1.0), self.parry.successes, self.parry.attempts, ok, ok + ko);
        }
        crate::log!("[kazuyabot]     faits : {}", self.outcomes.summary());
        crate::log!("[kazuyabot]     kazuya : {}", self.kz.summary());
        crate::log!("[kazuyabot]     inputs : {} | fins de lag apprises {}", self.inputs.summary(), self.endlag.known());
        if let Ok(mut p) = crate::input::PIPE.lock() { crate::log!("[kazuyabot]     transmission des inputs : {}", p.report()); }

        crate::log!("[kazuyabot]     inputs rattrapés (coup demandé directement au jeu) : {}", self.kz.rescued);
        let s = self.sync_report();
        crate::log!("[kazuyabot]     horloge : {}", s);
    }

    fn new_match(&mut self) {
        self.report("FIN DE PARTIE");

        self.goal_roll();
        let f = self.latest.frame_count;
        self.lab.note(f, "fin de partie");
        self.lab.flush(true, f);
        self.stats = MatchStats::default();
        self.outcomes = outcomes::Outcomes::new();
        self.opp_cpu_checked = false;
        self.was_controlling = false;
        self.ctrl_match = 0;
        self.ctrl_mismatch = 0;
        self.opp_entry = None;
        self.bot_is_cpu = None;
        crate::input::BOT_PLAYING.store(false, std::sync::atomic::Ordering::Relaxed);
        self.save_all();

        let keep_frame = self.latest.frame_count;
        self.latest = Frame::default();
        self.latest.frame_count = keep_frame;
        self.perception = human::Perception::new();
        self.plan = phases::Plan::Idle;
        self.prev_dead = false;
        self.prev_status = -1;
        self.match_state = situation::MatchState::new();
        self.kz.reset_stock();
        self.kz.watch = None;
        self.trace_header = false;
        self.nn.reset();
        self.was_live = true;
        self.not_live = 0;
        if BOT_ENTRY_ID.is_none() { self.bot_entry = None; }
        self.ident.reset();
        crate::log!("[kazuyabot] nouvelle partie détectée");
        crate::input::on_match_start();
    }

    fn goal_roll(&mut self) {
        if self.stats.frames >= 600 { self.kz.situ_report(); }
        if self.stats.frames >= 600 {
            let st = &self.stats;

            let (e0, w0, p0) = self.goal_base;
            let ks = &self.kz.stats;
            let m = goals::measure(self.outcomes.hits_of("EWGF"), ks.ewgf.saturating_sub(e0), self.outcomes.combos3, st.frames as f32 / 3600.0,
                                   ks.whiffs.saturating_sub(w0), ks.planned.saturating_sub(p0), st.dmg_dealt, st.dmg_taken, st.kills, st.deaths,
                                   goals::Extra { combos2: self.outcomes.combos2, tech_ok: self.outcomes.tech_ok, tech_missed: self.outcomes.tech_missed,
                                                  grab_tries: self.outcomes.grab_tries, grab_ok: self.outcomes.grab_ok, hits: self.outcomes.hits_total,
                                                  def_tries: self.kz.def_stats.iter().map(|x| x.0).sum::<u32>().saturating_sub(self.goal_def.0),
                                                  def_punished: self.kz.def_stats.iter().map(|x| x.1).sum::<u32>().saturating_sub(self.goal_def.1) });

            goals::end_match(m, !self.net_play);
        }
        self.goal_base = (self.kz.stats.ewgf, self.kz.stats.whiffs, self.kz.stats.planned);
        self.goal_def = (self.kz.def_stats.iter().map(|x| x.0).sum(), self.kz.def_stats.iter().map(|x| x.1).sum());
        if goals::now().is_none() { goals::start_match(); }
    }

    fn save_all(&mut self) {

        if crate::input::OPP_IS_CPU.load(std::sync::atomic::Ordering::Relaxed) == 2 && (!self.other_player || self.net_play) {
            if let Some(f) = self.opp_kind.and_then(roster::file_name) {
                crate::log::write_async(habits_path(f, self.net_play), self.opponent.to_text());
            }
        }
        if self.parry.has_data() && !self.net_play {
            if let Some(f) = self.opp_kind.and_then(roster::file_name) {
                crate::log::write_async(format!("sd:/ultimate/kazuyabot/learned/parry_{}.txt", f), self.parry.to_text());
            }
        }
        self.inputs.save();

        self.kz.save_now();
        self.endlag.save();
        if let Some(s) = &self.stage { s.save(); }
    }

    fn tick(&mut self) {

        if self.bot_is_cpu == Some(true) {
            crate::input::BOT_PLAYING.store(false, std::sync::atomic::Ordering::Relaxed);
            return;
        }
        crate::input::BOT_PLAYING.store(true, std::sync::atomic::Ordering::Relaxed);
        let mu = self.matchup.clone().unwrap_or_default();
        let body = physics::Body { weight: mu.weight, gravity: mu.gravity, fall_speed: mu.fall_speed,
                                  rage: physics::rage(self.latest.me.percent),
                                  can_tech_footstool: mu.can_tech_footstool, weak_hit_armor: mu.weak_hit_armor,
                                  escape: mu.escape_frame.max(1) };

        if crate::input::take_reset_request() {
            self.opponent = opponent_model::OpponentModel::new();
            self.me_mix = selfmix::SelfModel::new();
            self.other_player = true;
            crate::log!("[kazuyabot] nouvel adversaire : habitudes remises à zéro (la fiche du joueur gardée n est pas écrasée jusqu au redémarrage)");
        }

        let opp_dead = self.latest.opponent.status == *FIGHTER_STATUS_KIND_DEAD;
        let dead = self.latest.me.status == *FIGHTER_STATUS_KIND_DEAD || opp_dead;
        if dead && !self.prev_dead {
            if opp_dead { if let Some(s) = self.stage.as_mut() { s.observe_death(self.last_opp_pos.0, self.last_opp_pos.1); } }

            self.death_save_at = self.latest.frame_count + 100;
        }
        if self.death_save_at != 0 && self.latest.frame_count >= self.death_save_at {
            self.death_save_at = 0;

            if crate::log::live_match() { self.save_pending = true; } else { self.save_all(); }
        }
        self.prev_dead = dead;
        let bot_dead = self.latest.me.status == *FIGHTER_STATUS_KIND_DEAD;
        self.match_state.tick(&self.latest, bot_dead && !self.prev_bot_dead, opp_dead && !self.prev_opp_dead);
        if bot_dead && !self.prev_bot_dead { self.stats.deaths += 1; crate::log!("[kazuyabot] f{} MORT du bot à {:.0}% (x{:.0} y{:.0})", self.latest.frame_count, self.last_bot_pct, self.latest.me.pos_x, self.latest.me.pos_y); }
        if opp_dead && !self.prev_opp_dead { self.stats.kills += 1; crate::log!("[kazuyabot] f{} KILL à {:.0}%", self.latest.frame_count, self.stats.prev_opp); }
        self.stats.frames += 1;
        let (op, bp) = (self.latest.opponent.percent, self.latest.me.percent);
        if op > self.stats.prev_opp { self.stats.dmg_dealt += op - self.stats.prev_opp; }
        if bp > self.stats.prev_bot { self.stats.dmg_taken += bp - self.stats.prev_bot; }
        if !opp_dead { self.stats.prev_opp = op; }
        if !bot_dead { self.stats.prev_bot = bp; }
        self.prev_bot_dead = bot_dead;
        self.prev_opp_dead = opp_dead;
        if !opp_dead { self.last_opp_pos = (self.latest.opponent.pos_x, self.latest.opponent.pos_y); }
        if !bot_dead { self.last_bot_pct = self.latest.me.percent; }

        let st = self.latest.me.status;
        let posing = st == *FIGHTER_STATUS_KIND_ENTRY || st == *FIGHTER_STATUS_KIND_WIN || st == *FIGHTER_STATUS_KIND_LOSE;

        if self.live || posing || self.results { self.not_live = 0; } else { self.not_live = self.not_live.saturating_add(1); }
        let live = !posing && !self.results && (self.live || self.not_live > NOT_LIVE_MAX);
        if live != self.was_live {
            crate::log!("[kazuyabot] f{} {}", self.latest.frame_count,
                if !live && (self.results || st == *FIGHTER_STATUS_KIND_WIN || st == *FIGHTER_STATUS_KIND_LOSE) { "écran des résultats : le bot n'envoie rien, ta manette n'est pas remplacée" }
                else if !live { "le match n'a pas commencé (entrée en scène, décompte) : le bot n'envoie rien" }
                else if self.live { "GO : le match est en cours, le bot joue" }
                else { "le jeu dit « pas en cours » depuis 15 s : lecture ignorée, le bot joue" });
            self.was_live = live;

            if live { self.match_state = situation::MatchState::new(); }
            if !live { self.plan = phases::Plan::Idle; self.kz.commit = None; self.kz.watch = None; self.kz.gate = None; self.kz.cmd.cancel(); }
        }

        let wiggle_in: Option<crate::input::BotInput> = {
            let (m, o) = (&self.latest.me, &self.latest.opponent);
            let start = !live && !posing && !self.results && m.valid && o.valid && m.percent < 0.5 && o.percent < 0.5
                && self.not_live > 0 && self.not_live <= 420 && self.bot_is_cpu != Some(true);
            if start {
                let f = self.latest.frame_count;
                let x = [110i8, 0, -110, 0][((f / 5) % 4) as usize];
                let i = crate::input::BotInput { stick_x: x, ..crate::input::BotInput::neutral() };
                self.kz.note_sent(&i, f);
                self.kz.lat.observe(m.stick_x, m.stick_y, f);
                Some(i)
            } else { None }
        };
        if live && !self.was_live_lat {
            crate::log!("[kazuyabot] f{} délai des inputs au GO : {} frames ({})", self.latest.frame_count, self.kz.latency(), if self.kz.lat_extra() >= 2 { "en ligne" } else { "hors ligne" });
        }
        self.was_live_lat = live;
        if !live && wiggle_in.is_none() { crate::input::BOT_PLAYING.store(false, std::sync::atomic::Ordering::Relaxed); }

        {
            let training = !cfg!(test) && unsafe { smash::app::smashball::is_training_mode() };
            let live_match = live && !training && !cfg!(test);
            crate::log::LIVE_MATCH.store(live_match, std::sync::atomic::Ordering::Relaxed);
            if live_match { self.save_pending = true; }
            else if self.save_pending && !live {
                self.save_pending = false;
                self.death_save_at = 0;
                self.save_all();
            }
        }

        {
            let training = !cfg!(test) && unsafe { smash::app::smashball::is_training_mode() };
            let lock = live && crate::input::online_locked(crate::config::ONLINE_PLAY, training, crate::input::OPP_IS_CPU.load(std::sync::atomic::Ordering::Relaxed), self.kz.lat_extra());
            if lock != crate::input::ONLINE_LOCK.swap(lock, std::sync::atomic::Ordering::Relaxed) && lock {
                crate::log!("[kazuyabot] f{} partie en ligne contre un joueur ({} frames de délai) : cette version ne joue pas en ligne, le bot n'envoie rien", self.latest.frame_count, self.kz.latency());
            }
        }
        let controlling = crate::input::bot_in_control() && live;
        if controlling != self.was_controlling {
            crate::log!("[kazuyabot] f{} {}", self.latest.frame_count,
                if controlling { "le bot prend les commandes" } else { "le bot n'a pas les commandes : observation seulement" });
            if !controlling { self.plan = phases::Plan::Idle; }
            self.was_controlling = controlling;
        }

        if controlling {
            if let Ok(h) = crate::input::INJECTED.lock() {
                let (fx, fy) = (self.latest.me.stick_x, self.latest.me.stick_y);
                let v = |a: i8| (a as f32 / 120.0).clamp(-1.0, 1.0);
                let near = |p: &(i8, i8)| (v(p.0) - fx).abs() < 0.2 && (v(p.1) - fy).abs() < 0.2;
                if h.iter().any(|p| near(p) && (p.0 != 0 || p.1 != 0)) { self.ctrl_match = self.ctrl_match.saturating_add(1); self.ctrl_mismatch = 0; }
                else if h[..6].iter().all(|p| p.0.unsigned_abs() > 50 || p.1.unsigned_abs() > 50) && fx.abs() < 0.1 && fy.abs() < 0.1 {
                    self.ctrl_mismatch += 1;
                }

                if self.ctrl_mismatch >= 20 && self.ctrl_match < 5 {
                    crate::log!("[kazuyabot] f{} la manette du bot ne semble pas piloter son Kazuya (son stick ne suit pas)", self.latest.frame_count);
                    self.ctrl_mismatch = 0;
                }
            }
        }

        let lab_on = crate::input::LAB_ON.load(std::sync::atomic::Ordering::Relaxed);
        if lab_on != self.lab.on {
            let header = format!("{} | contre {} | stage {} | {}", if controlling { "le BOT joue (banc d'essai)" } else { "TU joues" }, mu.name,
                                 self.stage.map_or(-1, |s| s.id), if crate::input::OPP_IS_CPU.load(std::sync::atomic::Ordering::Relaxed) == 1 { "CPU" } else { "adversaire humain ?" });
            self.lab.set_on(lab_on, self.latest.frame_count, &header);
            if !lab_on { self.bench = None; self.kz.bench_route = false; }
        }

        if !controlling && live { let f = self.latest.frame_count; let (me, op) = (self.latest.me, self.latest.opponent); self.kz.observe_demo(&me, &op, f); }
        if !controlling {
            if self.lab.on {

                let raw = crate::input::raw_input_of_bot_controller();
                if self.bench.is_some() { self.bench = None; self.lab.note(self.latest.frame_count, "tu reprends la main : banc d'essai arrêté"); }
                self.lab.record(self.latest.frame_count, lab::Who::Human, &raw, &self.latest.me, &self.kz_flags, &self.latest.opponent, false);

                if !self.lab.new_macros.is_empty() {
                    for (c, x) in std::mem::take(&mut self.lab.new_macros) { self.kz.cmd.macro_installed(c, x); }
                    kz::macros::save();
                    self.kz.cmd.save();
                }
            }

            if live && crate::log::TRACE_ON.load(std::sync::atomic::Ordering::Relaxed) { self.trace_human(); }
            if live { self.nn_frame(); }
            self.perception.push(self.latest);
            if let Some(seen) = self.perception.perceived(&mut self.rng) {
                let stage = self.stage.unwrap_or_else(|| stage::Stage::new(-1));
                self.opponent.observe(&seen, &stage, mu.fall_speed);
            }
            self.parry.observe(&self.latest);
            crate::input::set(wiggle_in.unwrap_or_else(crate::input::BotInput::neutral));
            return;
        }

        self.perception.push(self.latest);
        let seen = match self.perception.perceived(&mut self.rng) { Some(f) => f, None => return };
        let stage = self.stage.unwrap_or_else(|| stage::Stage::new(-1));

        self.opponent.observe(&seen, &stage, mu.fall_speed);
        if self.latest.frame_count % 1800 == 0 {
            crate::log!("[kazuyabot] adaptation de l'adversaire : {:.0} % (0 = exploitable à fond)", self.opponent.adaptivity() * 100.0);
        }
        let s = self.latest.me.status;
        if s == *FIGHTER_STATUS_KIND_CATCH_PULL && self.prev_status != s {
            crate::log!("[kazuyabot] f{} grab réussi à {:.0} %", self.latest.frame_count, self.latest.opponent.percent);
        }
        self.prev_status = s;

        let now = self.latest;
        let danger = self.danger_pct(&stage, now.me.pos_x);
        let kill_pct = kz_kill_percent(&body, &stage.blast_zones());
        let stance = self.match_state.stance(&now, kill_pct, danger);
        let o = &now.opponent;
        if o.status == *FIGHTER_STATUS_KIND_ESCAPE_AIR { self.opp_airdodge_used = true; }
        if o.grounded || o.in_hitstun() { self.opp_airdodge_used = false; }
        self.parry.observe(&now);
        let ctx = phases::Ctx { stance, f: &seen, now: &now, mu: &mu, stage: &stage, body,
            opp_airdodge_used: self.opp_airdodge_used, parried: self.parry.just_parried(), opp_moves: self.opp_moves };
        self.me_mix.tick(now.me.in_hitstun(), stage.offstage(now.me.pos_x, now.me.pos_y), now.me.grounded);
        self.me_mix.tick_states(now.me.is_lying(), now.me.on_rebirth());
        self.kz.projectiles = projectiles::current(crate::input::BRAIN_TICKS.load(std::sync::atomic::Ordering::Relaxed));
        self.kz.observe(&now, self.kz_flags);

        if self.kz.off_mem.is_some() != self.net_play {
            self.net_play = self.kz.off_mem.is_some();
            let fiche = self.opp_kind.and_then(roster::file_name);

            self.opponent = opponent_model::OpponentModel::new();
            self.me_mix = selfmix::SelfModel::new();

            let human = crate::input::OPP_IS_CPU.load(std::sync::atomic::Ordering::Relaxed) == 2;
            let n = fiche.filter(|_| human).and_then(|f| std::fs::read_to_string(habits_path(f, self.net_play)).ok()).map_or(0, |t| self.opponent.load_text(&t));
            if self.net_play {
                crate::log!("[kazuyabot] f{} EN LIGNE : cet adversaire n'est pas le joueur gardé : sa fiche n'est ni lue ni écrite ; habitudes des adversaires en ligne de ce perso : {} observations", now.frame_count, n);
            } else {

                self.parry = parry::Parry::default();
                self.parry.set_moves(self.opp_moves);
                if let Some(t) = fiche.and_then(|f| std::fs::read_to_string(format!("sd:/ultimate/kazuyabot/learned/parry_{}.txt", f)).ok()) { self.parry.load_text(&t); }
                crate::log!("[kazuyabot] f{} hors ligne : fiche du joueur gardé relue ({} observations), timings de parry hors ligne relus", now.frame_count, n);
            }
        }
        kz::play::learn_flight(&ctx, &mut self.kz);
        let mut detail = false;

        let survival = now.me.in_hitstun() || now.me.is_held() || (!now.me.grounded && stage.offstage(now.me.pos_x, now.me.pos_y));

        let mode = crate::input::LAB_MODE.load(std::sync::atomic::Ordering::Relaxed);
        if self.bench.is_some() && mode != self.bench_mode {
            self.bench = None;
            self.lab.note(self.latest.frame_count, crate::input::lab_mode_name(mode));
        }
        self.bench_mode = mode;

        self.kz.in_bench = self.lab.on && mode == 1;
        let mut input = if self.lab.on {
            let hints = self.lab.hints.clone();
            if self.bench.is_none() && crate::input::LAB_MODE.load(std::sync::atomic::Ordering::Relaxed) == 3 { kz::bench::set_night_extra(&self.kz); }
            let b = self.bench.get_or_insert_with(|| kz::bench::Bench::with_hints(&hints));
            let (i, d) = b.step(&ctx, &mut self.kz);
            for s in b.notes.drain(..) { self.lab.notes.push(s); }

            if b.save_wanted { b.save_wanted = false; self.kz.save_now(); }
            detail = d;
            if survival || b.play_normal {
                kz::play::decide(&ctx, &mut self.kz, &mut self.opponent, &mut self.me_mix, &mut self.plan, &mut self.rng)
            } else {
                self.plan = phases::Plan::Idle;
                i
            }
        } else {
            kz::play::decide(&ctx, &mut self.kz, &mut self.opponent, &mut self.me_mix, &mut self.plan, &mut self.rng)
        };

        if !self.lab.on { input = self.shield_bridge.apply(&now, input, self.kz.lat_extra()); }
        if !self.lab.on { if let Some(i) = self.parry.decide(&now, &input, &mut self.rng) { input = i; } }
        let sent = human::apply_execution_noise(input, &mut self.rng);

        crate::input::BOT_GROUNDED.store(now.me.grounded && now.me.status != *FIGHTER_STATUS_KIND_JUMP_SQUAT,
                                         std::sync::atomic::Ordering::Relaxed);

        self.inputs.tick(&sent, &now.me, now.frame_count);
        let p = &now.me;

        let raw = self.lab.on && self.bench.as_ref().map_or(false, |b| b.measures_inputs());
        if crate::input::bot_in_control() && !raw { self.kz.plan_rescue(now.frame_count, p); } else { self.kz.rescue_req = None; }
        self.kz.cmd.lat = if self.kz.lat.measured() { self.kz.lat_extra() as u64 } else { 0 };
        phases::LAT_NOW.store(self.kz.cmd.lat.min(9) as u8, std::sync::atomic::Ordering::Relaxed);

        crate::input::LAT_NOW.store((self.kz.cmd.lat as u32 + 1).min(10), std::sync::atomic::Ordering::Relaxed);
        self.kz.cmd.tick(p.status, now.frame_count, p.in_hitstun() || p.is_held() || !p.grounded, p.cat4);
        if self.inputs.changed { self.inputs.apply(); }
        self.kz.note_sent(&sent, now.frame_count);
        if self.lab.on {
            let m = crate::input::to_mapped(&sent);
            self.lab.record(now.frame_count, lab::Who::Bot, &m, &now.me, &self.kz_flags, &now.opponent, detail);
        }
        crate::input::set(sent);

        if crate::log::TRACE_ON.load(std::sync::atomic::Ordering::Relaxed) { self.trace_frame(&now, &sent, &ctx.world()); }
        self.nn_frame();

        if sent.shield && !now.me.grounded && (now.me.is_tumbling() || now.me.in_hitstun()) && self.me_mix.tech_press.is_some() {
            self.outcomes.tech_pressed(now.frame_count);
        }
        self.outcomes.tick(&now);
        if now.frame_count % 3600 == 0 { self.report("BILAN DE LA MINUTE"); }
    }

    fn nn_frame(&mut self) {
        let (k, o, f) = (self.latest.me, self.latest.opponent, self.latest.frame_count);
        if !k.valid || !o.valid { return; }
        let obs = |p: &FighterSnapshot| reseau::Obs {
            x: p.pos_x, y: p.pos_y, vx: p.speed_x, vy: p.speed_y, cls: reseau::classe(&kz::cmd::status_name(p.status)), mf: p.motion_frame,
            grounded: p.grounded, right: p.facing >= 0.0, can_act: p.can_act, invuln: p.invuln, hitstun: p.hitstun_left.max(0.0),
            lag: p.lag_left as f32, pct: p.percent,
        };
        if f % reseau::STEP != 0 { return; }
        self.nn.tick(f, obs(&k), obs(&o));
        if crate::log::TRACE_ON.load(std::sync::atomic::Ordering::Relaxed) {
            let fl = |p: &FighterSnapshot| format!("{}{}{}{}", if p.grounded { 'g' } else { 'a' }, if p.facing >= 0.0 { '>' } else { '<' },
                if p.can_act { "c" } else { "" }, if p.invuln { "i" } else { "" });
            let name = |s: i32| kz::cmd::status_name(s).replace(' ', "_");
            crate::log::data(format!("{} K {:.1} {:.1} {:+.2} {:+.2} {} {:.0} {} {:.0} | O {:.1} {:.1} {:+.2} {:+.2} {} {:.0} h{:.0} l{} {} {:.0}",
                f, k.pos_x, k.pos_y, k.speed_x, k.speed_y, name(k.status), k.motion_frame, fl(&k), k.percent,
                o.pos_x, o.pos_y, o.speed_x, o.speed_y, name(o.status), o.motion_frame, o.hitstun_left.max(0.0), o.lag_left, fl(&o), o.percent));
        }
    }

    fn trace_human(&mut self) {
        if !self.trace_header {
            self.trace_header = true;
            crate::log::trace(format!("# TRACE {} (HUMAIN aux commandes) : frame | K x y vx vy statut frame_anim drapeaux | O x y vx vy statut frame_anim hitstun lag drapeaux % | S-- | HUMAIN | stick", crate::log::version()));
        }
        let fl = |p: &FighterSnapshot| format!("{}{}{}{}{}", if p.grounded { 'g' } else { 'a' }, if p.facing >= 0.0 { '>' } else { '<' },
            if p.can_act { "c" } else { "" }, if p.invuln { "i" } else { "" }, if p.in_hitlag { "s" } else { "" });
        let name = |s: i32| kz::cmd::status_name(s).replace(' ', "_");
        let (k, o) = (&self.latest.me, &self.latest.opponent);
        crate::log::trace(format!("{} K {:.1} {:.1} {:+.2} {:+.2} {} {:.0} {} | O {:.1} {:.1} {:+.2} {:+.2} {} {:.0} h{:.0} l{} {} {:.0} | S-- | HUMAIN | {:.0},{:.0} ",
            self.latest.frame_count, k.pos_x, k.pos_y, k.speed_x, k.speed_y, name(k.status), k.motion_frame, fl(k),
            o.pos_x, o.pos_y, o.speed_x, o.speed_y, name(o.status), o.motion_frame, o.hitstun_left.max(0.0), o.lag_left, fl(o), o.percent,
            k.stick_x * 127.0, k.stick_y * 127.0));
    }

    fn trace_frame(&mut self, now: &Frame, sent: &crate::input::BotInput, w: &planner::World) {
        if !self.trace_header {
            self.trace_header = true;
            crate::log::trace(format!("# TRACE {} : frame | K x y vx vy statut frame_anim drapeaux | O x y vx vy statut frame_anim hitstun lag drapeaux % | S sol vu par le planificateur (K, O : 1 = sur un sol) | P plan (coup, bouton dans, contact dans) | I stick boutons | drapeaux : g sol / a air, > ou < orientation, c libre, i intangible, s figé (hitlag)",
                                      crate::log::version()));
            if let Some(st) = self.stage {
                crate::log::trace(format!("# stage {} : {} | écart plateformes {:.2} | blast zones {:.0} {:.0} {:.0} {:.0}", st.id, st.describe(), st.plat_dy, st.bz_left, st.bz_right, st.bz_top, st.bz_bottom));
            }
        }
        let fl = |p: &FighterSnapshot| format!("{}{}{}{}{}", if p.grounded { 'g' } else { 'a' }, if p.facing >= 0.0 { '>' } else { '<' },
            if p.can_act { "c" } else { "" }, if p.invuln { "i" } else { "" }, if p.in_hitlag { "s" } else { "" });
        let name = |s: i32| kz::cmd::status_name(s).replace(' ', "_");
        let (k, o) = (&now.me, &now.opponent);
        let f = now.frame_count;
        let plan = match self.kz.watch {
            Some(wt) => format!("{}@{}/{}", kz::data::get(wt.mv).name.replace(' ', "_"), wt.press_at as i64 - f as i64, wt.hit_at as i64 - f as i64),
            None => if matches!(self.plan, phases::Plan::Running { .. }) { "mouvement".to_string() } else { "-".to_string() },
        };
        let mut btn = String::new();
        if sent.attack { btn.push('A'); }
        if sent.special { btn.push('B'); }
        if sent.jump { btn.push('J'); }
        if sent.shield { btn.push('S'); }
        if sent.grab { btn.push('G'); }
        if sent.cstick_x != 0 || sent.cstick_y != 0 { btn.push_str(&format!("c{},{}", sent.cstick_x, sent.cstick_y)); }
        if sent.raw.is_some() { btn.push('m'); }
        crate::log::trace(format!("{} K {:.1} {:.1} {:+.2} {:+.2} {} {:.0} {} | O {:.1} {:.1} {:+.2} {:+.2} {} {:.0} h{:.0} l{} {} {:.0} | S{}{} | {} | {},{} {}",
            f, k.pos_x, k.pos_y, k.speed_x, k.speed_y, name(k.status), k.motion_frame, fl(k),
            o.pos_x, o.pos_y, o.speed_x, o.speed_y, name(o.status), o.motion_frame, o.hitstun_left.max(0.0), o.lag_left, fl(o), o.percent,
            w.on_floor(k.pos_x, k.pos_y) as u8, w.on_floor(o.pos_x, o.pos_y) as u8, plan, sent.stick_x, sent.stick_y, btn));
    }

    fn danger_pct(&mut self, stage: &stage::Stage, x: f32) -> f32 {
        let kind = self.opp_kind.unwrap_or(-1);
        if self.danger.map_or(true, |d| d.0 != kind || d.1 != stage.id) {
            let me = kz::body(0.0);
            let bz = stage.blast_zones();
            let edge = stage.edge_right - 10.0;
            let kill_at = |x: f32| -> f32 {
                let mut best = 250.0f32;
                for m in self.opp_moves.iter().filter(|m| m.fkb == 0 && m.first <= 40 && !m.charged) {
                    let (mut lo, mut hi) = (0.0f32, best);
                    if !physics::kills(&m.hit, hi, &me, x, 0.0, 1.0, true, &bz) { continue; }
                    for _ in 0..9 { let mid = (lo + hi) / 2.0; if physics::kills(&m.hit, mid, &me, x, 0.0, 1.0, true, &bz) { hi = mid } else { lo = mid } }
                    best = best.min(hi);
                }
                best
            };
            let (c, e) = if self.opp_moves.is_empty() { (130.0, 100.0) } else { (kill_at(stage.center()), kill_at(edge)) };
            crate::log!("[kazuyabot] ses coups tuent le bot vers {:.0} % au centre, {:.0} % au rebord", c, e);
            self.danger = Some((kind, stage.id, c, e));
        }
        let (_, _, c, e) = self.danger.unwrap();
        let t = (1.0 - stage.dist_to_edge(x) / 60.0).clamp(0.0, 1.0);
        c + (e - c) * t
    }
}

fn kz_kill_percent(body: &physics::Body, bz: &physics::BlastZones) -> f32 {
    static CACHE: Mutex<Option<([u32; 4], f32)>> = Mutex::new(None);
    let key = [body.weight.to_bits(), body.gravity.to_bits(), bz.top.to_bits(), bz.right.to_bits()];
    if let Ok(c) = CACHE.lock() { if let Some((k, v)) = *c { if k == key { return v; } } }
    let m = kz::data::get(kz::data::K::Usmash);
    let w = planner::World { edges: (-60.0, 60.0), bz: *bz, plats: [(0.0, 0.0, 0.0); 4], n_plats: 0 };
    let (mut lo, mut hi) = (0.0f32, 300.0f32);
    for _ in 0..10 {
        let mid = (lo + hi) / 2.0;
        if kz::plan::kills(&m.hit_g, mid, body, 0.0, 0.0, 1.0, true, &w, 1.0, false) { hi = mid } else { lo = mid }
    }
    if let Ok(mut c) = CACHE.lock() { *c = Some((key, hi)); }
    hi
}

fn habits_path(fiche: &str, net: bool) -> String {
    format!("sd:/ultimate/kazuyabot/learned/joueur_{}{}.txt", if net { "en_ligne_" } else { "" }, fiche)
}
