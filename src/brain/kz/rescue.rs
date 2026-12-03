
use crate::brain::kz::cmd::Cmd;
use crate::brain::kz::EarlyKind;
use smash::lib::lua_const::*;

pub const ON: bool = false;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan { pub now: i32, pub then: Option<i32> }

fn cd_source(status: i32, can_act: bool) -> bool {
    [*FIGHTER_STATUS_KIND_WAIT, *FIGHTER_STATUS_KIND_WALK, *FIGHTER_STATUS_KIND_WALK_BRAKE, *FIGHTER_STATUS_KIND_SQUAT,
     *FIGHTER_STATUS_KIND_SQUAT_WAIT, *FIGHTER_STATUS_KIND_SQUAT_RV, *FIGHTER_STATUS_KIND_DASH, *FIGHTER_STATUS_KIND_TURN_DASH,
     *FIGHTER_STATUS_KIND_RUN, *FIGHTER_STATUS_KIND_RUN_BRAKE, *FIGHTER_STATUS_KIND_TURN,
     *FIGHTER_DEMON_STATUS_KIND_WALK_BACK, *FIGHTER_DEMON_STATUS_KIND_WALK_BRAKE_BACK,
     *FIGHTER_DEMON_STATUS_KIND_TURN_AUTO, *FIGHTER_DEMON_STATUS_KIND_SQUAT_TURN_AUTO].contains(&status)
        || (can_act && [*FIGHTER_STATUS_KIND_LANDING, *FIGHTER_STATUS_KIND_LANDING_LIGHT].contains(&status))
}

pub fn target(cmd: Cmd) -> Option<i32> {
    Some(match cmd {
        Cmd::Cd => *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP,
        Cmd::Wgf => *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2,
        Cmd::Ewgf => *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F,
        Cmd::Du => *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2L,
        Cmd::SpinDemon => *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2S,
        _ => return None,
    })
}

pub fn plan_for(cmd: Cmd, status: i32, motion_frame: f32, can_act: bool) -> Option<Plan> {
    let t = target(cmd)?;
    let step = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
    if status == t { return None; }
    if cmd == Cmd::Cd { return cd_source(status, can_act).then_some(Plan { now: step, then: None }); }

    if status == step { return Some(Plan { now: t, then: None }); }
    if cd_source(status, can_act) { return Some(Plan { now: step, then: Some(t) }); }

    if cmd == Cmd::Ewgf && status == *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2 && motion_frame <= 2.0 { return Some(Plan { now: t, then: None }); }
    None
}

pub fn cancel_target(kind: EarlyKind) -> i32 {
    match kind {
        EarlyKind::Crouch => *FIGHTER_STATUS_KIND_SQUAT_WAIT,
        EarlyKind::Stand => *FIGHTER_STATUS_KIND_WAIT,
        EarlyKind::Dash => *FIGHTER_STATUS_KIND_DASH,
        EarlyKind::Back => *FIGHTER_DEMON_STATUS_KIND_DASH_BACK,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rescues_only_from_legal_states() {
        let w = *FIGHTER_STATUS_KIND_WAIT;
        let step = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP;
        let ewgf = *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2F;

        assert_eq!(plan_for(Cmd::Ewgf, w, 0.0, true), Some(Plan { now: step, then: Some(ewgf) }));

        assert_eq!(plan_for(Cmd::Ewgf, step, 1.0, true), Some(Plan { now: ewgf, then: None }));

        assert!(plan_for(Cmd::Ewgf, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, 1.0, false).is_some());
        assert!(plan_for(Cmd::Ewgf, *FIGHTER_DEMON_STATUS_KIND_ATTACK_STEP_2, 5.0, false).is_none());

        assert_eq!(plan_for(Cmd::Cd, *FIGHTER_STATUS_KIND_DASH, 2.0, true), Some(Plan { now: step, then: None }));

        for s in [*FIGHTER_STATUS_KIND_DAMAGE, *FIGHTER_STATUS_KIND_JUMP, *FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_FALL] {
            assert!(plan_for(Cmd::Ewgf, s, 0.0, false).is_none(), "{s:#x}");
            assert!(plan_for(Cmd::Cd, s, 0.0, false).is_none(), "{s:#x}");
        }

        assert!(plan_for(Cmd::Ewgf, ewgf, 1.0, false).is_none());

        assert!(plan_for(Cmd::CrouchJab, *FIGHTER_STATUS_KIND_SQUAT_WAIT, 0.0, true).is_none());
    }
}
