//! Comandos Tauri de contenedores.

use crate::docker::containers::{
    self, BulkResult, ContainerDto, CreateContainerSpec, CreatedContainerDto,
};
use crate::error::AppError;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn containers_list(state: State<'_, AppState>) -> Result<Vec<ContainerDto>, AppError> {
    let client = state.client().await?;
    containers::list(&client).await
}

#[tauri::command]
pub async fn container_inspect(
    state: State<'_, AppState>,
    id: String,
) -> Result<serde_json::Value, AppError> {
    let client = state.client().await?;
    containers::inspect(&client, &id).await
}

#[tauri::command]
pub async fn container_start(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let client = state.client().await?;
    containers::start(&client, &id).await
}

#[tauri::command]
pub async fn container_stop(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let client = state.client().await?;
    containers::stop(&client, &id).await
}

#[tauri::command]
pub async fn container_restart(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let client = state.client().await?;
    containers::restart(&client, &id).await
}

#[tauri::command]
pub async fn container_pause(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let client = state.client().await?;
    containers::pause(&client, &id).await
}

#[tauri::command]
pub async fn container_unpause(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let client = state.client().await?;
    containers::unpause(&client, &id).await
}

#[tauri::command]
pub async fn container_remove(
    state: State<'_, AppState>,
    id: String,
    remove_volumes: bool,
) -> Result<(), AppError> {
    let client = state.client().await?;
    containers::remove(&client, &id, remove_volumes).await
}

#[tauri::command]
pub async fn containers_action(
    state: State<'_, AppState>,
    ids: Vec<String>,
    action: String,
) -> Result<BulkResult, AppError> {
    let client = state.client().await?;
    containers::bulk_action(&client, ids, &action).await
}

#[tauri::command]
pub async fn containers_remove(
    state: State<'_, AppState>,
    ids: Vec<String>,
    remove_volumes: bool,
) -> Result<BulkResult, AppError> {
    let client = state.client().await?;
    containers::bulk_remove(&client, ids, remove_volumes).await
}

#[tauri::command]
pub async fn container_create(
    state: State<'_, AppState>,
    spec: CreateContainerSpec,
) -> Result<CreatedContainerDto, AppError> {
    let client = state.client().await?;
    containers::create(&client, spec).await
}
