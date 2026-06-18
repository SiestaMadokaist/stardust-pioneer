use crate::skills::SkillActivated;
use bevy::prelude::*;

pub struct FireballPlugin;

impl Plugin for FireballPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, on_fireball);
    }
}

fn on_fireball(
    mut _events: EventReader<SkillActivated>,
    mut _commands: Commands,
    _casters: Query<&Transform>,
) {
    // TODO: filter events for SkillKind::Fireball
    // TODO: spawn Projectile { velocity: direction * 400., damage: 25., from_player: true }
    //       at caster position
}
