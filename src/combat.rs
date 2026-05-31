use std::{cell::OnceCell, sync::OnceLock};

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

#[derive(Component)]
pub struct Movement {
    dx: f32,
    dy: f32,
    dz: f32,
    speed: Speed,
    m: OnceLock<f32>,
}

impl Movement {
    pub fn speed(&self) -> Speed {
        return self.speed;
    }
}

#[derive(Clone, Copy)]
pub struct Speed(pub f32);

impl Movement {
    pub fn new2(speed: Speed, dx: f32, dy: f32) -> Self {
        Self::new3(speed, dx, dy, 0.)
    }

    pub fn new3(speed: Speed, dx: f32, dy: f32, dz: f32) -> Self {
        Self {
            dx,
            dy,
            dz,
            speed,
            m: OnceLock::new(),
        }
    }

    fn magnitude(&self) -> &f32 {
        self.m
            .get_or_init(|| f32::sqrt(self.dx * self.dx + self.dy * self.dy + self.dz * self.dz))
    }

    fn normalize(&self, d: f32) -> f32 {
        let m = self.magnitude();
        match m {
            0. => 0.,
            _ => d / m,
        }
    }

    fn nx(&self) -> f32 {
        self.normalize(self.dx)
    }

    fn ny(&self) -> f32 {
        self.normalize(self.dy)
    }

    fn nz(&self) -> f32 {
        self.normalize(self.dz)
    }

    pub fn translate(&self, origin: Vec3, dt: Res<Time>) -> Vec3 {
        let speed = &self.speed;
        let multiplier = speed.0 * dt.delta_secs();
        let magnitude = self.magnitude();
        match magnitude {
            0. => origin,
            _ => {
                let dx = self.nx() * multiplier;
                let dy = self.ny() * multiplier;
                let dz = self.nz() * multiplier;
                Vec3 {
                    x: origin.x + dx,
                    y: origin.y + dy,
                    z: origin.z + dz,
                }
            }
        }
    }
}
