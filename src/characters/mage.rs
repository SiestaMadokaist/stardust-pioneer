use crate::characters::{CharacterKind, CharacterStats, Player};
use crate::combat::Health;
use crate::movement::{Movement, Speed};
use crate::skills::{SkillKind, SkillSlots};
use bevy::prelude::*;

pub struct MagePlugin;

impl Plugin for MagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, mage_attack);
    }
}

#[derive(Component)]
pub struct Mage;

pub fn spawn(commands: &mut Commands) {
    let speed = Speed(210.);
    commands.spawn((
        Mage,
        Player,
        CharacterKind::Mage,
        CharacterStats {
            speed,
            max_health: Health(80.),
            health: Health(80.),
            dash_cooldown: Timer::from_seconds(1.0, TimerMode::Once),
        },
        SkillSlots {
            actives: [Some(SkillKind::Teleport), None, None, None, None],
            passives: vec![],
        },
        Movement::init(speed),
        Transform::from_xyz(0., 0., 1.),
        Visibility::default(),
        Sprite {
            custom_size: Some(Vec2::splat(28.)),
            color: Color::srgb(0.8, 0.3, 1.0),
            ..default()
        },
    ));
}

fn mage_attack(
    _mouse: Res<ButtonInput<MouseButton>>,
    _commands: Commands,
    _query: Query<(Entity, &Transform), With<Mage>>,
    // _skill_events: EventWriter<crate::skills::SkillActivated>,
) {
    // TODO: left click  → fire SkillActivated { kind: Fireball, .. }
    // TODO: right click → fire SkillActivated { kind: Dash,     .. }
    // Mage flavour: fast projectiles, low health, long range
}
