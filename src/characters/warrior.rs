use crate::characters::{CharacterKind, CharacterStats, Player};
use crate::combat::Health;
use crate::movement::{Movement, Speed};
use crate::skills::{SkillKind, SkillSlots};
use bevy::prelude::*;

pub struct WarriorPlugin;

impl Plugin for WarriorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, warrior_attack);
    }
}

#[derive(Component)]
pub struct Warrior;

pub fn spawn(commands: &mut Commands) {
    let speed = Speed(180.);
    commands.spawn((
        Warrior,
        Player,
        CharacterKind::Warrior,
        CharacterStats {
            speed,
            max_health: Health(150.),
            health: Health(150.),
            dash_cooldown: Timer::from_seconds(0.6, TimerMode::Once),
        },
        SkillSlots {
            primary: Some(SkillKind::Slash),
            secondary: Some(SkillKind::Dash),
            passives: vec![],
        },
        Movement::new2(speed, 0., 0.),
        Transform::from_xyz(0., 0., 1.),
        Visibility::default(),
        Sprite {
            custom_size: Some(Vec2::splat(32.)),
            color: Color::srgb(0.3, 0.5, 1.0),
            ..default()
        },
    ));
}

fn warrior_attack(
    _mouse: Res<ButtonInput<MouseButton>>,
    _commands: Commands,
    _query: Query<(Entity, &Transform), With<Warrior>>,
    // _skill_events: EventWriter<crate::skills::SkillActivated>,
) {
    // TODO: left click  → fire SkillActivated { kind: Slash, .. }
    // TODO: right click → fire SkillActivated { kind: Dash,  .. }
    // Warrior flavour: high damage, short range, slow swing
}
