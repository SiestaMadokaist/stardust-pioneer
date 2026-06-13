use bevy::prelude::*;

pub mod ranged;
pub mod rusher;
pub mod tanky;

pub use ranged::RangedPlugin;
pub use rusher::RusherPlugin;
pub use tanky::TankyPlugin;

pub struct EnemiesPlugin;

impl Plugin for EnemiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((RusherPlugin, RangedPlugin, TankyPlugin))
            .add_systems(Update, enemy_ai_dispatch);
    }
}

/// Marker shared by every enemy entity
#[derive(Component)]
pub struct Enemy;

/// Stats shared by every enemy type
#[derive(Component)]
pub struct EnemyStats {
    pub health: f32,
    pub speed: f32,
}

pub fn adjust_enemy_direction() {}

fn enemy_ai_dispatch(
    _enemies: Query<(Entity, &EnemyStats, &Transform), With<Enemy>>,
    _player: Query<&Transform, (With<crate::characters::Player>, Without<Enemy>)>,
    _time: Res<Time>,
) {
    // MILESTONE 4 — THREADING POINT (rayon):
    //
    // Phase 1: snapshot (immutable, cheap)
    // let player_pos = player.get_single().map(|t| t.translation.truncate()).unwrap_or_default();
    // let snapshot: Vec<(Entity, Vec2)> = enemies
    //     .iter()
    //     .map(|(e, _, t)| (e, t.translation.truncate()))
    //     .collect();
    //
    // Phase 2: compute move deltas in parallel (rayon)
    // let deltas: Vec<(Entity, Vec2)> = snapshot
    //     .par_iter()
    //     .map(|(entity, pos)| {
    //         let dir = (player_pos - *pos).normalize_or_zero();
    //         (*entity, dir * time.delta_secs())  // speed applied per-type in sub-plugins
    //     })
    //     .collect();
    //
    // Phase 3: apply (single-threaded write-back)
    // for (entity, delta) in deltas {
    //     if let Ok((_, stats, mut t)) = enemies.get_mut(entity) {
    //         t.translation += (delta * stats.speed).extend(0.);
    //     }
    // }
}
