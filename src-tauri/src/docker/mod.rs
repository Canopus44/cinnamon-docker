pub mod client;
pub mod containers;
pub mod engine;
pub mod images;
pub mod networks;
pub mod streams;
pub mod system;
pub mod volumes;

pub use client::DockerClient;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PruneResultDto {
    pub deleted: Vec<String>,
    pub space_reclaimed: i64,
}
