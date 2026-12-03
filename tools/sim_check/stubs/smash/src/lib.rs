#![allow(non_snake_case)]
pub mod lib { pub mod lua_const {
 pub struct C(pub i32); impl std::ops::Deref for C { type Target=i32; fn deref(&self)->&i32{&self.0} }
 pub const FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID: C = C(0);
 pub const KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN: C = C(1);
 pub const FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME: C = C(2);
 pub const SITUATION_KIND_GROUND: C = C(3);
 pub const FIGHTER_STATUS_KIND_GUARD: C = C(4);
 pub const FIGHTER_STATUS_KIND_GUARD_ON: C = C(5);
 pub const FIGHTER_STATUS_KIND_CLIFF_WAIT: C = C(6);
 pub const FIGHTER_STATUS_KIND_CLIFF_CATCH: C = C(7);
 pub const FIGHTER_STATUS_KIND_CLIFF_CLIMB: C = C(8);
 pub const FIGHTER_STATUS_KIND_CLIFF_ESCAPE: C = C(9);
 pub const FIGHTER_STATUS_KIND_CLIFF_JUMP1: C = C(10);
 pub const FIGHTER_STATUS_KIND_CLIFF_ATTACK: C = C(11);
 pub const FIGHTER_STATUS_KIND_FALL: C = C(12);
 pub const FIGHTER_STATUS_KIND_PASSIVE: C = C(13);
 pub const FIGHTER_STATUS_KIND_PASSIVE_FB: C = C(14);
 pub const FIGHTER_STATUS_KIND_DOWN: C = C(15);
 pub const FIGHTER_KIND_POPO: C = C(16);
 pub const FIGHTER_KIND_NANA: C = C(17);
 pub const FIGHTER_STATUS_KIND_CATCH_WAIT: C = C(18);
 pub const FIGHTER_STATUS_KIND_ATTACK_DASH: C = C(19);
 pub const FIGHTER_STATUS_KIND_ATTACK_HI3: C = C(20);
 pub const FIGHTER_POPO_STATUS_KIND_SPECIAL_S_PARTNER: C = C(21);
 pub const FIGHTER_STATUS_KIND_SPECIAL_S: C = C(22);
 pub const FIGHTER_STATUS_KIND_DEAD: C = C(23);
 pub const FIGHTER_KIND_MARIO: C = C(24);
 pub const FIGHTER_KIND_FOX: C = C(25);
 pub const FIGHTER_KIND_PIKACHU: C = C(26);
 pub const FIGHTER_KIND_PALUTENA: C = C(27);
 pub const FIGHTER_KIND_SNAKE: C = C(28);
 pub const FIGHTER_KIND_KOOPA: C = C(29);
 pub const FIGHTER_KIND_CLOUD: C = C(30);
pub const FIGHTER_STATUS_KIND_ICE: C = C(99);
pub const FIGHTER_STATUS_KIND_ENTRY: C = C(1110);
pub const FIGHTER_STATUS_KIND_WIN: C = C(1111);
pub const FIGHTER_STATUS_KIND_LOSE: C = C(1112);
pub const FIGHTER_STATUS_KIND_SHIELD_BREAK_DOWN: C = C(1102);
pub const FIGHTER_STATUS_KIND_FURAFURA_STAND: C = C(1101);
pub const FIGHTER_STATUS_KIND_FURAFURA: C = C(1100);
pub const FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD: C = C(996);
pub const FIGHTER_STATUS_KIND_REBIRTH: C = C(995);
pub const FIGHTER_STATUS_KIND_CAPTURE_WAIT: C = C(951);
pub const FIGHTER_STATUS_KIND_CAPTURE_PULLED: C = C(950);
pub const FIGHTER_STATUS_KIND_WAIT: C = C(900);
pub const FIGHTER_STATUS_KIND_DOWN_STAND: C = C(800);
pub const FIGHTER_STATUS_KIND_DOWN_STAND_FB: C = C(801);
pub const FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK: C = C(802);
pub const FIGHTER_STATUS_KIND_DOWN_WAIT: C = C(803);
pub const FIGHTER_STATUS_KIND_GUARD_DAMAGE: C = C(804);
pub const FIGHTER_STATUS_KIND_DASH: C = C(805);
pub const FIGHTER_STATUS_KIND_RUN: C = C(806);
pub const FIGHTER_STATUS_KIND_JUMP_SQUAT: C = C(807);
pub const FIGHTER_STATUS_KIND_SPECIAL_N: C = C(808);
pub const FIGHTER_STATUS_KIND_SPECIAL_HI: C = C(809);
pub const FIGHTER_COMMAND_ATTACK_AIR_KIND_LW: C = C(700);
pub const FIGHTER_KIND_BAYONETTA: C = C(500);
pub const FIGHTER_KIND_BRAVE: C = C(501);
pub const FIGHTER_KIND_BUDDY: C = C(502);
pub const FIGHTER_KIND_CAPTAIN: C = C(503);
pub const FIGHTER_KIND_CHROM: C = C(504);
pub const FIGHTER_KIND_DAISY: C = C(506);
pub const FIGHTER_KIND_DEDEDE: C = C(507);
pub const FIGHTER_KIND_DEMON: C = C(508);
pub const FIGHTER_KIND_DIDDY: C = C(509);
pub const FIGHTER_KIND_DOLLY: C = C(510);
pub const FIGHTER_KIND_DONKEY: C = C(511);
pub const FIGHTER_KIND_DUCKHUNT: C = C(512);
pub const FIGHTER_KIND_EDGE: C = C(513);
pub const FIGHTER_KIND_EFLAME: C = C(514);
pub const FIGHTER_KIND_ELIGHT: C = C(515);
pub const FIGHTER_KIND_FALCO: C = C(516);
pub const FIGHTER_KIND_GAMEWATCH: C = C(518);
pub const FIGHTER_KIND_GANON: C = C(519);
pub const FIGHTER_KIND_GAOGAEN: C = C(520);
pub const FIGHTER_KIND_GEKKOUGA: C = C(521);
pub const FIGHTER_KIND_IKE: C = C(522);
pub const FIGHTER_KIND_INKLING: C = C(523);
pub const FIGHTER_KIND_JACK: C = C(524);
pub const FIGHTER_KIND_KAMUI: C = C(525);
pub const FIGHTER_KIND_KEN: C = C(526);
pub const FIGHTER_KIND_KIRBY: C = C(527);
pub const FIGHTER_KIND_KOOPAJR: C = C(529);
pub const FIGHTER_KIND_KROOL: C = C(530);
pub const FIGHTER_KIND_LINK: C = C(531);
pub const FIGHTER_KIND_LITTLEMAC: C = C(532);
pub const FIGHTER_KIND_LUCARIO: C = C(533);
pub const FIGHTER_KIND_LUCAS: C = C(534);
pub const FIGHTER_KIND_LUCINA: C = C(535);
pub const FIGHTER_KIND_LUIGI: C = C(536);
pub const FIGHTER_KIND_MARIOD: C = C(538);
pub const FIGHTER_KIND_MARTH: C = C(539);
pub const FIGHTER_KIND_MASTER: C = C(540);
pub const FIGHTER_KIND_METAKNIGHT: C = C(541);
pub const FIGHTER_KIND_MEWTWO: C = C(542);
pub const FIGHTER_KIND_MIIFIGHTER: C = C(543);
pub const FIGHTER_KIND_MIIGUNNER: C = C(544);
pub const FIGHTER_KIND_MIISWORDSMAN: C = C(545);
pub const FIGHTER_KIND_MURABITO: C = C(546);
pub const FIGHTER_KIND_NESS: C = C(547);
pub const FIGHTER_KIND_PACKUN: C = C(548);
pub const FIGHTER_KIND_PACMAN: C = C(549);
pub const FIGHTER_KIND_PEACH: C = C(551);
pub const FIGHTER_KIND_PFUSHIGISOU: C = C(552);
pub const FIGHTER_KIND_PICHU: C = C(553);
pub const FIGHTER_KIND_PICKEL: C = C(554);
pub const FIGHTER_KIND_PIKMIN: C = C(556);
pub const FIGHTER_KIND_PIT: C = C(557);
pub const FIGHTER_KIND_PITB: C = C(558);
pub const FIGHTER_KIND_PLIZARDON: C = C(559);
pub const FIGHTER_KIND_PURIN: C = C(561);
pub const FIGHTER_KIND_PZENIGAME: C = C(562);
pub const FIGHTER_KIND_REFLET: C = C(563);
pub const FIGHTER_KIND_RICHTER: C = C(564);
pub const FIGHTER_KIND_RIDLEY: C = C(565);
pub const FIGHTER_KIND_ROBOT: C = C(566);
pub const FIGHTER_KIND_ROCKMAN: C = C(567);
pub const FIGHTER_KIND_ROSETTA: C = C(568);
pub const FIGHTER_KIND_ROY: C = C(569);
pub const FIGHTER_KIND_RYU: C = C(570);
pub const FIGHTER_KIND_SAMUS: C = C(571);
pub const FIGHTER_KIND_SAMUSD: C = C(572);
pub const FIGHTER_KIND_SHEIK: C = C(573);
pub const FIGHTER_KIND_SHIZUE: C = C(574);
pub const FIGHTER_KIND_SHULK: C = C(575);
pub const FIGHTER_KIND_SIMON: C = C(576);
pub const FIGHTER_KIND_SONIC: C = C(578);
pub const FIGHTER_KIND_SZEROSUIT: C = C(579);
pub const FIGHTER_KIND_TANTAN: C = C(580);
pub const FIGHTER_KIND_TOONLINK: C = C(581);
pub const FIGHTER_KIND_TRAIL: C = C(582);
pub const FIGHTER_KIND_WARIO: C = C(583);
pub const FIGHTER_KIND_WIIFIT: C = C(584);
pub const FIGHTER_KIND_WOLF: C = C(585);
pub const FIGHTER_KIND_YOSHI: C = C(586);
pub const FIGHTER_KIND_YOUNGLINK: C = C(587);
pub const FIGHTER_KIND_ZELDA: C = C(588);
pub const FIGHTER_STATUS_KIND_ESCAPE_AIR: C = C(400);
pub const FIGHTER_STATUS_KIND_JUMP_AERIAL: C = C(401);
pub const FIGHTER_STATUS_KIND_LANDING: C = C(402);
pub const FIGHTER_STATUS_KIND_ATTACK: C = C(300);
pub const FIGHTER_STATUS_KIND_ATTACK_S3: C = C(301);
pub const FIGHTER_STATUS_KIND_ATTACK_LW3: C = C(302);
pub const FIGHTER_STATUS_KIND_ATTACK_S4: C = C(303);
pub const FIGHTER_STATUS_KIND_ATTACK_HI4: C = C(304);
pub const FIGHTER_STATUS_KIND_ATTACK_LW4: C = C(305);
pub const FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR: C = C(306);
pub const FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL: C = C(307);
pub const FIGHTER_STATUS_KIND_CATCH_TURN: C = C(308);
pub const FIGHTER_STATUS_KIND_ESCAPE: C = C(309);
pub const FIGHTER_STATUS_KIND_CATCH_DASH: C = C(200);
pub const FIGHTER_STATUS_KIND_CATCH: C = C(201);
pub const FIGHTER_STATUS_KIND_ATTACK_AIR: C = C(202);
pub const FIGHTER_COMMAND_ATTACK_AIR_KIND_F: C = C(203);
pub const FIGHTER_COMMAND_ATTACK_AIR_KIND_B: C = C(204);
pub const FIGHTER_COMMAND_ATTACK_AIR_KIND_HI: C = C(205);
pub const FIGHTER_STATUS_KIND_SPECIAL_LW: C = C(206);
pub const FIGHTER_STATUS_KIND_ESCAPE_F: C = C(207);
pub const FIGHTER_STATUS_KIND_ESCAPE_B: C = C(208);
pub const FIGHTER_STATUS_KIND_TURN_DASH: C = C(209);
pub const FIGHTER_STATUS_KIND_WALK: C = C(210);
pub const FIGHTER_STATUS_KIND_GUARD_OFF: C = C(211);
pub const MODEL_COLOR_TYPE_COLOR_BLEND: C = C(214);
pub const FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT: C = C(212);
pub const FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX: C = C(213);
pub const FIGHTER_STATUS_KIND_STANDBY: C = C(215);
pub const FIGHTER_STATUS_KIND_WALK_BRAKE: C = C(216);
pub const FIGHTER_STATUS_KIND_RUN_BRAKE: C = C(217);
pub const FIGHTER_STATUS_KIND_TURN: C = C(218);
pub const FIGHTER_STATUS_KIND_TURN_RUN: C = C(219);
pub const FIGHTER_STATUS_KIND_TURN_RUN_BRAKE: C = C(220);
pub const FIGHTER_STATUS_KIND_FALL_AERIAL: C = C(221);
pub const FIGHTER_STATUS_KIND_SQUAT: C = C(222);
pub const FIGHTER_STATUS_KIND_SQUAT_WAIT: C = C(223);
pub const FIGHTER_STATUS_KIND_SQUAT_RV: C = C(224);
pub const FIGHTER_STATUS_KIND_LANDING_LIGHT: C = C(225);
pub const FIGHTER_STATUS_KIND_JUMP: C = C(226);
pub const FIGHTER_STATUS_KIND_CATCH_PULL: C = C(227);
pub const FIGHTER_STATUS_KIND_DAMAGE_FLY: C = C(228);
pub const FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL: C = C(229);
pub const FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR: C = C(230);
pub const FIGHTER_STATUS_KIND_DAMAGE_FALL: C = C(231);
pub const FIGHTER_STATUS_KIND_DOWN_WAIT_CONTINUE: C = C(232);
pub const FIGHTER_STATUS_KIND_DOWN_CONTINUE: C = C(233);
pub const FIGHTER_STATUS_KIND_CAPTURE_DAMAGE: C = C(234);
pub const FIGHTER_STATUS_KIND_BURY: C = C(235);
pub const FIGHTER_STATUS_KIND_BURY_WAIT: C = C(236);
pub const FIGHTER_STATUS_KIND_CATCH_ATTACK: C = C(237);
pub const FIGHTER_STATUS_KIND_CATCH_DASH_PULL: C = C(238);
pub const FIGHTER_STATUS_KIND_THROW: C = C(239);
pub const FIGHTER_STATUS_KIND_ATTACK_S4_START: C = C(240);
pub const FIGHTER_STATUS_KIND_ATTACK_S4_HOLD: C = C(241);
pub const FIGHTER_STATUS_KIND_ATTACK_HI4_START: C = C(242);
pub const FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD: C = C(243);
pub const FIGHTER_STATUS_KIND_ATTACK_LW4_START: C = C(244);
pub const FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD: C = C(245);
pub const FIGHTER_STATUS_KIND_PASSIVE_WALL: C = C(246);
pub const FIGHTER_STATUS_KIND_FALL_SPECIAL: C = C(247);
pub const KINETIC_ENERGY_RESERVE_ATTRIBUTE_ALL: C = C(-1);
pub const FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_DISABLE_AIR_SPECIAL_HI: C = C(0x200000EB);
pub const FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_DISABLE_AIR_SPECIAL_S: C = C(0x200000EA);
pub const FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_ENABLE_RAGE_SYSTEM: C = C(0x200000E3);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_COMBO: C = C(0x1F0);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE: C = C(0x1FD);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_CATCH: C = C(0x1FE);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_GROUND: C = C(0x200);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_1: C = C(0x1F8);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_2: C = C(0x1F9);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_3: C = C(0x1FA);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_SQUAT_4: C = C(0x1FB);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_1: C = C(0x1F2);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_2: C = C(0x1F3);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_3: C = C(0x1F4);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_4: C = C(0x1F5);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_5: C = C(0x1F6);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STAND_6: C = C(0x1F7);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP: C = C(0x1EB);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2: C = C(0x1EC);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F: C = C(0x1ED);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2L: C = C(0x1EE);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S: C = C(0x1EF);
pub const FIGHTER_DEMON_STATUS_KIND_CATCH_COMMAND: C = C(0x201);
pub const FIGHTER_DEMON_STATUS_KIND_DASH_BACK: C = C(0x1E9);
pub const FIGHTER_DEMON_STATUS_KIND_MISS_FOOT_BACK: C = C(0x1E8);
pub const FIGHTER_DOLLY_STATUS_KIND_TURN_AUTO: C = C(0x1E4);
pub const FIGHTER_DOLLY_STATUS_KIND_SQUAT_TURN_AUTO: C = C(0x1E5);
pub const FIGHTER_DOLLY_STATUS_KIND_WALK_BACK: C = C(0x1E6);
pub const FIGHTER_DOLLY_STATUS_KIND_WALK_BRAKE_BACK: C = C(0x1E7);
pub const FIGHTER_DOLLY_STATUS_KIND_MISS_FOOT_BACK: C = C(0x1E8);
pub const FIGHTER_DOLLY_STATUS_KIND_DASH_BACK: C = C(0x1E9);
pub const FIGHTER_DOLLY_STATUS_KIND_TURN_RUN_BACK: C = C(0x1EA);
pub const FIGHTER_RYU_STATUS_KIND_TURN_AUTO: C = C(0x1E4);
pub const FIGHTER_RYU_STATUS_KIND_SQUAT_TURN_AUTO: C = C(0x1E5);
pub const FIGHTER_RYU_STATUS_KIND_WALK_BACK: C = C(0x1E6);
pub const FIGHTER_RYU_STATUS_KIND_WALK_BRAKE_BACK: C = C(0x1E7);
pub const FIGHTER_RYU_STATUS_KIND_MISS_FOOT_BACK: C = C(0x1E8);
pub const FIGHTER_RYU_STATUS_KIND_DASH_BACK: C = C(0x1E9);
pub const FIGHTER_RYU_STATUS_KIND_TURN_RUN_BACK: C = C(0x1EA);
pub const FIGHTER_DEMON_STATUS_KIND_FLASH_PUNCH: C = C(0x1F1);
pub const FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_RISE: C = C(0x20B);
pub const FIGHTER_DEMON_STATUS_KIND_SPECIAL_HI_FALL: C = C(0x20C);
pub const FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_GROUND: C = C(0x20F);
pub const FIGHTER_DEMON_STATUS_KIND_SPECIAL_N_AIR_SHOOT: C = C(0x206);
pub const FIGHTER_DEMON_STATUS_KIND_SPECIAL_N_GROUND_SHOOT: C = C(0x204);
pub const FIGHTER_DEMON_STATUS_KIND_SPECIAL_S_HIT: C = C(0x207);
pub const FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO: C = C(0x1E5);
pub const FIGHTER_DEMON_STATUS_KIND_THROW_COMMAND: C = C(0x202);
pub const FIGHTER_DEMON_STATUS_KIND_TURN_AUTO: C = C(0x1E4);
pub const FIGHTER_DEMON_STATUS_KIND_TURN_RUN_BACK: C = C(0x1EA);
pub const FIGHTER_DEMON_STATUS_KIND_WALK_BACK: C = C(0x1E6);
pub const FIGHTER_DEMON_STATUS_KIND_WALK_BRAKE_BACK: C = C(0x1E7);
pub const FIGHTER_DEMON_STATUS_ATTACK_STEP_WORK_INT_CANCEL_FRAME: C = C(0x11000005);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_LW3_CANCEL: C = C(0x1FC);
pub const FIGHTER_SPECIAL_COMMAND_USER_INSTANCE_WORK_ID_FLOAT_OPPONENT_LR_1ON1: C = C(0x4C);
pub const WEAPON_INSTANCE_WORK_ID_INT_ACTIVATE_FOUNDER_ID: C = C(0x10000001);

pub const FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_CATCH: C = C(0x20D);
pub const FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_FALL: C = C(0x20E);
pub const FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE: C = C(0x23);
pub const FIGHTER_STATUS_KIND_DAMAGE: C = C(0x47);
pub const FIGHTER_STATUS_KIND_DAMAGE_AIR: C = C(0x48);
pub const FIGHTER_STATUS_KIND_DEMON_DIVED: C = C(0x1CA);
pub const FIGHTER_STATUS_KIND_THROWN: C = C(0x46);
pub const FIGHTER_DEMON_STATUS_ATTACK_STEP_FLAG_CANCEL: C = C(0x21000011);
pub const FIGHTER_DEMON_STATUS_ATTACK_STEP_FLAG_NEUTRAL: C = C(0x2100000D);
pub const FIGHTER_DEMON_STATUS_ATTACK_STEP_WORK_INT_HOLD_FRAME: C = C(0x11000006);
pub const FIGHTER_DEMON_STATUS_KIND_ATTACK_RAGE_FALL: C = C(0x1FF);
pub const FIGHTER_STATUS_KIND_SQUAT_B: C = C(0x14);
pub const FIGHTER_STATUS_KIND_SQUAT_F: C = C(0x13);

pub const FIGHTER_STATUS_KIND_SHIELD_BREAK_FALL: C = C(0x5D);
pub const FIGHTER_STATUS_KIND_SHIELD_BREAK_FLY: C = C(0x5C);
pub const FIGHTER_STATUS_KIND_SLIP: C = C(1200);
pub const FIGHTER_STATUS_KIND_SLIP_WAIT: C = C(1201);
pub const FIGHTER_STATUS_KIND_FINAL: C = C(1202);
pub const FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_GUARD_ON: C = C(1203);
pub const FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ESCAPE_AIR: C = C(1204);
pub const FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ATTACK_AIR: C = C(1205);
pub const FIGHTER_STATUS_KIND_STOP_WALL: C = C(1206);
pub const FIGHTER_STATUS_KIND_STOP_CEIL: C = C(1207);
pub const FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR: C = C(1208);
pub const FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U: C = C(1209);
pub const FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D: C = C(1210);
pub const FIGHTER_STATUS_KIND_PASSIVE_WALL_JUMP: C = C(1211);
pub const FIGHTER_STATUS_KIND_PASSIVE_CEIL: C = C(1212);
pub const CONTROL_PAD_BUTTON_GUARD: C = C(1213);
pub const FIGHTER_INSTANCE_WORK_ID_INT_INVALID_PARALYZE_FRAME: C = C(1214);
pub const FIGHTER_STATUS_DAMAGE_WORK_INT_ESCAPE_DISABLE_FRAME: C = C(1215);
pub const FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_SPEED_UP: C = C(1216);
pub const FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_SPEED_UP_MAG: C = C(1217);
pub const FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME_LAST: C = C(1218);
pub const FIGHTER_STATUS_DAMAGE_WORK_INT_ATTACK_DISABLE_FRAME: C = C(1219);
pub const CONTROL_PAD_BUTTON_JUMP: C = C(1220);
pub const FIGHTER_STATUS_KIND_TREAD_DAMAGE: C = C(1221);
pub const FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR: C = C(1222);
pub const FIGHTER_STATUS_KIND_TREAD_DAMAGE_RV: C = C(1223);
pub const FIGHTER_STATUS_KIND_TREAD_FALL: C = C(1224);
pub const FIGHTER_STATUS_KIND_TREAD_JUMP: C = C(1225);
pub const GROUND_CORRECT_KIND_AIR: C = C(1300);
pub const FIGHTER_STATUS_KIND_OTTOTTO: C = C(1301);
pub const FIGHTER_STATUS_KIND_OTTOTTO_WAIT: C = C(1302);
pub const SITUATION_KIND_AIR: C = C(1303);
pub const FIGHTER_STATUS_KIND_CLIFF_JUMP2: C = C(1304);

}}
pub const fn hash40(s: &str) -> u64 { s.len() as u64 }
pub mod phx { #[repr(C)] #[derive(Clone, Copy, Debug, Default)] pub struct Vector2f { pub x: f32, pub y: f32 } #[repr(C)] #[derive(Clone, Copy, Debug, Default)] pub struct Vector3f { pub x: f32, pub y: f32, pub z: f32 } }
pub mod app {
 #[repr(C)] pub struct BattleObjectModuleAccessor { pub vtable: u64, pub battle_object_id: u32 }
 pub struct FighterManager { pub _address: u64 }
 pub struct FighterInformation { pub _address: u64 }
 #[derive(Clone, Copy)] pub struct FighterEntryID(pub i32);
 pub struct SituationKind(pub i32);
 pub struct GroundCorrectKind(pub i32);
 pub mod smashball { pub unsafe fn is_training_mode()->bool{false} }
 pub mod stage { pub fn get_stage_id()->i32{0} }
 pub mod utility { pub unsafe fn get_kind(_b:&mut super::BattleObjectModuleAccessor)->i32{0} }
 pub mod lua_bind {
  use super::BattleObjectModuleAccessor as B;
  pub mod StatusModule { use super::B; pub unsafe fn status_kind(_:*mut B)->i32{0} pub unsafe fn situation_kind(_:*mut B)->i32{0} pub unsafe fn change_status_request_from_script(_:*mut B,_:i32,_:bool)->u64{0} pub unsafe fn set_situation_kind(_:*mut B,_:crate::app::SituationKind,_:bool){} }
  pub mod WorkModule { use super::B; pub unsafe fn set_int(_:*mut B,_:i32,_:i32){} pub unsafe fn get_int(_:*mut B,_:i32)->i32{0} pub unsafe fn get_float(_:*mut B,_:i32)->f32{0.0} pub unsafe fn is_flag(_:*mut B,_:i32)->bool{false} pub unsafe fn is_enable_transition_term(_:*mut B,_:i32)->bool{false} pub unsafe fn get_param_int(_:*mut B,_:u64,_:u64)->i32{0} pub unsafe fn get_param_float(_:*mut B,_:u64,_:u64)->f32{0.0} }
  pub mod PostureModule { use super::B; pub unsafe fn pos_x(_:*mut B)->f32{0.0} pub unsafe fn pos_y(_:*mut B)->f32{0.0} pub unsafe fn lr(_:*mut B)->f32{0.0} pub unsafe fn set_pos(_:*mut B,_:*const crate::phx::Vector3f){} pub unsafe fn set_lr(_:*mut B,_:f32){} pub unsafe fn update_rot_y_lr(_:*mut B){} }
  pub mod KineticModule { use super::B; pub unsafe fn get_sum_speed_x(_:*mut B,_:i32)->f32{0.0} pub unsafe fn get_sum_speed_y(_:*mut B,_:i32)->f32{0.0} pub unsafe fn clear_speed_all(_:*mut B){} }
  pub mod ControlModule { use super::B; pub unsafe fn get_command_flag_cat(_:*mut B,_:i32)->i32{0} pub unsafe fn get_attack_air_kind(_:*mut B)->i32{0} pub unsafe fn get_stick_x(_:*mut B)->f32{0.0} pub unsafe fn get_stick_y(_:*mut B)->f32{0.0} pub unsafe fn get_trigger_count(_:*mut B,_:u8)->i32{99} pub unsafe fn get_trigger_count_prev(_:*mut B,_:u8)->i32{99} }
  pub mod MotionModule { use super::B; pub unsafe fn frame(_:*mut B)->f32{0.0} pub unsafe fn end_frame(_:*mut B)->f32{0.0} pub unsafe fn rate(_:*mut B)->f32{1.0} pub unsafe fn motion_kind(_:*mut B)->u64{0} }
  pub mod DamageModule { use super::B; pub unsafe fn damage(_:*mut B,_:i32)->f32{0.0} pub unsafe fn heal(_:*mut B,_:f32,_:i32){} pub unsafe fn add_damage(_:*mut B,_:f32,_:i32){} }
  pub mod CancelModule { use super::B; pub unsafe fn is_enable_cancel(_:*mut B)->bool{false} }
  pub mod AttackModule { use super::B; pub unsafe fn is_attack(_:*mut B,_:i32,_:bool)->bool{false} }
  pub mod GroundModule { use super::B; pub unsafe fn set_attach_ground(_:*mut B,_:bool){} pub unsafe fn correct(_:*mut B,_:crate::app::GroundCorrectKind){} pub unsafe fn set_correct(_:*mut B,_:crate::app::GroundCorrectKind){} pub unsafe fn ray_check_hit_pos_normal_no_culling(_:*mut B,_:*const crate::phx::Vector2f,_:*const crate::phx::Vector2f,_:*mut crate::phx::Vector2f,_:*mut crate::phx::Vector2f,_:bool)->u64{0} }
  pub mod StopModule { use super::B; pub unsafe fn is_stop(_:*mut B)->bool{false} pub unsafe fn get_hit_stop_real_frame(_:*mut B)->u64{0} }
  pub mod HitModule { use super::B; pub unsafe fn get_total_status(_:*mut B,_:i32)->u64{0} }
  pub mod FighterManager { pub unsafe fn get_fighter_information(_:*mut crate::app::FighterManager,_:crate::app::FighterEntryID)->*mut crate::app::FighterInformation{std::ptr::null_mut()}
    pub unsafe fn is_ready_go(_:*mut crate::app::FighterManager)->bool{true} pub unsafe fn is_result_mode(_:*mut crate::app::FighterManager)->bool{false} }
  pub mod FighterInformation { pub unsafe fn is_operation_cpu(_:*mut crate::app::FighterInformation)->bool{false} }
 }
}
pub mod lua2cpp { pub struct L2CFighterCommon { pub module_accessor: *mut crate::app::BattleObjectModuleAccessor } pub struct L2CWeaponCommon { pub module_accessor: *mut crate::app::BattleObjectModuleAccessor } }
