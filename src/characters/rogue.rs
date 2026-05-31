use crate::characters::{CharacterKind, CharacterStats, Player};
use crate::combat::Health;
use crate::movement::Speed;
use crate::skills::{SkillKind, SkillSlots};
use bevy::prelude::*;

pub struct RoguePlugin;

impl Plugin for RoguePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, rogue_attack);
    }
}

#[derive(Component)]
pub struct Rogue;

pub fn spawn(commands: &mut Commands) {
    commands.spawn((
        Rogue,
        Player,
        CharacterKind::Rogue,
        CharacterStats {
            speed: Speed(260.),
            max_health: Health(90.),
            health: Health(90.),
            dash_cooldown: Timer::from_seconds(0.4, TimerMode::Once),
        },
        SkillSlots {
            primary: Some(SkillKind::Slash),
            secondary: Some(SkillKind::Dash),
            passives: vec![],
        },
        Transform::from_xyz(0., 0., 1.),
        Visibility::default(),
        // TODO: Sprite { custom_size: Some(Vec2::splat(24.)), color: Color::srgb(0.2, 0.8, 0.4), ..default() }
    ));
}

fn rogue_attack(
    _mouse: Res<ButtonInput<MouseButton>>,
    _commands: Commands,
    _query: Query<(Entity, &Transform), With<Rogue>>,
    // _skill_events: EventWriter<crate::skills::SkillActivated>,
) {
    // TODO: left click  → fire SkillActivated { kind: Slash, .. }
    // TODO: right click → fire SkillActivated { kind: Dash,  .. }
    // Rogue flavour: fast attacks, short cooldown dash, lower damage per hit
}
