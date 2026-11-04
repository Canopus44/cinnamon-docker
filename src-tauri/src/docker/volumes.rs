//! Volúmenes: listado, creación, borrado y uso por contenedores.

use crate::docker::{DockerClient, PruneResultDto};
use crate::error::AppError;
use crate::util::{timed, ACTION_TIMEOUT_SECS, LIST_TIMEOUT_SECS};
use bollard::models::{MountPoint, VolumeCreateRequest};
use bollard::query_parameters::{
    DataUsageOptions, ListVolumesOptions, PruneVolumesOptions, RemoveVolumeOptions,
};
use futures_util::stream::iter;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const USAGE_CONCURRENCY: usize = 8;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VolumeDto {
    pub name: String,
    pub driver: String,
    pub mountpoint: String,
    pub created_at: Option<String>,
    pub scope: Option<String>,
    pub labels: HashMap<String, String>,
    pub size: Option<i64>,
    pub ref_count: Option<i64>,
}

pub async fn list(client: &DockerClient) -> Result<Vec<VolumeDto>, AppError> {
    let response = timed(
        LIST_TIMEOUT_SECS,
        client.raw().list_volumes(None::<ListVolumesOptions>),
    )
    .await?;
    // El endpoint de listado no trae uso; /system/df lo añade cuando el daemon lo soporta.
    let usage = usage_map(client).await.unwrap_or_default();

    Ok(response
        .volumes
        .unwrap_or_default()
        .into_iter()
        .map(|volume| {
            let (size, ref_count) = usage.get(&volume.name).copied().unwrap_or((None, None));
            VolumeDto {
                name: volume.name,
                driver: volume.driver,
                mountpoint: volume.mountpoint,
                created_at: volume.created_at,
                scope: volume.scope.map(|scope| scope.to_string()),
                labels: volume.labels,
                size,
                ref_count,
            }
        })
        .collect())
}

pub async fn inspect(client: &DockerClient, name: &str) -> Result<serde_json::Value, AppError> {
    let volume = timed(LIST_TIMEOUT_SECS, client.raw().inspect_volume(name)).await?;
    crate::util::to_value(&volume)
}

pub async fn create(
    client: &DockerClient,
    name: Option<String>,
    driver: Option<String>,
    labels: HashMap<String, String>,
) -> Result<VolumeDto, AppError> {
    let name = name
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let driver = driver
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "local".to_string());
    let request = VolumeCreateRequest {
        name,
        driver: Some(driver),
        driver_opts: None,
        labels: (!labels.is_empty()).then_some(labels),
        cluster_volume_spec: None,
    };

    let volume = timed(ACTION_TIMEOUT_SECS, client.raw().create_volume(request)).await?;

    Ok(VolumeDto {
        name: volume.name,
        driver: volume.driver,
        mountpoint: volume.mountpoint,
        created_at: volume.created_at,
        scope: volume.scope.map(|scope| scope.to_string()),
        labels: volume.labels,
        size: volume.usage_data.as_ref().map(|data| data.size),
        ref_count: volume.usage_data.as_ref().map(|data| data.ref_count),
    })
}

pub async fn remove(client: &DockerClient, name: &str, force: bool) -> Result<(), AppError> {
    let options = RemoveVolumeOptions { force };
    timed(
        ACTION_TIMEOUT_SECS,
        client.raw().remove_volume(name, Some(options)),
    )
    .await
}

pub async fn prune(client: &DockerClient) -> Result<PruneResultDto, AppError> {
    let options = PruneVolumesOptions { filters: None };
    let response = timed(
        ACTION_TIMEOUT_SECS,
        client.raw().prune_volumes(Some(options)),
    )
    .await?;
    Ok(PruneResultDto {
        deleted: response.volumes_deleted.unwrap_or_default(),
        space_reclaimed: response.space_reclaimed.unwrap_or(0),
    })
}

/// Nombres de los contenedores que montan el volumen indicado.
pub async fn usage(client: &DockerClient, name: &str) -> Result<Vec<String>, AppError> {
    let containers = crate::docker::containers::list(client).await?;
    let client = client.clone();
    let results = iter(containers.into_iter().map(|container| {
        let client = client.clone();
        async move {
            let mounts = inspect_mounts(&client, &container.id).await;
            (container.name, mounts)
        }
    }))
    .buffer_unordered(USAGE_CONCURRENCY)
    .collect::<Vec<_>>()
    .await;

    let mut names = Vec::new();
    for (container_name, mounts) in results {
        let uses_volume = mounts.iter().flatten().any(|mount| {
            mount.typ.as_deref() == Some("volume") && mount.name.as_deref() == Some(name)
        });
        if uses_volume {
            names.push(container_name);
        }
    }
    Ok(names)
}

async fn inspect_mounts(client: &DockerClient, id: &str) -> Option<Vec<MountPoint>> {
    match timed(LIST_TIMEOUT_SECS, client.raw().inspect_container(id, None)).await {
        Ok(container) => container.mounts,
        Err(_) => None,
    }
}

/// Tamaño y referencias por volumen desde `/system/df`.
async fn usage_map(
    client: &DockerClient,
) -> Result<HashMap<String, (Option<i64>, Option<i64>)>, AppError> {
    let response = timed(LIST_TIMEOUT_SECS, client.raw().df(None::<DataUsageOptions>)).await?;

    let mut usage = HashMap::new();
    for item in response
        .volume_usage
        .and_then(|usage| usage.items)
        .unwrap_or_default()
    {
        let Some(name) = item.get("Name").and_then(|value| value.as_str()) else {
            continue;
        };
        let data = item.get("UsageData");
        let size = data
            .and_then(|value| value.get("Size"))
            .and_then(|value| value.as_i64());
        let ref_count = data
            .and_then(|value| value.get("RefCount"))
            .and_then(|value| value.as_i64());
        usage.insert(name.to_string(), (size, ref_count));
    }
    Ok(usage)
}

#[cfg(test)]
mod tests {
    use super::VolumeDto;
    use std::collections::HashMap;

    #[test]
    fn volumen_serializa_en_camel_case() {
        let dto = VolumeDto {
            name: "datos".to_string(),
            driver: "local".to_string(),
            mountpoint: "/var/lib/docker/volumes/datos/_data".to_string(),
            created_at: None,
            scope: Some("local".to_string()),
            labels: HashMap::new(),
            size: Some(10),
            ref_count: Some(2),
        };
        let value = serde_json::to_value(dto).expect("el DTO debe serializar");
        assert!(value.get("createdAt").is_some());
        assert!(value.get("refCount").is_some());
    }
}
