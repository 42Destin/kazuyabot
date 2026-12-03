
use smash::app::lua_bind::*;
use smash::app::BattleObjectModuleAccessor;
use smash::lib::lua_const::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct FighterSnapshot {
    pub entry_id: i32,
    pub pos_x: f32,
    pub pos_y: f32,
    pub speed_x: f32,
    pub speed_y: f32,
    pub facing: f32,
    pub percent: f32,
    pub status: i32,
    pub hitstun_left: f32,
    pub grounded: bool,
    pub in_shield: bool,
    pub at_ledge: bool,

    pub frozen: bool,

    pub air_kind: i32,

    pub lag_left: u32,

    pub stick_x: f32,
    pub stick_y: f32,

    pub shield_hp: f32,

    pub jumps_left: i32,

    pub motion: u64,
    pub motion_frame: f32,

    pub motion_rate: f32,

    pub shield_stun: bool,

    pub can_act: bool,

    pub anim_left: u32,

    pub in_hitlag: bool,

    pub object_id: u32,

    pub cat4: i32,

    pub lag_sure: bool,

    pub invalid_para: i32,
    pub escape_lock: i32,
    pub speed_up: f32,
    pub hitstun_total: f32,

    pub guard_trig: i32,
    pub guard_trig_prev: i32,

    pub hitlag_left: u32,

    pub invuln: bool,
    pub valid: bool,
}

fn is_free(s: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_WALK, *FIGHTER_STATUS_KIND_WALK_BRAKE,
        *FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_RUN_BRAKE,
        *FIGHTER_STATUS_KIND_TURN, *FIGHTER_STATUS_KIND_TURN_DASH, *FIGHTER_STATUS_KIND_TURN_RUN,
        *FIGHTER_STATUS_KIND_TURN_RUN_BRAKE, *FIGHTER_STATUS_KIND_JUMP, *FIGHTER_STATUS_KIND_JUMP_AERIAL,
        *FIGHTER_STATUS_KIND_FALL, *FIGHTER_STATUS_KIND_FALL_AERIAL, *FIGHTER_STATUS_KIND_SQUAT,
        *FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_STATUS_KIND_SQUAT_RV, *FIGHTER_STATUS_KIND_GUARD,
        *FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_CLIFF_WAIT,
    ].contains(&s)
}

fn is_committed(s: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_STATUS_KIND_ATTACK_S3, *FIGHTER_STATUS_KIND_ATTACK_HI3,
        *FIGHTER_STATUS_KIND_ATTACK_LW3, *FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_HI4,
        *FIGHTER_STATUS_KIND_ATTACK_LW4, *FIGHTER_STATUS_KIND_ATTACK_DASH,
        *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR, *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL,
        *FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN,
        *FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B, *FIGHTER_STATUS_KIND_ESCAPE,
        *FIGHTER_STATUS_KIND_CLIFF_ATTACK, *FIGHTER_STATUS_KIND_CLIFF_CLIMB, *FIGHTER_STATUS_KIND_CLIFF_ESCAPE,

        *FIGHTER_STATUS_KIND_ESCAPE_AIR, *FIGHTER_STATUS_KIND_LANDING, *FIGHTER_STATUS_KIND_PASSIVE,
        *FIGHTER_STATUS_KIND_PASSIVE_FB, *FIGHTER_STATUS_KIND_DOWN,

        *FIGHTER_STATUS_KIND_DOWN_STAND, *FIGHTER_STATUS_KIND_DOWN_STAND_FB, *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK,

        *FIGHTER_STATUS_KIND_GUARD_DAMAGE, *FIGHTER_STATUS_KIND_GUARD_OFF,

        *FIGHTER_STATUS_KIND_SLIP, *FIGHTER_STATUS_KIND_SLIP_WAIT,
    ].contains(&s)
}

