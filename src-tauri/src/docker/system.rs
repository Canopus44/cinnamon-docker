//! Estado del daemon y datos del sistema.

use crate::docker::client::{CAN_MANAGE_ENGINE, CAN_START_ENGINE};
use crate::docker::DockerClient;
use crate::error::AppError;
use crate::util::{timed, ACTION_TIMEOUT_SECS};
use bollard::query_parameters::{DataUsageOptions, PruneBuildOptions, PruneContainersOptions};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DaemonStatus {
    pub state: String,
    pub version: Option<String>,
    pub api_version: Option<String>,
    pub os: Option<String>,
    pub arch: Option<String>,
    pub name: Option<String>,
    pub error: Option<AppError>,
    pub can_start_engine: bool,
    /// La plataforma permite arrancar y detener el motor.
    pub can_manage_engine: bool,
}

pub async fn daemon_status(client: &DockerClient) -> DaemonStatus {
    if let Err(error) = client.ping().await {
        return failure_status(error);
    }

    match client.version().await {
        Ok(version) => {
            let name = client.info().await.ok().and_then(|info| info.name);
            DaemonStatus {
                state: "running".to_string(),
                version: version.version,
                api_version: version.api_version,
                os: version.os,
                arch: version.arch,
                name,
                error: None,
                can_start_engine: false,
                can_manage_engine: CAN_MANAGE_ENGINE,
            }
        }
        Err(error) => failure_status(error),
    }
}

/// Convierte un error de conexión en un estado mostrable por la interfaz.
pub fn failure_status(error: AppError) -> DaemonStatus {
    let state = match error.code.as_str() {
        "permissionDenied" => "permissionDenied",
        "daemonUnavailable" | "notFound" => "stopped",
        _ => "error",
    };
    DaemonStatus {
        state: state.to_string(),
        version: None,
        api_version: None,
        os: None,
        arch: None,
        name: None,
        error: Some(error),
        can_start_engine: CAN_START_ENGINE && state != "running",
        can_manage_engine: CAN_MANAGE_ENGINE,
    }
}

