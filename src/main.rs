use bevy::prelude::*;

mod characters;
mod combat;
mod deltatime;
mod enemies;
mod inputs;
mod movement;
mod room;
mod skills;
mod state;
mod stats;
mod ui;

use characters::CharactersPlugin;
use combat::CombatPlugin;
use enemies::EnemiesPlugin;
use room::RoomPlugin;
use skills::SkillsPlugin;
use stats::StatsPlugin;
use ui::UiPlugin;

use crate::{inputs::ReadInputPlugin, movement::MovementPlugin};

fn main() {
    let title_plugin = WindowPlugin {
        primary_window: Some(Window {
            title: "Stardust Frontier".into(),
            resolution: (1280., 720.).into(),
            ..default()
        }),
        ..default()
    };
    App::new()
        .add_plugins(DefaultPlugins.set(title_plugin))
        .init_state::<state::GameState>()
        .add_plugins((
            ReadInputPlugin,
            MovementPlugin,
            CharactersPlugin,
            EnemiesPlugin,
            SkillsPlugin,
            RoomPlugin,
            CombatPlugin,
            StatsPlugin,
            UiPlugin,
        ))
        .run();
}
