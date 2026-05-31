use bevy::prelude::*;

pub mod character_select;
pub mod game_over;
pub mod hud;
pub mod main_menu;
pub mod path_select;

pub use character_select::CharacterSelectPlugin;
pub use game_over::GameOverPlugin;
pub use hud::HudPlugin;
pub use main_menu::MainMenuPlugin;
pub use path_select::PathSelectPlugin;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MainMenuPlugin,
            CharacterSelectPlugin,
            HudPlugin,
            PathSelectPlugin,
            GameOverPlugin,
        ));
    }
}

/// Despawn all entities tagged with `T` — call this in every OnExit system
pub fn despawn_screen<T: Component>(mut commands: Commands, query: Query<Entity, With<T>>) {
    for e in &query {
        commands.entity(e).despawn_recursive();
    }
}
