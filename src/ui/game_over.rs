use crate::state::GameState;
use crate::stats::SharedStats;
use crate::ui::despawn_screen;
use bevy::prelude::*;

pub struct GameOverPlugin;

impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::GameOver), spawn_game_over)
            .add_systems(
                OnExit(GameState::GameOver),
                despawn_screen::<GameOverScreen>,
            )
            .add_systems(
                Update,
                game_over_input.run_if(in_state(GameState::GameOver)),
            );
    }
}

#[derive(Component)]
struct GameOverScreen;

fn spawn_game_over(mut commands: Commands, stats: Res<SharedStats>) {
    let (floor, kills) = stats
        .0
        .read()
        .map(|s| (s.floor, s.kills))
        .unwrap_or_default();

    commands
        .spawn((
            GameOverScreen,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(16.),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("You Died"),
                TextFont {
                    font_size: 64.,
                    ..default()
                },
            ));
            parent.spawn((
                Text::new(format!("Floor {}  |  {} kills", floor, kills)),
                TextFont {
                    font_size: 28.,
                    ..default()
                },
            ));
            parent.spawn((
                Text::new("Press Enter to return to menu"),
                TextFont {
                    font_size: 20.,
                    ..default()
                },
            ));
        });
    // TODO: trigger async stats save here (Tokio — milestone 8)
}

fn game_over_input(keyboard: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<GameState>>) {
    if keyboard.just_pressed(KeyCode::Enter) {
        next.set(GameState::MainMenu);
    }
}
