use crate::state::GameState;
use crate::ui::despawn_screen;
use bevy::prelude::*;

pub struct PathSelectPlugin;

impl Plugin for PathSelectPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::PathSelect), spawn_path_select)
            .add_systems(
                OnExit(GameState::PathSelect),
                despawn_screen::<PathSelectScreen>,
            )
            .add_systems(
                Update,
                path_select_input.run_if(in_state(GameState::PathSelect)),
            );
    }
}

#[derive(Component)]
struct PathSelectScreen;

fn spawn_path_select(mut commands: Commands) {
    commands
        .spawn((
            PathSelectScreen,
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
                Text::new("Choose your path"),
                TextFont {
                    font_size: 40.,
                    ..default()
                },
            ));
            parent.spawn((
                Text::new("[1] Combat room  [2] Elite room  [3] Treasure room"),
                TextFont {
                    font_size: 22.,
                    ..default()
                },
            ));
        });
    // TODO: pull actual room options from the background generator (room.rs channel)
    // TODO: show room type icons and difficulty indicators
}

fn path_select_input(keyboard: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<GameState>>) {
    // TODO: store the chosen RoomKind as a resource before transitioning
    if keyboard.just_pressed(KeyCode::Digit1)
        || keyboard.just_pressed(KeyCode::Digit2)
        || keyboard.just_pressed(KeyCode::Digit3)
    {
        next.set(GameState::InRoom);
    }
}