pub async fn info(client: &DockerClient) -> Result<serde_json::Value, AppError> {
    let info = client.info().await?;
    crate::util::to_value(&info)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UsageCategoryDto {
    pub total: i64,
    pub reclaimable: i64,
    pub items: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SystemDiskUsageDto {
    pub images: UsageCategoryDto,
    pub containers: UsageCategoryDto,
    pub volumes: UsageCategoryDto,
    pub build_cache: UsageCategoryDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SystemPruneRequest {
    pub containers: bool,
    pub networks: bool,
    pub build_cache: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SystemPruneResultDto {
    pub containers_deleted: Vec<String>,
    pub networks_deleted: Vec<String>,
    pub build_cache_deleted: Vec<String>,
    pub space_reclaimed: i64,
    pub warnings: Vec<String>,
}

fn usage_category(
    total: Option<i64>,
    reclaimable: Option<i64>,
    items: Option<usize>,
) -> UsageCategoryDto {
    UsageCategoryDto {
        total: total.unwrap_or(0),
        reclaimable: reclaimable.unwrap_or(0),
        items: items.unwrap_or(0),
    }
}

pub async fn disk_usage(client: &DockerClient) -> Result<SystemDiskUsageDto, AppError> {
    let response = timed(
        ACTION_TIMEOUT_SECS,
        client.raw().df(None::<DataUsageOptions>),
    )
    .await?;
    let images = response.image_usage.unwrap_or_default();
    let containers = response.container_usage.unwrap_or_default();
    let volumes = response.volume_usage.unwrap_or_default();
    let build_cache = response.build_cache_usage.unwrap_or_default();

    Ok(SystemDiskUsageDto {
        images: usage_category(
            images.total_size,
            images.reclaimable,
            images.items.map(|items| items.len()),
        ),
        containers: usage_category(
            containers.total_size,
            containers.reclaimable,
            containers.items.map(|items| items.len()),
        ),
        volumes: usage_category(
            volumes.total_size,
            volumes.reclaimable,
            volumes.items.map(|items| items.len()),
        ),
        build_cache: usage_category(
            build_cache.total_size,
            build_cache.reclaimable,
            build_cache.items.map(|items| items.len()),
        ),
    })
}

pub fn validate_prune_request(request: &SystemPruneRequest) -> Result<(), AppError> {
    if !request.containers && !request.networks && !request.build_cache {
        return Err(AppError::invalid_input(
            "Selecciona al menos una categoría para limpiar",
        ));
    }
    Ok(())
}

fn error_text(error: &AppError) -> String {
    match error.detail.as_deref() {
        Some(detail) if !detail.is_empty() => format!("{} ({detail})", error.message),
        _ => error.message.clone(),
    }
}

pub async fn prune(
    client: &DockerClient,
    request: SystemPruneRequest,
) -> Result<SystemPruneResultDto, AppError> {
    validate_prune_request(&request)?;

    let mut result = SystemPruneResultDto {
        containers_deleted: Vec::new(),
        networks_deleted: Vec::new(),
        build_cache_deleted: Vec::new(),
        space_reclaimed: 0,
        warnings: Vec::new(),
    };
    let mut requested = 0usize;
    let mut failures: Vec<AppError> = Vec::new();

    if request.containers {
        requested += 1;
        match timed(
            ACTION_TIMEOUT_SECS,
            client
                .raw()
                .prune_containers(None::<PruneContainersOptions>),
        )
        .await
        {
            Ok(response) => {
                result.containers_deleted = response.containers_deleted.unwrap_or_default();
                result.space_reclaimed += response.space_reclaimed.unwrap_or(0);
            }
            Err(error) => {
                result.warnings.push(format!(
                    "No se pudieron limpiar los contenedores: {}",
                    error_text(&error)
                ));
                failures.push(error);
            }
        }
    }

    if request.networks {
        requested += 1;
        match crate::docker::networks::prune(client).await {
            Ok(response) => result.networks_deleted = response.deleted,
            Err(error) => {
                result.warnings.push(format!(
                    "No se pudieron limpiar las redes: {}",
                    error_text(&error)
                ));
                failures.push(error);
            }
        }
    }

    if request.build_cache {
        requested += 1;
        match timed(
            ACTION_TIMEOUT_SECS,
            client.raw().prune_build(None::<PruneBuildOptions>),
        )
        .await
        {
            Ok(response) => {
                result.build_cache_deleted = response.caches_deleted.unwrap_or_default();
                result.space_reclaimed += response.space_reclaimed.unwrap_or(0);
            }
            Err(error) => {
                result.warnings.push(format!(
                    "No se pudo limpiar la caché de build: {}",
                    error_text(&error)
                ));
                failures.push(error);
            }
        }
    }

    if requested > 0 && failures.len() == requested {
        return Err(failures.remove(0));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{
        failure_status, usage_category, validate_prune_request, SystemDiskUsageDto,
        SystemPruneRequest, UsageCategoryDto,
    };
    use crate::error::AppError;

    #[test]
    fn permiso_denegado_es_estado_permission_denied() {
        let status = failure_status(AppError::permission_denied(None));
        assert_eq!(status.state, "permissionDenied");
        assert!(status.error.is_some());
    }

    #[test]
    fn socket_ausente_es_estado_stopped() {
        let status = failure_status(AppError::daemon_unavailable("sin socket", None));
        assert_eq!(status.state, "stopped");
    }

    #[test]
    fn can_manage_engine_solo_en_linux() {
        let status = failure_status(AppError::daemon_unavailable("sin socket", None));
        assert_eq!(status.can_manage_engine, cfg!(target_os = "linux"));
    }

    #[test]
    fn categoria_usa_cero_si_faltan_campos() {
        let category = usage_category(None, None, None);
        assert_eq!(
            category,
            UsageCategoryDto {
                total: 0,
                reclaimable: 0,
                items: 0
            }
        );

        let category = usage_category(Some(1000), Some(250), Some(3));
        assert_eq!(category.total, 1000);
        assert_eq!(category.reclaimable, 250);
        assert_eq!(category.items, 3);
    }

    #[test]
    fn uso_de_disco_serializa_build_cache() {
        let category = UsageCategoryDto {
            total: 10,
            reclaimable: 4,
            items: 1,
        };
        let dto = SystemDiskUsageDto {
            images: category.clone(),
            containers: category.clone(),
            volumes: category.clone(),
            build_cache: category,
        };
        let value = serde_json::to_value(&dto).expect("debe serializar");
        assert!(value.get("buildCache").is_some());
        assert!(value.get("build_cache").is_none());
        assert!(value.pointer("/buildCache/reclaimable").is_some());
    }

    #[test]
    fn prune_rechaza_sin_categorias() {
        let request = SystemPruneRequest {
            containers: false,
            networks: false,
            build_cache: false,
        };
        assert_eq!(
            validate_prune_request(&request).unwrap_err().code,
            "invalidInput"
        );
        let request = SystemPruneRequest {
            containers: false,
            networks: true,
            build_cache: false,
        };
        assert!(validate_prune_request(&request).is_ok());
    }

    #[test]
    fn resultado_prune_serializa_en_camel_case() {
        let result = super::SystemPruneResultDto {
            containers_deleted: vec!["c1".to_string()],
            networks_deleted: Vec::new(),
            build_cache_deleted: Vec::new(),
            space_reclaimed: 123,
            warnings: Vec::new(),
        };
        let value = serde_json::to_value(&result).expect("debe serializar");
        assert!(value.get("containersDeleted").is_some());
        assert!(value.get("buildCacheDeleted").is_some());
        assert!(value.get("spaceReclaimed").is_some());
    }
}
