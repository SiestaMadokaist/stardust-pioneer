use crate::enemies::{Enemy, EnemyStats};
use bevy::prelude::*;

pub struct RusherPlugin;

impl Plugin for RusherPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, rusher_behavior);
    }
}

#[derive(Component)]
pub struct Rusher;

/// Called by RoomPlugin when spawning a room layout
pub fn spawn(commands: &mut Commands, pos: Vec2) {
    commands.spawn((
        Rusher,
        Enemy,
        EnemyStats {
            health: 40.,
            speed: 200.,
        },
        Transform::from_xyz(pos.x, pos.y, 1.),
        Visibility::default(),
        // TODO: Sprite { custom_size: Some(Vec2::splat(28.)), color: Color::srgb(1.0, 0.3, 0.2), ..default() }
    ));
}

fn rusher_behavior(_query: Query<&Transform, With<Rusher>>) {
    // TODO: type-specific behaviour beyond base "move toward player" in enemy_ai_dispatch
    // Rusher: no special ability, just charges — fastest of the three types
}
