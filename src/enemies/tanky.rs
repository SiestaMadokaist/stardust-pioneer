use crate::enemies::{Enemy, EnemyStats};
use bevy::prelude::*;

pub struct TankyPlugin;

impl Plugin for TankyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, tanky_behavior);
    }
}

#[derive(Component)]
pub struct Tanky {
    pub stagger_resistance: f32,
}

pub fn spawn(commands: &mut Commands, pos: Vec2) {
    commands.spawn((
        Tanky {
            stagger_resistance: 0.8,
        },
        Enemy,
        EnemyStats {
            health: 200.,
            speed: 60.,
        },
        Transform::from_xyz(pos.x, pos.y, 1.),
        Visibility::default(),
        // TODO: Sprite { custom_size: Some(Vec2::splat(42.)), color: Color::srgb(0.5, 0.5, 0.5), ..default() }
    ));
}

fn tanky_behavior(_query: Query<(&Tanky, &Transform), With<Tanky>>) {
    // TODO: slow march toward player, reduce incoming knockback by stagger_resistance
    // TODO: slam attack when within melee range
}
