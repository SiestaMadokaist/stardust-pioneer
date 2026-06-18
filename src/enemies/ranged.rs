use crate::enemies::{Enemy, EnemyStats};
use bevy::prelude::*;

pub struct RangedPlugin;

impl Plugin for RangedPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, ranged_behavior);
    }
}

#[derive(Component)]
pub struct Ranged {
    pub fire_cooldown: Timer,
}

pub fn spawn(commands: &mut Commands, pos: Vec2) {
    commands.spawn((
        Ranged {
            fire_cooldown: Timer::from_seconds(2.0, TimerMode::Repeating),
        },
        Enemy,
        EnemyStats {
            health: 30.,
            speed: 100.,
        },
        Transform::from_xyz(pos.x, pos.y, 1.),
        Visibility::default(),
        // TODO: Sprite { custom_size: Some(Vec2::splat(26.)), color: Color::srgb(1.0, 0.7, 0.1), ..default() }
    ));
}

fn ranged_behavior(
    _query: Query<(&Ranged, &Transform), With<Ranged>>,
    _player: Query<&Transform, (With<crate::characters::Player>, Without<Ranged>)>,
    _commands: Commands,
    _time: Res<Time>,
) {
    // TODO: keep preferred distance from player
    // TODO: tick fire_cooldown, spawn Projectile toward player on expire
}
