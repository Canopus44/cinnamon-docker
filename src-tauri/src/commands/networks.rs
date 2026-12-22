//! Comandos Tauri de redes.

use crate::docker::networks::{
    self, CreateNetworkSpec, CreatedNetworkDto, NetworkDetailDto, NetworkDto, NetworkPruneResultDto,
};
use crate::error::AppError;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn networks_list(state: State<'_, AppState>) -> Result<Vec<NetworkDto>, AppError> {
    let client = state.client().await?;
    networks::list(&client).await
}

#[tauri::command]
pub async fn network_inspect(
    state: State<'_, AppState>,
    name: String,
) -> Result<NetworkDetailDto, AppError> {
    let client = state.client().await?;
    networks::inspect(&client, &name).await
}

#[tauri::command]
pub async fn network_create(
    state: State<'_, AppState>,
    spec: CreateNetworkSpec,
) -> Result<CreatedNetworkDto, AppError> {
    let client = state.client().await?;
    networks::create(&client, spec).await
}

#[tauri::command]
pub async fn network_remove(state: State<'_, AppState>, name: String) -> Result<(), AppError> {
    let client = state.client().await?;
    networks::remove(&client, &name).await
}

#[tauri::command]
pub async fn networks_prune(state: State<'_, AppState>) -> Result<NetworkPruneResultDto, AppError> {
    let client = state.client().await?;
    networks::prune(&client).await
}

#[tauri::command]
pub async fn network_connect(
    state: State<'_, AppState>,
    name: String,
    container: String,
) -> Result<(), AppError> {
    let client = state.client().await?;
    networks::connect(&client, &name, &container).await
}

#[tauri::command]
pub async fn network_disconnect(
    state: State<'_, AppState>,
    name: String,
    container: String,
    force: bool,
) -> Result<(), AppError> {
    let client = state.client().await?;
    networks::disconnect(&client, &name, &container, force).await
}
