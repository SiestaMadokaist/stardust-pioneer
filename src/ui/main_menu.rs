use crate::state::GameState;
use crate::ui::despawn_screen;
use bevy::prelude::*;

pub struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::MainMenu), spawn_main_menu)
            .add_systems(
                OnExit(GameState::MainMenu),
                despawn_screen::<MainMenuScreen>,
            )
            .add_systems(Update, menu_input.run_if(in_state(GameState::MainMenu)));
    }
}

#[derive(Component)]
struct MainMenuScreen;

fn spawn_main_menu(mut commands: Commands) {
    commands
        .spawn((
            MainMenuScreen,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(24.),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Stardust Frontier"),
                TextFont {
                    font_size: 64.,
                    ..default()
                },
            ));
            parent.spawn((
                Text::new("Press Enter to start"),
                TextFont {
                    font_size: 24.,
                    ..default()
                },
            ));
        });
}

fn menu_input(keyboard: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<GameState>>) {
    if keyboard.just_pressed(KeyCode::Enter) {
        next.set(GameState::CharacterSelect);
    }
}
