use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    MainMenu,
    CharacterSelect,
    InRoom,       // active combat
    PathSelect,   // picking which door/room to enter next
    Paused,       // overlay — game world still exists
    GameOver,
}
