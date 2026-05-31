use bevy::prelude::*;
use crossbeam_channel::{unbounded, Receiver, Sender};

pub struct RoomPlugin;

impl Plugin for RoomPlugin {
    fn build(&self, app: &mut App) {
        let (tx, rx) = unbounded::<RoomLayout>();
        app.insert_resource(RoomGeneratorTx(tx))
            .insert_resource(RoomGeneratorRx(rx))
            .add_systems(Startup, spawn_room)
            .add_systems(Update, (check_room_clear, receive_next_room));
    }
}

/// Produced by the background generator thread; describes what to spawn next
#[derive(Debug, Clone)]
pub struct RoomLayout {
    pub floor: u32,
    pub enemy_spawns: Vec<Vec2>,
    pub kind: RoomKind,
}

#[derive(Debug, Clone)]
pub enum RoomKind {
    Normal,
    Elite,
    Boss,
    Treasure,
}

#[derive(Component)]
pub struct Room {
    pub layout: RoomLayout,
    pub cleared: bool,
}

#[derive(Component)]
pub struct Wall;

#[derive(Component)]
pub struct Door {
    pub locked: bool,
}

#[derive(Resource)]
pub struct RoomGeneratorTx(pub Sender<RoomLayout>);

#[derive(Resource)]
pub struct RoomGeneratorRx(pub Receiver<RoomLayout>);

fn spawn_room(mut _commands: Commands, _tx: Res<RoomGeneratorTx>) {
    // TODO: spawn arena walls + locked Door entities

    // MILESTONE 6 — THREADING POINT (std::thread + channel):
    //
    // Kick off the background generator so next room is ready before the player finishes this one:
    //
    // let tx = tx.0.clone();
    // std::thread::spawn(move || {
    //     let layout = generate_layout(floor);   // expensive: rng, pathfinding, etc.
    //     tx.send(layout).ok();
    // });
}

fn check_room_clear(
    enemies: Query<&crate::enemies::Enemy>,
    mut rooms: Query<&mut Room>,
    mut doors: Query<&mut Door>,
) {
    // TODO: if enemies is_empty() && !room.cleared → unlock all Doors, set cleared = true
    let _ = (enemies, rooms, doors);
}

fn receive_next_room(rx: Res<RoomGeneratorRx>, _commands: Commands) {
    // MILESTONE 6 — non-blocking receive from the generator thread:
    //
    // if let Ok(layout) = rx.0.try_recv() {
    //     // stash layout as a resource; apply it during RoomTransition state
    // }
    let _ = rx;
}
