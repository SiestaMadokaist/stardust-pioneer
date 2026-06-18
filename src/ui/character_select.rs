use crate::characters::{CharacterKind, SelectedCharacter};
use crate::state::GameState;
use crate::ui::despawn_screen;
use bevy::prelude::*;

pub struct CharacterSelectPlugin;

impl Plugin for CharacterSelectPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::CharacterSelect), spawn_character_select)
            .add_systems(
                OnExit(GameState::CharacterSelect),
                despawn_screen::<CharacterSelectScreen>,
            )
            .add_systems(
                Update,
                character_select_input.run_if(in_state(GameState::CharacterSelect)),
            );
    }
}

#[derive(Component)]
struct CharacterSelectScreen;

fn spawn_character_select(mut commands: Commands) {
    commands
        .spawn((
            CharacterSelectScreen,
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
                Text::new("Choose your character"),
                TextFont {
                    font_size: 40.,
                    ..default()
                },
            ));
            parent.spawn((
                Text::new("[1] Warrior  [2] Mage  [3] Rogue"),
                TextFont {
                    font_size: 24.,
                    ..default()
                },
            ));
        });
    // TODO: replace text labels with character cards showing stats + art
}

fn character_select_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut selected: ResMut<SelectedCharacter>,
    mut next: ResMut<NextState<GameState>>,
) {
    let chosen = if keyboard.just_pressed(KeyCode::Digit1) {
        Some(CharacterKind::Warrior)
    } else if keyboard.just_pressed(KeyCode::Digit2) {
        Some(CharacterKind::Mage)
    } else if keyboard.just_pressed(KeyCode::Digit3) {
        Some(CharacterKind::Rogue)
    } else {
        None
    };

    if let Some(kind) = chosen {
        selected.0 = kind;
        next.set(GameState::InRoom);
    }
}
