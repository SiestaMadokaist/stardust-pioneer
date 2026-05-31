use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};

pub struct StatsPlugin;

impl Plugin for StatsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SharedStats(Arc::new(RwLock::new(RunStats::default()))));
        // TODO: add_systems to increment kills when an Enemy gets Dead marker
        // TODO: add_systems to tick elapsed_secs each frame
        // TODO: add_systems on GameState::GameOver to trigger async save
    }
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
pub struct RunStats {
    pub kills: u32,
    pub floor: u32,
    pub elapsed_secs: f32,
}

/// Arc<RwLock<>> so HUD, game systems, and async save tasks all share one copy safely
#[derive(Resource, Clone)]
pub struct SharedStats(pub Arc<RwLock<RunStats>>);

// MILESTONE 8 — THREADING POINT (Tokio async):
//
// Call from a Bevy system via AsyncComputeTaskPool or a dedicated Tokio runtime:
//
// pub async fn save_run(stats: RunStats, path: &str) -> std::io::Result<()> {
//     let json = serde_json::to_string_pretty(&stats)?;   // sync but cheap
//     tokio::fs::write(path, json).await
// }
//
// pub async fn load_best_run(path: &str) -> std::io::Result<RunStats> {
//     let json = tokio::fs::read_to_string(path).await?;
//     Ok(serde_json::from_str(&json)?)
// }
