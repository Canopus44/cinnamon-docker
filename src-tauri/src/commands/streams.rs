//! Comandos Tauri de streams: logs, stats, terminal, pull y eventos globales.

use crate::docker::streams::{self, DockerEvent, LogEvent, PullEvent, StatsEvent, TerminalEvent};
use crate::docker::system;
use crate::docker::DockerClient;
use crate::error::AppError;
use crate::state::{AppState, Session};
use futures_util::StreamExt;
use serde_json::json;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

const EVENT_BACKOFF_SECS: [u64; 5] = [1, 2, 5, 10, 30];

#[tauri::command]
pub async fn logs_start(
    state: State<'_, AppState>,
    id: String,
    follow: bool,
    timestamps: bool,
    tail: Option<u32>,
    channel: Channel<LogEvent>,
) -> Result<String, AppError> {
    let client = state.client_or_connect().await?;
    let cancel = CancellationToken::new();
    let registry = state.sessions();
    let session_id = registry
        .insert(Session::Logs {
            cancel: cancel.clone(),
        })
        .await?;

    let options = streams::logs_options(follow, timestamps, tail);
    let finish_id = session_id.clone();
    tauri::async_runtime::spawn(async move {
        streams::run_logs(client, id, options, channel, cancel).await;
        registry.remove(&finish_id).await;
    });

    Ok(session_id)
}

#[tauri::command]
pub async fn logs_stop(state: State<'_, AppState>, session_id: String) -> Result<(), AppError> {
    state.sessions().stop(&session_id).await
}

#[tauri::command]
pub async fn stats_start(
    state: State<'_, AppState>,
    id: String,
    channel: Channel<StatsEvent>,
) -> Result<String, AppError> {
    // Cliente propio por sesión: si comparten pool, el HTTP serializa los streams de stats.
    let client = DockerClient::connect()?;
    // El cliente nuevo necesita el handshake que el cliente compartido ya hacía al conectar.
    client.ping().await?;
    let cancel = CancellationToken::new();
    let registry = state.sessions();
    let session_id = registry
        .insert(Session::Stats {
            cancel: cancel.clone(),
        })
        .await?;

    let finish_id = session_id.clone();
    tauri::async_runtime::spawn(async move {
        streams::run_stats(client, id, channel, cancel).await;
        registry.remove(&finish_id).await;
    });

    Ok(session_id)
}

#[tauri::command]
pub async fn stats_stop(state: State<'_, AppState>, session_id: String) -> Result<(), AppError> {
    state.sessions().stop(&session_id).await
}

#[tauri::command]
pub async fn terminal_open(
    state: State<'_, AppState>,
    id: String,
    shell: String,
    cols: u16,
    rows: u16,
    channel: Channel<TerminalEvent>,
) -> Result<String, AppError> {
    let client = state.client_or_connect().await?;
    let registry = state.sessions();
    // Reserva antes de crear el exec: al llegar al límite no debe quedar un proceso huérfano.
    registry.ensure_capacity().await?;
    let terminal = streams::open_terminal(&client, &id, &shell, cols, rows).await?;
    let (input, receiver) = mpsc::channel::<Vec<u8>>(64);
    let cancel = CancellationToken::new();
    let session_id = match registry
        .insert(Session::Terminal {
            cancel: cancel.clone(),
            exec_id: terminal.exec_id.clone(),
            input,
        })
        .await
    {
        Ok(session_id) => session_id,
        Err(error) => {
            // Carrera: el hueco se ocupó entre la comprobación y el insert.
            streams::discard_terminal(terminal).await;
            return Err(error);
        }
    };

    tauri::async_runtime::spawn(streams::run_terminal_writer(terminal.input, receiver));

    let finish_id = session_id.clone();
    let finish_registry = registry.clone();
    tauri::async_runtime::spawn(async move {
        streams::run_terminal_reader(client, terminal.exec_id, terminal.output, channel, cancel)
            .await;
        finish_registry.remove(&finish_id).await;
    });

    Ok(session_id)
}

#[tauri::command]
pub async fn terminal_input(
    state: State<'_, AppState>,
    session_id: String,
    data: String,
) -> Result<(), AppError> {
    state.sessions().input(&session_id, data.into_bytes()).await
}

