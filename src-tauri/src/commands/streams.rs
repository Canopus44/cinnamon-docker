//! Comandos Tauri de streams: logs, stats, terminal, pull y eventos globales.

use crate::docker::streams::{
    self, DockerEvent, ExportedLogDto, LogEvent, PullEvent, StatsEvent, TerminalEvent,
};
use crate::docker::system;
use crate::docker::DockerClient;
use crate::error::AppError;
use crate::state::{AppState, Session};
use futures_util::StreamExt;
use serde_json::json;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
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

const EXPORT_TAIL_DEFAULT: u32 = 10_000;
const EXPORT_TAIL_MAX: u32 = 100_000;
const EXPORT_ID_MAX_CHARS: usize = 64;

fn validate_export_id(id: &str) -> Result<String, AppError> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return Err(AppError::invalid_input(
            "El contenedor no puede estar vacío",
        ));
    }
    Ok(trimmed.to_string())
}

fn resolve_export_tail(tail: Option<u32>) -> Result<u32, AppError> {
    match tail {
        Some(0) => Err(AppError::invalid_input(
            "El número de líneas a exportar debe ser mayor que cero",
        )),
        Some(value) => Ok(value.min(EXPORT_TAIL_MAX)),
        None => Ok(EXPORT_TAIL_DEFAULT),
    }
}

/// Deja solo caracteres seguros para un nombre de archivo.
fn sanitize_id(id: &str) -> String {
    let sanitized: String = id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        .take(EXPORT_ID_MAX_CHARS)
        .collect();
    if sanitized.is_empty() {
        "container".to_string()
    } else {
        sanitized
    }
}

fn export_file_name(id: &str, unix_secs: u64) -> String {
    format!("cinnamon-docker-logs-{}-{unix_secs}.log", sanitize_id(id))
}

fn create_unique_log_file(
    dir: &Path,
    id: &str,
    unix_secs: u64,
) -> Result<(PathBuf, std::fs::File), AppError> {
    let base = export_file_name(id, unix_secs);
    let stem = base.strip_suffix(".log").unwrap_or(&base);
    for attempt in 0u32..1000 {
        let name = if attempt == 0 {
            base.clone()
        } else {
            format!("{stem}-{attempt}.log")
        };
        let path = dir.join(&name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(AppError::internal(
                    "No se pudo crear el archivo de logs",
                    Some(format!("{}: {error}", path.display())),
                ))
            }
        }
    }
    Err(AppError::conflict(Some(
        "Se agotaron los nombres disponibles para exportar los logs".to_string(),
    )))
}

#[tauri::command]
pub async fn export_container_logs(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    timestamps: bool,
    tail: Option<u32>,
) -> Result<ExportedLogDto, AppError> {
    let id = validate_export_id(&id)?;
    let tail = resolve_export_tail(tail)?;
    let client = state.client().await?;
    let content = streams::collect_logs(&client, &id, timestamps, tail).await?;

    let dir = app.path().download_dir().map_err(|error| {
        AppError::internal(
            "No se pudo localizar la carpeta de Descargas",
            Some(error.to_string()),
        )
    })?;
    if !dir.exists() {
        std::fs::create_dir_all(&dir).map_err(|error| {
            AppError::internal(
                "No se pudo crear la carpeta de Descargas",
                Some(format!("{}: {error}", dir.display())),
            )
        })?;
    }

    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    let (path, mut file) = create_unique_log_file(&dir, &id, unix_secs)?;
    if let Err(error) = file.write_all(content.as_bytes()) {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Err(AppError::internal(
            "No se pudo escribir el archivo de logs",
            Some(format!("{}: {error}", path.display())),
        ));
    }

    Ok(ExportedLogDto {
        path: path.to_string_lossy().into_owned(),
        bytes: content.len() as u64,
    })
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
            "network".to_string(),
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

#[cfg(test)]
mod tests {
    use super::{
        create_unique_log_file, export_file_name, resolve_export_tail, sanitize_id,
        validate_export_id, EXPORT_TAIL_DEFAULT, EXPORT_TAIL_MAX,
    };
    use crate::docker::streams::ExportedLogDto;

    #[test]
    fn id_vacio_es_invalid_input() {
        assert_eq!(validate_export_id("  ").unwrap_err().code, "invalidInput");
        assert_eq!(validate_export_id(" abc ").unwrap(), "abc");
    }

    #[test]
    fn tail_por_defecto_cap_y_cero_rechazado() {
        assert_eq!(resolve_export_tail(None).unwrap(), EXPORT_TAIL_DEFAULT);
        assert_eq!(resolve_export_tail(Some(999_999)).unwrap(), EXPORT_TAIL_MAX);
        assert_eq!(resolve_export_tail(Some(50)).unwrap(), 50);
        assert_eq!(
            resolve_export_tail(Some(0)).unwrap_err().code,
            "invalidInput"
        );
    }

    #[test]
    fn saneado_elimina_rutas_y_puntos() {
        for input in ["../../etc/passwd", "a/b\\c", "..", "a b;rm -rf /"] {
            let name = export_file_name(input, 1_700_000_000);
            assert!(name.starts_with("cinnamon-docker-logs-"));
            assert!(name.ends_with("-1700000000.log"));
            assert!(!name.contains(".."));
            assert!(!name.contains('/'));
            assert!(!name.contains('\\'));
            let safe = sanitize_id(input);
            assert!(safe
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'));
        }
        assert_eq!(sanitize_id("../../"), "container");
        assert_eq!(sanitize_id(&"a".repeat(200)).len(), 64);
    }

    #[test]
    fn crea_archivo_nuevo_con_sufijo_si_colisiona() {
        let dir =
            std::env::temp_dir().join(format!("cinnamon-docker-logs-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("crear dir temporal");

        let (first_path, _first) =
            create_unique_log_file(&dir, "abc/../def", 123).expect("primer archivo");
        let (second_path, _second) =
            create_unique_log_file(&dir, "abc/../def", 123).expect("segundo archivo");
        assert_ne!(first_path, second_path);
        assert!(first_path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with("-123.log")));
        assert!(second_path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with("-123-1.log")));
        assert!(second_path
            .parent()
            .is_some_and(|parent| parent == dir.as_path()));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dto_exportado_serializa_en_camel_case() {
        let dto = ExportedLogDto {
            path: "/home/user/Descargas/log.log".to_string(),
            bytes: 42,
        };
        let value = serde_json::to_value(&dto).expect("debe serializar");
        assert_eq!(
            value.get("path").and_then(|v| v.as_str()),
            Some("/home/user/Descargas/log.log")
        );
        assert_eq!(value.get("bytes").and_then(|v| v.as_u64()), Some(42));
    }
}
