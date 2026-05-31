use bevy::prelude::*;
use crate::skills::SkillActivated;

pub struct SlashPlugin;

impl Plugin for SlashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, on_slash);
    }
}

fn on_slash(
    mut _events: EventReader<SkillActivated>,
    mut _commands: Commands,
    _casters: Query<&Transform>,
) {
    // TODO: filter events for SkillKind::Slash
    // TODO: spawn MeleeHitbox arc in event.direction from caster position
    // TODO: hitbox lifetime ~ 0.15s, arc width ~90 degrees
}
