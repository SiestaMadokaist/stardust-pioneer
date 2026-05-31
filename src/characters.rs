use bevy::prelude::*;

pub mod mage;
pub mod rogue;
pub mod warrior;

pub use mage::MagePlugin;
pub use rogue::RoguePlugin;
pub use warrior::WarriorPlugin;

use crate::combat::{Health, Movement, Speed};

pub struct CharactersPlugin;

impl Plugin for CharactersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedCharacter>()
            .add_plugins((WarriorPlugin, MagePlugin, RoguePlugin))
            .add_systems(Startup, (spawn_camera, spawn_selected_character))
            .add_systems(Update, (read_player_direction, shared_movement).chain());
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

fn read_player_direction(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Movement, With<Player>>,
) {
    let keys = vec![KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
    let direction = vec![(0., 1.), (-1., 0.), (0., -1.), (1., 0.)];

    let mut dx = 0.;
    let mut dy = 0.;
    for (code, (ix, iy)) in keys.iter().zip(direction) {
        if !keyboard.pressed(*code) {
            continue;
        }
        dx += ix;
        dy += iy;
    }
    let res = query.get_single_mut();
    match res {
        Err(_) => {}
        Ok(mut dir) => {
            *dir = Movement::new2(dir.speed(), dx, dy);
        }
    }
}

fn shared_movement(mut query: Query<(&Movement, &mut Transform), With<Player>>, time: Res<Time>) {
    let single = query.get_single_mut();
    match single {
        Err(_) => {}
        Ok((movement, mut transformation)) => {
            transformation.translation = movement.translate(transformation.translation, time);
        }
    }
}
