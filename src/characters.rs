use bevy::{
    input::{keyboard::Key, mouse::MouseButtonInput},
    prelude::*,
};

pub mod mage;
pub mod rogue;
pub mod warrior;

pub use mage::MagePlugin;
pub use rogue::RoguePlugin;
pub use warrior::WarriorPlugin;

use crate::{
    combat::Health,
    movement::{MoveStep, Movement, Speed},
    skills::SkillSlots,
};

pub struct CharactersPlugin;

impl Plugin for CharactersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedCharacter>()
            .add_plugins((WarriorPlugin, MagePlugin, RoguePlugin))
            .add_systems(Startup, (spawn_camera, spawn_selected_character))
            .add_systems(Update, (read_input.in_set(MoveStep::Direction)));
    }
}

/// Which character the player picked for this run — set before entering InRoom
#[derive(Resource, Default)]
pub struct SelectedCharacter(pub CharacterKind);

/// Marker on the entity the local player controls
#[derive(Component)]
pub struct Player;

/// Stats shared by every playable character
#[derive(Component)]
pub struct CharacterStats {
    pub speed: Speed,
    pub max_health: Health,
    pub health: Health,
    pub dash_cooldown: Timer,
}

/// Determines which archetype is active — stored as a component so systems can query it
#[derive(Component, Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterKind {
    #[default]
    Warrior,
    Mage,
    Rogue,
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d::default());
}

fn spawn_selected_character(mut commands: Commands, selected: Res<SelectedCharacter>) {
    match selected.0 {
        CharacterKind::Warrior => warrior::spawn(&mut commands),
        CharacterKind::Mage => mage::spawn(&mut commands),
        CharacterKind::Rogue => rogue::spawn(&mut commands),
    }
}

const MOVE_BINDING: [(KeyCode, (f32, f32)); 4] = [
    (KeyCode::KeyW, (0., 1.)),
    (KeyCode::KeyA, (-1., 0.)),
    (KeyCode::KeyS, (0., -1.)),
    (KeyCode::KeyD, (1., 0.)),
];

const SKILL_BINDING: [KeyCode; 5] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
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

fn get_activated_skill(keyboard: &Res<ButtonInput<KeyCode>>) -> (Option<usize>) {
    for i in 0..SKILL_BINDING.len() {
        if keyboard.pressed(SKILL_BINDING[i]) {
            return Some(i);
        }
    }
    None
}

fn read_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Movement, &mut SkillSlots), With<Player>>,
) {
    let (dx, dy) = keyboard_direction(&keyboard);

    let skill_index = get_activated_skill(&keyboard);
    let res = query.get_single_mut();
    match res {
        Err(_) => {}
        Ok((mut dir, mut skill)) => {
            *dir = Movement::new2(dir.speed(), dx, dy);
            // skill.active_index
        }
    }
}
