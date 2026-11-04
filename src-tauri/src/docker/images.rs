//! Imágenes: listado, historial, borrado y purga.

use crate::docker::DockerClient;
use crate::docker::PruneResultDto;
use crate::error::AppError;
use crate::util::{timed, ACTION_TIMEOUT_SECS, LIST_TIMEOUT_SECS};
use bollard::query_parameters::{ListImagesOptionsBuilder, PruneImagesOptions, RemoveImageOptions};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImageDto {
    pub id: String,
    pub tags: Vec<String>,
    pub digests: Vec<String>,
    pub created: i64,
    pub size: i64,
    pub shared_size: i64,
    pub containers: i64,
    pub dangling: bool,
    pub used_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImageHistoryDto {
    pub id: String,
    pub created: i64,
    pub created_by: String,
    pub size: i64,
    pub comment: String,
    pub tags: Vec<String>,
}

pub async fn list(client: &DockerClient) -> Result<Vec<ImageDto>, AppError> {
    let options = ListImagesOptionsBuilder::default().all(true).build();
    let summaries = timed(LIST_TIMEOUT_SECS, client.raw().list_images(Some(options))).await?;
    let containers = crate::docker::containers::list(client).await?;

    Ok(summaries
        .iter()
        .map(|image| {
            let used_by: Vec<String> = containers
                .iter()
                .filter(|container| container.image_id == image.id)
                .map(|container| container.name.clone())
                .collect();
            ImageDto {
                id: image.id.clone(),
                tags: image.repo_tags.clone(),
                digests: image.repo_digests.clone(),
                created: image.created,
                size: image.size,
                shared_size: image.shared_size,
                containers: if image.containers >= 0 {
                    image.containers
                } else {
                    used_by.len() as i64
                },
                dangling: is_dangling(&image.repo_tags),
                used_by,
            }
        })
        .collect())
}

pub async fn inspect(client: &DockerClient, id: &str) -> Result<serde_json::Value, AppError> {
    let image = timed(LIST_TIMEOUT_SECS, client.raw().inspect_image(id)).await?;
    crate::util::to_value(&image)
}

pub async fn history(client: &DockerClient, id: &str) -> Result<Vec<ImageHistoryDto>, AppError> {
    let items = timed(LIST_TIMEOUT_SECS, client.raw().image_history(id)).await?;
    Ok(items
        .into_iter()
        .map(|item| ImageHistoryDto {
            id: item.id,
            created: item.created,
            created_by: item.created_by,
            size: item.size,
            comment: item.comment,
            tags: item.tags,
        })
        .collect())
}

pub async fn remove(client: &DockerClient, id: &str, force: bool) -> Result<(), AppError> {
    let options = RemoveImageOptions {
        force,
        noprune: false,
        platforms: None,
    };
    timed(
        ACTION_TIMEOUT_SECS,
        client.raw().remove_image(id, Some(options), None),
    )
    .await?;
    Ok(())
}

pub async fn prune(client: &DockerClient, all: bool) -> Result<PruneResultDto, AppError> {
    if all {
        prune_unused(client).await
    } else {
        prune_dangling(client).await
    }
}

async fn prune_dangling(client: &DockerClient) -> Result<PruneResultDto, AppError> {
    let mut filters = std::collections::HashMap::new();
    filters.insert("dangling".to_string(), vec!["true".to_string()]);
    let options = PruneImagesOptions {
        filters: Some(filters),
    };
    let response = timed(
        ACTION_TIMEOUT_SECS,
        client.raw().prune_images(Some(options)),
    )
    .await?;
    let deleted = response
        .images_deleted
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| item.deleted)
        .collect();
    Ok(PruneResultDto {
        deleted,
        space_reclaimed: response.space_reclaimed.unwrap_or(0),
    })
}

async fn prune_unused(client: &DockerClient) -> Result<PruneResultDto, AppError> {
    let options = ListImagesOptionsBuilder::default().all(true).build();
    let summaries = timed(LIST_TIMEOUT_SECS, client.raw().list_images(Some(options))).await?;

    let mut deleted = Vec::new();
    let mut space_reclaimed = 0;
    for image in summaries.iter().filter(|image| image.containers == 0) {
        if remove(client, &image.id, false).await.is_ok() {
            deleted.push(image.id.clone());
            space_reclaimed += image.size.max(0);
        }
    }
    Ok(PruneResultDto {
        deleted,
        space_reclaimed,
    })
}

pub async fn usage(client: &DockerClient, id: &str) -> Result<Vec<String>, AppError> {
    let containers = crate::docker::containers::list(client).await?;
    Ok(containers
        .into_iter()
        .filter(|container| container.image_id == id)
        .map(|container| container.name)
        .collect())
}

fn is_dangling(tags: &[String]) -> bool {
    tags.is_empty() || tags.iter().all(|tag| tag == "<none>:<none>")
}

#[cfg(test)]
mod tests {
    use super::is_dangling;

    #[test]
    fn imagen_sin_tags_es_dangling() {
        assert!(is_dangling(&[]));
    }

    #[test]
    fn imagen_con_none_es_dangling() {
        assert!(is_dangling(&["<none>:<none>".to_string()]));
    }

    #[test]
    fn imagen_con_tag_no_es_dangling() {
        assert!(!is_dangling(&["cinnamon:latest".to_string()]));
    }
}
