//! Streams de logs, métricas, terminal, pull y eventos.

use crate::docker::DockerClient;
use crate::error::AppError;
use crate::util::{timed, ACTION_TIMEOUT_SECS};
use bollard::container::LogOutput;
use bollard::exec::{CreateExecOptions, ResizeExecOptions, StartExecOptions, StartExecResults};
use bollard::models::{ContainerStatsResponse, EventMessage};
use bollard::query_parameters::{
    CreateImageOptionsBuilder, LogsOptions, LogsOptionsBuilder, StatsOptionsBuilder,
};
use futures_util::{Stream, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::pin::Pin;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::ipc::Channel;
use tokio::io::{AsyncWrite, AsyncWriteExt};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LogEvent {
    pub kind: String,
    pub stream: String,
    pub text: String,
    pub message: Option<String>,
}

impl LogEvent {
    pub fn line(stream: &str, text: String) -> Self {
        Self {
            kind: "line".to_string(),
            stream: stream.to_string(),
            text,
            message: None,
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            kind: "error".to_string(),
            stream: "stderr".to_string(),
            text: String::new(),
            message: Some(message),
        }
    }

    pub fn end() -> Self {
        Self {
            kind: "end".to_string(),
            stream: "stdout".to_string(),
            text: String::new(),
            message: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportedLogDto {
    pub path: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StatsEvent {
    pub kind: String,
    pub cpu: f64,
    pub memory_used: u64,
    pub memory_limit: u64,
    pub memory_percent: f64,
    pub network_rx: u64,
    pub network_tx: u64,
    pub block_read: u64,
    pub block_write: u64,
    pub pids: u64,
    pub timestamp: i64,
    pub message: Option<String>,
}

impl StatsEvent {
    fn end() -> Self {
        Self {
            kind: "end".to_string(),
            ..Default::default()
        }
    }

    fn error(message: String) -> Self {
        Self {
            kind: "error".to_string(),
            message: Some(message),
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TerminalEvent {
    pub kind: String,
    pub data: String,
    pub code: Option<i64>,
    pub message: Option<String>,
}

impl TerminalEvent {
    pub fn data(data: String) -> Self {
        Self {
            kind: "data".to_string(),
            data,
            code: None,
            message: None,
        }
    }

    pub fn exit(code: Option<i64>) -> Self {
        Self {
            kind: "exit".to_string(),
            data: String::new(),
            code,
            message: None,
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            kind: "error".to_string(),
            data: String::new(),
            code: None,
            message: Some(message),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PullEvent {
    pub kind: String,
    pub status: String,
    pub id: Option<String>,
    pub current: Option<i64>,
    pub total: Option<i64>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DockerEvent {
    pub event_type: String,
    pub action: String,
    pub id: String,
    pub time: i64,
    pub attributes: HashMap<String, String>,
}

pub fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default()
}

pub fn logs_options(follow: bool, timestamps: bool, tail: Option<u32>) -> LogsOptions {
    let tail = tail
        .map(|value| value.to_string())
        .unwrap_or_else(|| "200".to_string());
    LogsOptionsBuilder::default()
        .stdout(true)
        .stderr(true)
        .follow(follow)
        .timestamps(timestamps)
        .tail(&tail)
        .build()
}

/// Separa un bloque de logs en su canal y su texto ya decodificado.
pub fn log_parts(output: LogOutput) -> (&'static str, String) {
    match output {
        LogOutput::StdErr { message } => ("stderr", String::from_utf8_lossy(&message).into_owned()),
        LogOutput::StdOut { message }
        | LogOutput::StdIn { message }
        | LogOutput::Console { message } => {
            ("stdout", String::from_utf8_lossy(&message).into_owned())
        }
    }
}

pub async fn run_logs(
    client: DockerClient,
    container_id: String,
    options: LogsOptions,
    channel: Channel<LogEvent>,
    cancel: CancellationToken,
) {
    let mut stream = client.raw().logs(&container_id, Some(options));
    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                let _ = channel.send(LogEvent::end());
                break;
            }
            item = stream.next() => match item {
                None => {
                    let _ = channel.send(LogEvent::end());
                    break;
                }
                Some(Ok(output)) => {
                    let (stream_name, text) = log_parts(output);
                    if channel.send(LogEvent::line(stream_name, text)).is_err() {
                        break;
                    }
                }
                Some(Err(error)) => {
                    let error = AppError::from(error);
                    let message = match error.detail {
                        Some(detail) => format!("{} ({detail})", error.message),
                        None => error.message,
                    };
                    let _ = channel.send(LogEvent::error(message));
                    break;
                }
            }
        }
    }
}

/// Recolecta logs no-follow de stdout y stderr en un solo texto.
pub async fn collect_logs(
    client: &DockerClient,
    container_id: &str,
    timestamps: bool,
    tail: u32,
) -> Result<String, AppError> {
    let options = logs_options(false, timestamps, Some(tail));
    let mut stream = client.raw().logs(container_id, Some(options));
    timed(ACTION_TIMEOUT_SECS, async move {
        let mut output = String::new();
        while let Some(item) = stream.next().await {
            let (_, text) = log_parts(item?);
            output.push_str(&text);
        }
        Ok(output)
    })
    .await
}

/// CPU en porcentaje a partir de los deltas del propio muestreo.
pub fn cpu_percent(stats: &ContainerStatsResponse) -> f64 {
    let current = stats.cpu_stats.as_ref();
    let previous = stats.precpu_stats.as_ref();
    let cpu_total = current
        .and_then(|stats| stats.cpu_usage.as_ref())
        .and_then(|usage| usage.total_usage);
    let cpu_previous = previous
        .and_then(|stats| stats.cpu_usage.as_ref())
        .and_then(|usage| usage.total_usage);
    let system_total = current.and_then(|stats| stats.system_cpu_usage);
    let system_previous = previous.and_then(|stats| stats.system_cpu_usage);

    match (cpu_total, cpu_previous, system_total, system_previous) {
        (Some(cpu), Some(cpu_prev), Some(system), Some(system_prev)) => {
            let cpu_delta = cpu as f64 - cpu_prev as f64;
            let system_delta = system as f64 - system_prev as f64;
            if cpu_delta <= 0.0 || system_delta <= 0.0 {
                return 0.0;
            }
            let cpus = current
                .and_then(|stats| stats.online_cpus)
                .unwrap_or(1)
                .max(1);
            cpu_delta / system_delta * cpus as f64 * 100.0
        }
        _ => 0.0,
    }
}

fn memory_values(stats: &ContainerStatsResponse) -> (u64, u64, f64) {
    let Some(memory) = stats.memory_stats.as_ref() else {
        return (0, 0, 0.0);
    };
    let usage = memory.usage.unwrap_or(0);
    let cache = memory
        .stats
        .as_ref()
        .and_then(|values| values.get("cache").or_else(|| values.get("inactive_file")))
        .copied()
        .unwrap_or(0);
    let used = usage.saturating_sub(cache);
    let limit = memory.limit.unwrap_or(0);
    let percent = if limit > 0 {
        used as f64 / limit as f64 * 100.0
    } else {
        0.0
    };
    (used, limit, percent)
}

pub fn stats_event(stats: &ContainerStatsResponse) -> StatsEvent {
    let (memory_used, memory_limit, memory_percent) = memory_values(stats);
    let (network_rx, network_tx) = stats
        .networks
        .as_ref()
        .map(|networks| {
            networks.values().fold((0u64, 0u64), |(rx, tx), network| {
                (
                    rx.saturating_add(network.rx_bytes.unwrap_or(0)),
                    tx.saturating_add(network.tx_bytes.unwrap_or(0)),
                )
            })
        })
        .unwrap_or((0, 0));
    let (block_read, block_write) = stats
        .blkio_stats
        .as_ref()
        .and_then(|blkio| blkio.io_service_bytes_recursive.as_ref())
        .map(|entries| {
            entries.iter().fold((0u64, 0u64), |(read, write), entry| {
                let value = entry.value.unwrap_or(0);
                match entry.op.as_deref() {
                    Some(op) if op.eq_ignore_ascii_case("read") => {
                        (read.saturating_add(value), write)
                    }
                    Some(op) if op.eq_ignore_ascii_case("write") => {
                        (read, write.saturating_add(value))
                    }
                    _ => (read, write),
                }
            })
        })
        .unwrap_or((0, 0));

    StatsEvent {
        kind: "sample".to_string(),
        cpu: cpu_percent(stats),
        memory_used,
        memory_limit,
        memory_percent,
        network_rx,
        network_tx,
        block_read,
        block_write,
        pids: stats
            .pids_stats
            .as_ref()
            .and_then(|pids| pids.current)
            .unwrap_or(0),
        timestamp: now_millis(),
        message: None,
    }
}

pub async fn run_stats(
    client: DockerClient,
    container_id: String,
    channel: Channel<StatsEvent>,
    cancel: CancellationToken,
) {
    let options = StatsOptionsBuilder::default()
        .stream(true)
        .one_shot(false)
        .build();
    let mut stream = client.raw().stats(&container_id, Some(options));
    let mut last_emit: Option<Instant> = None;
    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                let _ = channel.send(StatsEvent::end());
                break;
            }
            item = stream.next() => match item {
                None => {
                    let _ = channel.send(StatsEvent::end());
                    break;
                }
                Some(Ok(stats)) => {
                    let now = Instant::now();
                    let ready = last_emit.is_none_or(|last| {
                        now.duration_since(last) >= Duration::from_secs(1)
                    });
                    if !ready {
                        continue;
                    }
                    last_emit = Some(now);
                    if channel.send(stats_event(&stats)).is_err() {
                        break;
                    }
                }
                Some(Err(error)) => {
                    eprintln!("stats {container_id}: {error}");
                    let error = AppError::from(error);
                    let message = match error.detail {
                        Some(detail) => format!("{} ({detail})", error.message),
                        None => error.message,
                    };
                    let _ = channel.send(StatsEvent::error(message));
                    break;
                }
            }
        }
    }
}

pub struct TerminalStart {
    pub exec_id: String,
    pub output: Pin<Box<dyn Stream<Item = Result<LogOutput, bollard::errors::Error>> + Send>>,
    pub input: Pin<Box<dyn AsyncWrite + Send>>,
}

/// Comprueba con un exec de un solo uso si la shell pedida existe en el contenedor.
async fn shell_available(client: &DockerClient, container_id: &str, shell: &str) -> bool {
    let config = CreateExecOptions {
        cmd: Some(vec![
            "/bin/sh".to_string(),
            "-c".to_string(),
            "command -v \"$1\" >/dev/null 2>&1".to_string(),
            "sh".to_string(),
            shell.to_string(),
        ]),
        attach_stdout: Some(true),
        attach_stderr: Some(true),
        ..Default::default()
    };
    let check = async {
        let created = client.raw().create_exec(container_id, config).await.ok()?;
        let started = client
            .raw()
            .start_exec(
                &created.id,
                Some(StartExecOptions {
                    detach: false,
                    tty: false,
                    output_capacity: None,
                }),
            )
            .await
            .ok()?;
        if let StartExecResults::Attached { mut output, .. } = started {
            while output.next().await.is_some() {}
        }
        let inspect = client.raw().inspect_exec(&created.id).await.ok()?;
        inspect.exit_code
    };
    matches!(
        tokio::time::timeout(Duration::from_secs(3), check).await,
        Ok(Some(0))
    )
}

/// Arranca una shell interactiva. `auto` prefiere bash y cae a sh dentro del contenedor.
pub async fn open_terminal(
    client: &DockerClient,
    container_id: &str,
    shell: &str,
    cols: u16,
    rows: u16,
) -> Result<TerminalStart, AppError> {
    let command = if shell == "auto" {
        vec![
            "/bin/sh".to_string(),
            "-c".to_string(),
            "command -v /bin/bash >/dev/null 2>&1 && exec /bin/bash; exec /bin/sh".to_string(),
        ]
    } else {
        if !shell_available(client, container_id, shell).await {
            return Err(AppError::internal(
                format!("No se encontró la shell {shell} dentro del contenedor"),
                Some("Prueba con /bin/sh o usa el valor auto".to_string()),
            ));
        }
        vec![shell.to_string()]
    };
    let config = CreateExecOptions {
        attach_stdin: Some(true),
        attach_stdout: Some(true),
        attach_stderr: Some(true),
        tty: Some(true),
        cmd: Some(command),
        ..Default::default()
    };

    let created = client
        .raw()
        .create_exec(container_id, config)
        .await
        .map_err(|error| terminal_error(shell, error))?;
    let started = client
        .raw()
        .start_exec(
            &created.id,
            Some(StartExecOptions {
                detach: false,
                tty: true,
                output_capacity: None,
            }),
        )
        .await
        .map_err(|error| terminal_error(shell, error))?;

    let StartExecResults::Attached { output, input } = started else {
        return Err(AppError::internal(
            "La terminal se abrió en modo desconectado",
            None,
        ));
    };

    // Un fallo de tamaño no impide usar la terminal; el frontend puede reintentarlo.
    let _ = client
        .raw()
        .resize_exec(
            &created.id,
            ResizeExecOptions {
                height: rows,
                width: cols,
            },
        )
        .await;

    Ok(TerminalStart {
        exec_id: created.id,
        output,
        input,
    })
}

fn terminal_error(shell: &str, error: bollard::errors::Error) -> AppError {
    let error = AppError::from(error);
    AppError::internal(
        format!("No se pudo abrir una terminal con {shell} en el contenedor"),
        Some(error.detail.unwrap_or(error.message)),
    )
}

pub async fn resize(
    client: &DockerClient,
    exec_id: &str,
    cols: u16,
    rows: u16,
) -> Result<(), AppError> {
    client
        .raw()
        .resize_exec(
            exec_id,
            ResizeExecOptions {
                height: rows,
                width: cols,
            },
        )
        .await
        .map_err(AppError::from)
}

/// Interrumpe y descarta un exec que no llegó a registrarse.
/// shortcut: la API de Docker no permite matar un exec, así que solo se interrumpe el proceso en primer plano.
pub async fn discard_terminal(terminal: TerminalStart) {
    let TerminalStart {
        mut input, output, ..
    } = terminal;
    let _ = input.write_all(&[0x03]).await;
    let _ = input.shutdown().await;
    drop(output);
}

pub async fn run_terminal_writer(
    mut input: Pin<Box<dyn AsyncWrite + Send>>,
    mut receiver: mpsc::Receiver<Vec<u8>>,
) {
    while let Some(bytes) = receiver.recv().await {
        if input.write_all(&bytes).await.is_err() {
            break;
        }
        if input.flush().await.is_err() {
            break;
        }
    }
}

pub async fn run_terminal_reader(
    client: DockerClient,
    exec_id: String,
    mut output: Pin<Box<dyn Stream<Item = Result<LogOutput, bollard::errors::Error>> + Send>>,
    channel: Channel<TerminalEvent>,
    cancel: CancellationToken,
) {
    loop {
        tokio::select! {
            _ = cancel.cancelled() => break,
            item = output.next() => match item {
                None => break,
                Some(Ok(output)) => {
                    let (_, text) = log_parts(output);
                    if channel.send(TerminalEvent::data(text)).is_err() {
                        break;
                    }
                }
                Some(Err(error)) => {
                    let error = AppError::from(error);
                    let message = error.detail.unwrap_or(error.message);
                    let _ = channel.send(TerminalEvent::error(message));
                    break;
                }
            }
        }
    }

    let code = client
        .raw()
        .inspect_exec(&exec_id)
        .await
        .ok()
        .and_then(|inspect| inspect.exit_code);
    let _ = channel.send(TerminalEvent::exit(code));
}

pub async fn run_pull(
    client: DockerClient,
    reference: String,
    channel: Channel<PullEvent>,
    cancel: CancellationToken,
) {
    let options = CreateImageOptionsBuilder::default()
        .from_image(&reference)
        .build();
    let mut stream = client.raw().create_image(Some(options), None, None);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                let _ = channel.send(pull_event("done", "Cancelado", None, None, None, None));
                break;
            }
            item = stream.next() => match item {
                None => {
                    let _ = channel.send(pull_event("done", "Completado", None, None, None, None));
                    break;
                }
                Some(Ok(info)) => {
                    let current = info.progress_detail.as_ref().and_then(|detail| detail.current);
                    let total = info.progress_detail.as_ref().and_then(|detail| detail.total);
                    let kind = if current.is_some() || total.is_some() {
                        "progress"
                    } else {
                        "status"
                    };
                    let status = info.status.unwrap_or_default();
                    if channel
                        .send(pull_event(
                            kind,
                            &status,
                            info.id,
                            current,
                            total,
                            None,
                        ))
                        .is_err()
                    {
                        break;
                    }
                }
                Some(Err(error)) => {
                    let error = AppError::from(error);
                    let _ = channel.send(pull_event(
                        "error",
                        "",
                        None,
                        None,
                        None,
                        Some(pull_error_message(&error)),
                    ));
                    break;
                }
            }
        }
    }
}

fn pull_event(
    kind: &str,
    status: &str,
    id: Option<String>,
    current: Option<i64>,
    total: Option<i64>,
    message: Option<String>,
) -> PullEvent {
    PullEvent {
        kind: kind.to_string(),
        status: status.to_string(),
        id,
        current,
        total,
        message,
    }
}

/// Los registros privados quedan fuera de este slice; 401 se explica con claridad.
fn pull_error_message(error: &AppError) -> String {
    let detail = error.detail.clone().unwrap_or_default();
    let text = format!("{} {detail}", error.message).to_lowercase();
    if text.contains("401")
        || text.contains("unauthorized")
        || text.contains("authentication required")
    {
        return "El registro exige autenticación: ejecuta docker login en el equipo. \
                Los registros privados todavía no se admiten."
            .to_string();
    }
    match &error.detail {
        Some(detail) => format!("{} ({detail})", error.message),
        None => error.message.clone(),
    }
}

pub fn docker_event(event: EventMessage) -> DockerEvent {
    let actor = event.actor.unwrap_or_default();
    DockerEvent {
        event_type: event
            .typ
            .map(|typ| format!("{typ:?}").to_lowercase())
            .unwrap_or_default(),
        action: event.action.unwrap_or_default(),
        id: actor.id.unwrap_or_default(),
        time: event.time.unwrap_or_else(|| now_millis() / 1000),
        attributes: actor.attributes.unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::{cpu_percent, log_parts, stats_event};
    use bollard::container::LogOutput;
    use bollard::models::{
        ContainerBlkioStatEntry, ContainerBlkioStats, ContainerCpuStats, ContainerCpuUsage,
        ContainerMemoryStats, ContainerNetworkStats, ContainerPidsStats, ContainerStatsResponse,
    };
    use std::collections::HashMap;

    fn cpu_stats(total: u64, system: u64, cpus: u32) -> ContainerCpuStats {
        ContainerCpuStats {
            cpu_usage: Some(ContainerCpuUsage {
                total_usage: Some(total),
                ..Default::default()
            }),
            system_cpu_usage: Some(system),
            online_cpus: Some(cpus),
            ..Default::default()
        }
    }

    #[test]
    fn cpu_con_deltas_validos() {
        let stats = ContainerStatsResponse {
            cpu_stats: Some(cpu_stats(200, 2_000, 2)),
            precpu_stats: Some(cpu_stats(100, 1_000, 2)),
            ..Default::default()
        };
        assert!((cpu_percent(&stats) - 20.0).abs() < f64::EPSILON);
    }

    #[test]
    fn cpu_con_deltas_invalidos_es_cero() {
        let same = ContainerStatsResponse {
            cpu_stats: Some(cpu_stats(100, 1_000, 2)),
            precpu_stats: Some(cpu_stats(100, 1_000, 2)),
            ..Default::default()
        };
        assert_eq!(cpu_percent(&same), 0.0);

        let missing = ContainerStatsResponse::default();
        assert_eq!(cpu_percent(&missing), 0.0);
    }

    #[test]
    fn mapea_logs_a_canal_y_texto() {
        let stdout = LogOutput::StdOut {
            message: "hola\n".into(),
        };
        assert_eq!(log_parts(stdout), ("stdout", "hola\n".to_string()));

        let stderr = LogOutput::StdErr {
            message: "error\n".into(),
        };
        assert_eq!(log_parts(stderr), ("stderr", "error\n".to_string()));

        let console = LogOutput::Console {
            message: "tty\n".into(),
        };
        assert_eq!(log_parts(console), ("stdout", "tty\n".to_string()));
    }

    #[test]
    fn resumen_de_stats_suma_red_y_bloqueo() {
        let mut networks = HashMap::new();
        networks.insert(
            "eth0".to_string(),
            ContainerNetworkStats {
                rx_bytes: Some(10),
                tx_bytes: Some(20),
                ..Default::default()
            },
        );
        networks.insert(
            "eth1".to_string(),
            ContainerNetworkStats {
                rx_bytes: Some(5),
                tx_bytes: Some(7),
                ..Default::default()
            },
        );
        let stats = ContainerStatsResponse {
            memory_stats: Some(ContainerMemoryStats {
                usage: Some(1_000),
                limit: Some(2_000),
                stats: Some(HashMap::from([("cache".to_string(), 200)])),
                ..Default::default()
            }),
            networks: Some(networks),
            blkio_stats: Some(ContainerBlkioStats {
                io_service_bytes_recursive: Some(vec![
                    ContainerBlkioStatEntry {
                        op: Some("read".to_string()),
                        value: Some(30),
                        ..Default::default()
                    },
                    ContainerBlkioStatEntry {
                        op: Some("write".to_string()),
                        value: Some(40),
                        ..Default::default()
                    },
                ]),
                ..Default::default()
            }),
            pids_stats: Some(ContainerPidsStats {
                current: Some(3),
                ..Default::default()
            }),
            ..Default::default()
        };
        let event = stats_event(&stats);
        assert_eq!(event.memory_used, 800);
        assert_eq!(event.memory_limit, 2_000);
        assert_eq!(event.network_rx, 15);
        assert_eq!(event.network_tx, 27);
        assert_eq!(event.block_read, 30);
        assert_eq!(event.block_write, 40);
        assert_eq!(event.pids, 3);
    }
}