#[tauri::command]
pub async fn terminal_resize(
    state: State<'_, AppState>,
    session_id: String,
    cols: u16,
    rows: u16,
) -> Result<(), AppError> {
    let client = state.client_or_connect().await?;
    let exec_id = state.sessions().exec_id(&session_id).await?;
    streams::resize(&client, &exec_id, cols, rows).await
}

#[tauri::command]
pub async fn terminal_close(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), AppError> {
    state.sessions().stop(&session_id).await
}

#[tauri::command]
pub async fn image_pull(
    state: State<'_, AppState>,
    reference: String,
    channel: Channel<PullEvent>,
) -> Result<String, AppError> {
    let client = state.client_or_connect().await?;
    let cancel = CancellationToken::new();
    let registry = state.sessions();
    let session_id = registry
        .insert(Session::Pull {
            cancel: cancel.clone(),
        })
        .await?;

    let finish_id = session_id.clone();
    tauri::async_runtime::spawn(async move {
        streams::run_pull(client, reference, channel, cancel).await;
        registry.remove(&finish_id).await;
    });

    Ok(session_id)
}

#[tauri::command]
pub async fn image_pull_cancel(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), AppError> {
    state.sessions().stop(&session_id).await
}

#[tauri::command]
pub async fn streams_stop_all(state: State<'_, AppState>) -> Result<(), AppError> {
    state.sessions().stop_all().await;
    Ok(())
}

/// Segundos de stream sano tras los que el backoff vuelve a empezar.
const EVENT_HEALTHY_SECS: u64 = 10;

/// Arranca el único loop de eventos globales. Se llama una vez en `setup`.
pub fn spawn_events(app: AppHandle) {
    tauri::async_runtime::spawn(events_loop(app));
}

async fn events_loop(app: AppHandle) {
    let mut attempt = 0usize;
    loop {
        let started = Instant::now();
        let client = {
            let state = app.state::<AppState>();
            state.client_or_connect().await
        };

        let events = match client {
            Ok(client) => {
                let status = system::daemon_status(&client).await;
                crate::tray::set_engine_running(&app, status.state == "running");
                let _ = app.emit("daemon://status", status);
                let _ = app.emit("daemon://connected", ());
                let (events, failure) = drain_events(&app, &client).await;
                let message = failure.map(|error| error.message);
                let _ = app.emit("daemon://disconnected", json!({ "message": message }));
                events
            }
            Err(error) => {
                let status = system::failure_status(error.clone());
                crate::tray::set_engine_running(&app, status.state == "running");
                let _ = app.emit("daemon://status", status);
                let _ = app.emit("daemon://disconnected", json!({ "message": error.message }));
                0
            }
        };

        // El cliente guardado puede haber quedado muerto tras un reinicio del daemon.
        {
            let state = app.state::<AppState>();
            state.disconnect().await;
        }

        if events > 0 || started.elapsed() >= Duration::from_secs(EVENT_HEALTHY_SECS) {
            attempt = 0;
        }
        let index = attempt.min(EVENT_BACKOFF_SECS.len() - 1);
        attempt = index + 1;
        tokio::time::sleep(Duration::from_secs(EVENT_BACKOFF_SECS[index])).await;
    }
}

/// Devuelve los eventos recibidos y el fallo que cortó el stream, si lo hubo.
async fn drain_events(
    app: &AppHandle,
    client: &crate::docker::DockerClient,
) -> (usize, Option<AppError>) {
    let mut filters = HashMap::new();
    filters.insert(
        "type".to_string(),
        vec![
            "container".to_string(),
            "image".to_string(),
            "volume".to_string(),
        ],
    );
    let options = bollard::query_parameters::EventsOptions {
        since: None,
        until: None,
        filters: Some(filters),
    };
    let mut stream = client.raw().events(Some(options));
    let mut events = 0usize;
    while let Some(item) = stream.next().await {
        match item {
            Ok(event) => {
                events += 1;
                let event: DockerEvent = streams::docker_event(event);
                let _ = app.emit("docker://event", event);
            }
            Err(error) => return (events, Some(AppError::from(error))),
        }
    }
    (events, None)
}
