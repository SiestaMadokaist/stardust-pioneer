use bevy::prelude::*;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (move_projectiles, check_hits, despawn_dead));
    }
}

#[derive(Component)]
pub struct Health(pub f32);

#[derive(Component)]
pub struct Projectile {
    pub damage: f32,
    pub velocity: Vec2,
    pub from_player: bool,
}

#[derive(Component)]
pub struct MeleeHitbox {
    pub damage: f32,
    pub lifetime: Timer,
    pub from_player: bool,
}

/// Marker — entity will be despawned at end of frame
#[derive(Component)]
pub struct Dead;

fn move_projectiles(
    commands: Commands,
    query: Query<(Entity, &Projectile, &mut Transform)>,
    time: Res<Time>,
) {
    // TODO: transform.translation += velocity.extend(0.) * time.delta_secs()
    // TODO: despawn if outside arena bounds
    let _ = (commands, query);
}

fn check_hits(
    commands: Commands,
    projectiles: Query<(Entity, &Projectile, &Transform)>,
    hitboxes: Query<(Entity, &MeleeHitbox, &Transform)>,
    targets: Query<(Entity, &mut Health, &Transform)>,
) {
    // TODO: for each projectile/hitbox, circle overlap check against valid targets
    // TODO: deal damage, insert Dead on zero health, despawn projectile
    let _ = (commands, projectiles, hitboxes, targets);
}

fn despawn_dead(mut commands: Commands, dead: Query<Entity, With<Dead>>) {
    for e in &dead {
        commands.entity(e).despawn_recursive();
    }
}