fn is_move_like(s: i32) -> bool {
    s == *FIGHTER_STATUS_KIND_ATTACK_AIR || s == *FIGHTER_STATUS_KIND_FALL_SPECIAL
        || (s >= *FIGHTER_STATUS_KIND_SPECIAL_N && s != *FIGHTER_STATUS_KIND_FINAL)
}

pub(crate) fn lag_of(s: i32, can_act: bool, can_guard: bool, anim_left: u32) -> u32 {

    if s == *FIGHTER_STATUS_KIND_GUARD_DAMAGE || s == *FIGHTER_STATUS_KIND_GUARD_OFF { return if can_act { 0 } else { anim_left }; }
    if can_act || can_guard { return 0; }
    if s == *FIGHTER_STATUS_KIND_FALL_SPECIAL { return 60; }

    if s == *FIGHTER_STATUS_KIND_DOWN_STAND_ATTACK { return anim_left.saturating_sub(9); }
    if is_committed(s) || is_move_like(s) { anim_left } else { 0 }
}

impl FighterSnapshot {
    pub unsafe fn read(boma: *mut BattleObjectModuleAccessor) -> Self {
        let status = StatusModule::status_kind(boma);

        let can_guard = WorkModule::is_enable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_GUARD_ON)
            || WorkModule::is_enable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ESCAPE_AIR)
            || WorkModule::is_enable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ATTACK_AIR);

        let landing = status == *FIGHTER_STATUS_KIND_LANDING || status == *FIGHTER_STATUS_KIND_LANDING_LIGHT;
        let can_act = is_free(status) || CancelModule::is_enable_cancel(boma) || (landing && can_guard);

        let rate = MotionModule::rate(boma);
        let rate = if rate.is_finite() && rate > 0.05 { rate } else { 1.0 };
        let anim_left = ((MotionModule::end_frame(boma) - MotionModule::frame(boma)).max(0.0) / rate).ceil() as u32;
        Self {
            entry_id: WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID),
            pos_x: PostureModule::pos_x(boma),
            pos_y: PostureModule::pos_y(boma),

            speed_x: KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_ALL),
            speed_y: KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_ALL),
            facing: PostureModule::lr(boma),
            percent: DamageModule::damage(boma, 0),
            status,
            hitstun_left: WorkModule::get_float(
                boma,
                *FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME,
            ),
            grounded: StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND,
            in_shield: status == *FIGHTER_STATUS_KIND_GUARD
                || status == *FIGHTER_STATUS_KIND_GUARD_ON
                || status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE,
            at_ledge: status == *FIGHTER_STATUS_KIND_CLIFF_WAIT
                || status == *FIGHTER_STATUS_KIND_CLIFF_CATCH,
            frozen: status == *FIGHTER_STATUS_KIND_ICE,
            air_kind: ControlModule::get_attack_air_kind(boma),
            lag_left: lag_of(status, can_act, can_guard, anim_left),
            stick_x: ControlModule::get_stick_x(boma),
            stick_y: ControlModule::get_stick_y(boma),
            shield_hp: WorkModule::get_float(boma, *FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD),
            jumps_left: WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX)
                - WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT),
            motion: MotionModule::motion_kind(boma),
            motion_frame: MotionModule::frame(boma),
            motion_rate: rate,
            shield_stun: status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE,
            can_act,
            in_hitlag: StopModule::is_stop(boma),
            anim_left,
            object_id: (*boma).battle_object_id,
            cat4: ControlModule::get_command_flag_cat(boma, 3),
            lag_sure: false,
            invalid_para: WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_INVALID_PARALYZE_FRAME),
            escape_lock: if [*FIGHTER_STATUS_KIND_DAMAGE_FLY, *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL, *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR].contains(&status) {
                WorkModule::get_int(boma, *FIGHTER_STATUS_DAMAGE_WORK_INT_ESCAPE_DISABLE_FRAME)
            } else { -1 },
            speed_up: if WorkModule::is_flag(boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_SPEED_UP) {
                WorkModule::get_float(boma, *FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_SPEED_UP_MAG)
            } else { 1.0 },
            hitstun_total: WorkModule::get_float(boma, *FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME_LAST),
            guard_trig: ControlModule::get_trigger_count(boma, *CONTROL_PAD_BUTTON_GUARD as u8) & 0xff,
            guard_trig_prev: ControlModule::get_trigger_count_prev(boma, *CONTROL_PAD_BUTTON_GUARD as u8) & 0xff,
            hitlag_left: if StopModule::is_stop(boma) { (StopModule::get_hit_stop_real_frame(boma) as u32).min(90) } else { 0 },
            invuln: HitModule::get_total_status(boma, 0) != 0,
            valid: true,
        }
    }

    pub fn in_hitstun(&self) -> bool {
        self.hitstun_left > 0.0
    }

    pub fn is_tumbling(&self) -> bool {
        [*FIGHTER_STATUS_KIND_DAMAGE_FLY, *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
         *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR, *FIGHTER_STATUS_KIND_DAMAGE_FALL].contains(&self.status)
    }

    pub fn is_lying(&self) -> bool {
        [*FIGHTER_STATUS_KIND_DOWN, *FIGHTER_STATUS_KIND_DOWN_WAIT, *FIGHTER_STATUS_KIND_DOWN_WAIT_CONTINUE,
         *FIGHTER_STATUS_KIND_DOWN_CONTINUE].contains(&self.status)
    }

    pub fn is_held(&self) -> bool {
        self.frozen || [*FIGHTER_STATUS_KIND_CAPTURE_PULLED, *FIGHTER_STATUS_KIND_CAPTURE_WAIT,
            *FIGHTER_STATUS_KIND_CAPTURE_DAMAGE, *FIGHTER_STATUS_KIND_FURAFURA, *FIGHTER_STATUS_KIND_FURAFURA_STAND,
            *FIGHTER_STATUS_KIND_BURY, *FIGHTER_STATUS_KIND_BURY_WAIT].contains(&self.status)
    }

    pub fn is_shield_broken(&self) -> bool {
        [*FIGHTER_STATUS_KIND_SHIELD_BREAK_FLY, *FIGHTER_STATUS_KIND_SHIELD_BREAK_FALL, *FIGHTER_STATUS_KIND_SHIELD_BREAK_DOWN,
         *FIGHTER_STATUS_KIND_FURAFURA, *FIGHTER_STATUS_KIND_FURAFURA_STAND].contains(&self.status)
    }

    pub fn is_grabbing(&self) -> bool {
        [*FIGHTER_STATUS_KIND_CATCH_PULL, *FIGHTER_STATUS_KIND_CATCH_DASH_PULL, *FIGHTER_STATUS_KIND_CATCH_WAIT,
         *FIGHTER_STATUS_KIND_CATCH_ATTACK].contains(&self.status)
    }

    pub fn on_rebirth(&self) -> bool { self.status == *FIGHTER_STATUS_KIND_REBIRTH }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    pub me: FighterSnapshot,
    pub opponent: FighterSnapshot,
    pub frame_count: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Neutral,
    Advantage,
    Disadvantage,
    Ledge,
    OpponentLedge,
}

impl Frame {
    pub fn phase(&self) -> Phase {
        let me = &self.me;
        let op = &self.opponent;

        if me.in_hitstun() || (!me.grounded && !me.at_ledge && me.pos_y < -10.0) {
            Phase::Disadvantage
        } else if me.at_ledge {
            Phase::Ledge
        } else if op.at_ledge {
            Phase::OpponentLedge
        } else if op.in_hitstun() || op.is_lying() || (!op.grounded && me.grounded && op.pos_y > me.pos_y + 15.0) {

            Phase::Advantage
        } else {
            Phase::Neutral
        }
    }

    pub fn distance_x(&self) -> f32 {
        (self.opponent.pos_x - self.me.pos_x).abs()
    }
}
