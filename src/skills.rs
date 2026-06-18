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
pub enum ActiveSkill {
    Dash,
    Slash,
    Fireball,
    Teleport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PassiveSkill {}

#[derive(Debug, thiserror::Error)]
pub enum SkillError {
    #[error("You can only have at most 5 active skill")]
    FullSlots,
    #[error("Skill index can only be set between 1 - 5")]
    SlotOut,
    #[error("Invalid Skill Slot Index")]
    InvalidSlot,
}

/// Skill loadout — attach to any entity (player or enemy) that can use skills
#[derive(Component, Default)]
pub struct SkillSlots {
    actives: [Option<ActiveSkill>; 5],
    passives: Vec<PassiveSkill>,
}

impl SkillSlots {
    pub fn get_active(&mut self, idx: usize) -> Option<ActiveSkill> {
        if idx < 0 {
            return None;
        }
        if idx >= 5 {
            return None;
        }
        return self.actives[idx];
    }

    // pub fn add_active(&mut self, skill: ActiveSkill) -> Result<(), SkillError> {
    //     for slot in self.actives.iter_mut() {
    //         if *slot == ActiveSkill::None {
    //             *slot = skill;
    //             return Ok(());
    //         }
    //     }
    //     return Err(SkillError::FullSlots);
    // }

    pub fn replace_active(&mut self, idx: usize, skill: ActiveSkill) -> Result<(), SkillError> {
        if idx >= 5 {
            return Err(SkillError::SlotOut);
        }
        if idx < 0 {
            return Err(SkillError::SlotOut);
        }
        self.actives[idx] = Some(skill);
        return Ok(());
    }
}

/// Fired by character/enemy systems when a skill is triggered.
/// Skill plugins listen to this — they don't care who cast it.
#[derive(Event)]
pub struct SkillActivated {
    pub caster: Entity,
    pub kind: ActiveSkill,
    pub direction: Vec2,
}
