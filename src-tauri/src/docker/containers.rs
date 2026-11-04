//! Contenedores: listado, acciones, lotes y creación.

use crate::docker::DockerClient;
use crate::error::AppError;
use crate::util::{short_id, timed, ACTION_TIMEOUT_SECS, LIST_TIMEOUT_SECS};
use bollard::models::{ContainerCreateBody, ContainerSummary, HostConfig, PortBinding, PortMap};
use bollard::query_parameters::{
    CreateContainerOptionsBuilder, ListContainersOptionsBuilder, RemoveContainerOptions,
    StopContainerOptions,
};
use futures_util::stream::iter;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};

pub const STOP_TIMEOUT_SECS: i32 = 10;
const BULK_CONCURRENCY: usize = 4;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PortDto {
    pub private_port: u16,
    pub public_port: Option<u16>,
    pub ip: Option<String>,
    pub protocol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContainerDto {
    pub id: String,
    pub name: String,
    pub image: String,
    pub image_id: String,
    pub state: String,
    pub status: String,
    pub health: String,
    pub created: i64,
    pub ports: Vec<PortDto>,
    pub compose_project: Option<String>,
    pub compose_service: Option<String>,
    pub restart_policy: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BulkFailure {
    pub id: String,
    pub error: AppError,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BulkResult {
    pub succeeded: Vec<String>,
    pub failed: Vec<BulkFailure>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PortSpec {
    pub host: u16,
    pub container: u16,
    pub protocol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VolumeSpec {
    pub source: String,
    pub target: String,
    pub read_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreateContainerSpec {
    pub image: String,
    pub name: Option<String>,
    pub ports: Vec<PortSpec>,
    pub env: Vec<String>,
    pub volumes: Vec<VolumeSpec>,
    pub command: Option<String>,
    pub auto_start: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreatedContainerDto {
    pub id: String,
    pub warnings: Vec<String>,
}

pub async fn list(client: &DockerClient) -> Result<Vec<ContainerDto>, AppError> {
    let options = ListContainersOptionsBuilder::default().all(true).build();
    let summaries = timed(
        LIST_TIMEOUT_SECS,
        client.raw().list_containers(Some(options)),
    )
    .await?;
    Ok(summaries.iter().map(container_dto).collect())
}

pub async fn inspect(client: &DockerClient, id: &str) -> Result<serde_json::Value, AppError> {
    let container = timed(LIST_TIMEOUT_SECS, client.raw().inspect_container(id, None)).await?;
    crate::util::to_value(&container)
}

pub async fn start(client: &DockerClient, id: &str) -> Result<(), AppError> {
    timed(ACTION_TIMEOUT_SECS, client.raw().start_container(id, None)).await
}

pub async fn stop(client: &DockerClient, id: &str) -> Result<(), AppError> {
    let options = StopContainerOptions {
        signal: None,
        t: Some(STOP_TIMEOUT_SECS),
    };
    timed(
        ACTION_TIMEOUT_SECS,
        client.raw().stop_container(id, Some(options)),
    )
    .await
}

pub async fn restart(client: &DockerClient, id: &str) -> Result<(), AppError> {
    timed(
        ACTION_TIMEOUT_SECS,
        client.raw().restart_container(id, None),
    )
    .await
}

pub async fn pause(client: &DockerClient, id: &str) -> Result<(), AppError> {
    timed(ACTION_TIMEOUT_SECS, client.raw().pause_container(id)).await
}

pub async fn unpause(client: &DockerClient, id: &str) -> Result<(), AppError> {
    timed(ACTION_TIMEOUT_SECS, client.raw().unpause_container(id)).await
}

pub async fn remove(client: &DockerClient, id: &str, remove_volumes: bool) -> Result<(), AppError> {
    let options = RemoveContainerOptions {
        v: remove_volumes,
        force: false,
        link: false,
    };
    timed(
        ACTION_TIMEOUT_SECS,
        client.raw().remove_container(id, Some(options)),
    )
    .await
}

async fn apply(client: &DockerClient, id: &str, action: &str) -> Result<(), AppError> {
    match action {
        "start" => start(client, id).await,
        "stop" => stop(client, id).await,
        "restart" => restart(client, id).await,
        "pause" => pause(client, id).await,
        "unpause" => unpause(client, id).await,
        other => Err(AppError::invalid_input(format!(
            "Acción no válida: {other}"
        ))),
    }
}

pub async fn bulk_action(
    client: &DockerClient,
    ids: Vec<String>,
    action: &str,
) -> Result<BulkResult, AppError> {
    if !matches!(action, "start" | "stop" | "restart" | "pause" | "unpause") {
        return Err(AppError::invalid_input(format!(
            "Acción no válida: {action}"
        )));
    }
    let action = action.to_string();
    bulk(client, ids, move |client, id| {
        let action = action.clone();
        async move { apply(&client, &id, &action).await }
    })
    .await
}

pub async fn bulk_remove(
    client: &DockerClient,
    ids: Vec<String>,
    remove_volumes: bool,
) -> Result<BulkResult, AppError> {
    bulk(client, ids, move |client, id| async move {
        remove(&client, &id, remove_volumes).await
    })
    .await
}

async fn bulk<F, Fut>(
    client: &DockerClient,
    ids: Vec<String>,
    operation: F,
) -> Result<BulkResult, AppError>
where
    F: Fn(DockerClient, String) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<(), AppError>> + Send,
{
    let client = client.clone();
    let results = iter(ids.into_iter().map(|id| {
        let client = client.clone();
        let id_for_call = id.clone();
        let future = operation(client, id_for_call);
        async move { (id, future.await) }
    }))
    .buffer_unordered(BULK_CONCURRENCY)
    .collect::<Vec<_>>()
    .await;

    let mut succeeded = Vec::new();
    let mut failed = Vec::new();
    for (id, result) in results {
        match result {
            Ok(()) => succeeded.push(id),
            Err(error) => failed.push(BulkFailure { id, error }),
        }
    }
    Ok(BulkResult { succeeded, failed })
}

pub async fn create(
    client: &DockerClient,
    spec: CreateContainerSpec,
) -> Result<CreatedContainerDto, AppError> {
    let image = spec.image.trim();
    if image.is_empty() {
        return Err(AppError::invalid_input("La imagen no puede estar vacía"));
    }

    let name = spec
        .name
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    let (exposed_ports, port_bindings) = port_configuration(&spec.ports);
    let command = match spec.command.as_deref() {
        Some(raw) if !raw.trim().is_empty() => parse_command(raw)?,
        _ => None,
    };
    let binds: Vec<String> = spec
        .volumes
        .iter()
        .map(|volume| {
            if volume.read_only {
                format!("{}:{}:ro", volume.source, volume.target)
            } else {
                format!("{}:{}", volume.source, volume.target)
            }
        })
        .collect();

    let host_config = HostConfig {
        port_bindings: (!port_bindings.is_empty()).then_some(port_bindings),
        binds: (!binds.is_empty()).then_some(binds),
        ..Default::default()
    };

    let body = ContainerCreateBody {
        image: Some(image.to_string()),
        cmd: command,
        env: (!spec.env.is_empty()).then_some(spec.env),
        exposed_ports: (!exposed_ports.is_empty()).then_some(exposed_ports),
        host_config: Some(host_config),
        ..Default::default()
    };

    let mut options = CreateContainerOptionsBuilder::default();
    if let Some(name) = name.as_deref() {
        options = options.name(name);
    }
    let options = options.build();

    let response = timed(
        ACTION_TIMEOUT_SECS,
        client.raw().create_container(Some(options), body),
    )
    .await?;

    if spec.auto_start {
        start(client, &response.id).await?;
    }

    Ok(CreatedContainerDto {
        id: response.id,
        warnings: response.warnings,
    })
}

fn port_configuration(ports: &[PortSpec]) -> (Vec<String>, PortMap) {
    let mut exposed = Vec::new();
    let mut bindings = PortMap::new();
    for port in ports {
        let protocol = if port.protocol.trim().is_empty() {
            "tcp"
        } else {
            port.protocol.trim()
        };
        let key = format!("{}/{}", port.container, protocol);
        exposed.push(key.clone());
        bindings
            .entry(key)
            .or_insert_with(|| Some(Vec::new()))
            .get_or_insert_with(Vec::new)
            .push(PortBinding {
                host_ip: None,
                host_port: Some(port.host.to_string()),
            });
    }
    (exposed, bindings)
}

fn parse_command(raw: &str) -> Result<Option<Vec<String>>, AppError> {
    let parts = shell_words::split(raw).map_err(|error| {
        AppError::invalid_input(format!("El comando no se pudo interpretar: {error}"))
    })?;
    Ok((!parts.is_empty()).then_some(parts))
}

fn container_dto(summary: &ContainerSummary) -> ContainerDto {
    let id = summary.id.clone().unwrap_or_default();
    let status = summary.status.clone().unwrap_or_default();
    let labels = summary.labels.clone().unwrap_or_default();
    ContainerDto {
        name: container_name(summary.names.as_deref(), &id),
        id: id.clone(),
        image: summary.image.clone().unwrap_or_default(),
        image_id: summary.image_id.clone().unwrap_or_default(),
        state: summary
            .state
            .map(|state| state.to_string())
            .unwrap_or_default(),
        status: status.clone(),
        health: health_from_status(&status),
        created: summary.created.unwrap_or(0),
        ports: summary
            .ports
            .clone()
            .unwrap_or_default()
            .into_iter()
            .map(|port| PortDto {
                private_port: port.private_port,
                public_port: port.public_port,
                ip: port.ip,
                protocol: port.typ.map(|kind| kind.to_string()).unwrap_or_default(),
            })
            .collect(),
        compose_project: labels.get("com.docker.compose.project").cloned(),
        compose_service: labels.get("com.docker.compose.service").cloned(),
        restart_policy: None,
    }
}

fn container_name(names: Option<&[String]>, id: &str) -> String {
    names
        .and_then(|names| names.first())
        .map(|name| name.trim_start_matches('/').to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| short_id(id))
}

fn health_from_status(status: &str) -> String {
    if status.contains("(healthy)") {
        "healthy".to_string()
    } else if status.contains("(unhealthy)") {
        "unhealthy".to_string()
    } else if status.contains("(health: starting)") {
        "starting".to_string()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombre_sin_barra_inicial() {
        let names = vec!["/cinnamon_api".to_string()];
        assert_eq!(
            container_name(Some(&names), "abcdef0123456789"),
            "cinnamon_api"
        );
    }

    #[test]
    fn nombre_cae_al_id_corto_si_no_hay_nombres() {
        assert_eq!(container_name(None, "abcdef0123456789"), "abcdef012345");
        assert_eq!(
            container_name(Some(&[]), "abcdef0123456789"),
            "abcdef012345"
        );
    }

    #[test]
    fn health_desde_status() {
        assert_eq!(health_from_status("Up 5 seconds (healthy)"), "healthy");
        assert_eq!(health_from_status("Up 5 seconds (unhealthy)"), "unhealthy");
        assert_eq!(
            health_from_status("Up 5 seconds (health: starting)"),
            "starting"
        );
        assert_eq!(health_from_status("Exited (0)"), "");
    }

    #[test]
    fn comando_con_comillas() {
        let parsed =
            parse_command("sh -c \"echo hola mundo\"").expect("el comando de prueba debe parsear");
        assert_eq!(
            parsed,
            Some(vec![
                "sh".to_string(),
                "-c".to_string(),
                "echo hola mundo".to_string()
            ])
        );
    }

    #[test]
    fn comando_invalido_es_invalid_input() {
        let error = parse_command("sh -c \"sin cerrar").expect_err("debe fallar");
        assert_eq!(error.code, "invalidInput");
    }

    #[test]
    fn puertos_generan_exposed_y_bindings() {
        let (exposed, bindings) = port_configuration(&[PortSpec {
            host: 8080,
            container: 80,
            protocol: "tcp".to_string(),
        }]);
        assert_eq!(exposed, vec!["80/tcp".to_string()]);
        let binding = bindings
            .get("80/tcp")
            .and_then(|value| value.as_ref())
            .and_then(|value| value.first())
            .expect("debe existir el binding");
        assert_eq!(binding.host_port.as_deref(), Some("8080"));
    }
}
