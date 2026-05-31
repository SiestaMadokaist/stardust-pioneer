use bevy::prelude::*;

pub mod dash;
pub mod fireball;
pub mod slash;

pub use dash::DashPlugin;
pub use fireball::FireballPlugin;
pub use slash::SlashPlugin;

pub struct SkillsPlugin;

impl Plugin for SkillsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((DashPlugin, SlashPlugin, FireballPlugin))
            .add_event::<SkillActivated>();
    }
}

/// All available skills — used in SkillSlots and event payloads
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkillKind {
    Dash,
    Slash,
    Fireball,
    // add more here as the game grows
}

/// Skill loadout — attach to any entity (player or enemy) that can use skills
#[derive(Component, Default)]
pub struct SkillSlots {
    pub primary: Option<SkillKind>,
    pub secondary: Option<SkillKind>,
    pub passives: Vec<SkillKind>,
}

/// Fired by character/enemy systems when a skill is triggered.
/// Skill plugins listen to this — they don't care who cast it.
#[derive(Event)]
pub struct SkillActivated {
    pub caster: Entity,
    pub kind: SkillKind,
    pub direction: Vec2,
}
