use crate::characters::CharacterStats;
use crate::skills::SkillActivated;
use bevy::prelude::*;

pub struct DashPlugin;

impl Plugin for DashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, on_dash);
    }
}

fn on_dash(
    mut _events: EventReader<SkillActivated>,
    mut _query: Query<(&mut CharacterStats, &mut Transform)>,
    _time: Res<Time>,
) {
    // TODO: filter events for SkillKind::Dash
    // TODO: translate caster by direction * burst_distance
    // TODO: reset dash_cooldown on CharacterStats
    // TODO: optionally set brief invincibility frames (insert InvincibilityFrames component)
}
