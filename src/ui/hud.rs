use crate::characters::CharacterStats;
use crate::state::GameState;
use crate::stats::SharedStats;
use crate::ui::despawn_screen;
use bevy::prelude::*;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::InRoom), spawn_hud)
            .add_systems(OnExit(GameState::InRoom), despawn_screen::<HudScreen>)
            .add_systems(Update, update_hud.run_if(in_state(GameState::InRoom)));
    }
}

#[derive(Component)]
struct HudScreen;

#[derive(Component)]
struct HealthText;

#[derive(Component)]
struct FloorText;

fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            HudScreen,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(16.)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            // transparent — sits on top of the game world
            PickingBehavior::IGNORE,
        ))
        .with_children(|parent| {
            // top-left: floor counter
            parent.spawn((FloorText, Text::new("Floor 1")));

            // bottom-left: health
            parent.spawn((HealthText, Text::new("HP: 100 / 100")));
        });
}

fn update_hud(
    stats: Res<SharedStats>,
    player_stats: Query<&CharacterStats>,
    mut health_text: Query<&mut Text, (With<HealthText>, Without<FloorText>)>,
    mut floor_text: Query<&mut Text, (With<FloorText>, Without<HealthText>)>,
) {
    if let Ok(stats_guard) = stats.0.read() {
        if let Ok(mut text) = floor_text.get_single_mut() {
            *text = Text::new(format!("Floor {}", stats_guard.floor));
        }
    }

    if let Ok(cs) = player_stats.get_single() {
        if let Ok(mut text) = health_text.get_single_mut() {
            *text = Text::new(format!(
                "HP: {} / {}",
                cs.health.0 as u32, cs.max_health.0 as u32
            ));
        }
    }
}
