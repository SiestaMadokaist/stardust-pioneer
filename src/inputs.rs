use bevy::prelude::*;

use crate::{
    characters::Player,
    movement::Movement,
    skills::{SkillActivated, SkillSlots},
};

pub struct ReadInputPlugin;

impl Plugin for ReadInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, read_input);
    }
}

const MOVE_BINDING: [(KeyCode, (f32, f32)); 4] = [
    (KeyCode::KeyW, (0., 1.)),
    (KeyCode::KeyA, (-1., 0.)),
    (KeyCode::KeyS, (0., -1.)),
    (KeyCode::KeyD, (1., 0.)),
];

const SKILL_BINDING: [(KeyCode, usize); 5] = [
    (KeyCode::Digit1, 0),
    (KeyCode::Digit2, 1),
    (KeyCode::Digit3, 2),
    (KeyCode::Digit4, 3),
    (KeyCode::Digit5, 4),
];

fn keyboard_direction(keyboard: &Res<ButtonInput<KeyCode>>) -> (f32, f32) {
    let mut dx = 0.;
    let mut dy = 0.;
    for (code, (ix, iy)) in MOVE_BINDING {
        if !keyboard.pressed(code) {
            continue;
        }
        dx += ix;
        dy += iy;
    }
    (dx, dy)
}

fn activated_skill(keyboard: &Res<ButtonInput<KeyCode>>) -> Option<usize> {
    for i in 0..SKILL_BINDING.len() {
        let (key, idx) = SKILL_BINDING[i];
        if keyboard.just_pressed(key) {
            return Some(idx);
        }
    }
    None
}

fn read_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Movement, &mut SkillSlots, Entity), With<Player>>,
    mut writer: EventWriter<SkillActivated>,
) {
    let Ok((mut dir, mut slots, entity)) = query.get_single_mut() else {
        return;
    };
    let (dx, dy) = keyboard_direction(&keyboard);
    *dir = Movement::new2(dir.speed(), dx, dy);
    let Some(skill_idx) = activated_skill(&keyboard) else {
        return;
    };
    let Some(skill) = slots.get_active(skill_idx) else {
        return;
    };
    let activated = SkillActivated {
        caster: entity,
        kind: skill,
        direction: Vec2::new(dx, dy), // ?? TODO:
    };
    writer.send(activated);
}
