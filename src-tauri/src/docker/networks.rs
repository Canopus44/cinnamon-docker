//! Redes Docker: listado, inspección, creación, borrado, prune y conexiones.

use crate::docker::DockerClient;
use crate::error::AppError;
use crate::util::{timed, ACTION_TIMEOUT_SECS, LIST_TIMEOUT_SECS};
use bollard::models::{
    Ipam, Network, NetworkConnectRequest, NetworkCreateRequest, NetworkDisconnectRequest,
    NetworkInspect,
};
use bollard::query_parameters::{InspectNetworkOptions, ListNetworksOptions, PruneNetworksOptions};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkDto {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub scope: String,
    pub created: Option<String>,
    pub internal: bool,
    pub attachable: bool,
    pub ingress: bool,
    pub enable_ipv4: Option<bool>,
    pub enable_ipv6: Option<bool>,
    pub subnets: Vec<String>,
    pub gateways: Vec<String>,
    pub labels: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkContainerDto {
    pub id: String,
    pub name: String,
    pub ipv4_address: Option<String>,
    pub ipv6_address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkDetailDto {
    pub network: NetworkDto,
    pub containers: Vec<NetworkContainerDto>,
    pub options: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreateNetworkSpec {
    pub name: String,
    pub driver: Option<String>,
    pub internal: bool,
    pub attachable: bool,
    pub labels: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreatedNetworkDto {
    pub id: String,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkPruneResultDto {
    pub deleted: Vec<String>,
}

fn required(value: &str, label: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::invalid_input(format!(
            "{label} no puede estar vacío"
        )));
    }
    Ok(trimmed.to_string())
}

fn ipam_lists(ipam: Option<&Ipam>) -> (Vec<String>, Vec<String>) {
    let Some(configs) = ipam.and_then(|ipam| ipam.config.as_ref()) else {
        return (Vec::new(), Vec::new());
    };
    let subnets = configs
        .iter()
        .filter_map(|config| config.subnet.clone())
        .filter(|value| !value.is_empty())
        .collect();
    let gateways = configs
        .iter()
        .filter_map(|config| config.gateway.clone())
        .filter(|value| !value.is_empty())
        .collect();
    (subnets, gateways)
}

pub fn network_dto(network: &Network) -> NetworkDto {
    let (subnets, gateways) = ipam_lists(network.ipam.as_ref());
    NetworkDto {
        id: network.id.clone().unwrap_or_default(),
        name: network.name.clone().unwrap_or_default(),
        driver: network.driver.clone().unwrap_or_default(),
        scope: network.scope.clone().unwrap_or_default(),
        created: network.created.clone(),
        internal: network.internal.unwrap_or(false),
        attachable: network.attachable.unwrap_or(false),
        ingress: network.ingress.unwrap_or(false),
        enable_ipv4: network.enable_ipv4,
        enable_ipv6: network.enable_ipv6,
        subnets,
        gateways,
        labels: network.labels.clone().unwrap_or_default(),
    }
}

fn inspect_network_dto(network: &NetworkInspect) -> NetworkDto {
    let (subnets, gateways) = ipam_lists(network.ipam.as_ref());
    NetworkDto {
        id: network.id.clone().unwrap_or_default(),
        name: network.name.clone().unwrap_or_default(),
        driver: network.driver.clone().unwrap_or_default(),
        scope: network.scope.clone().unwrap_or_default(),
        created: network.created.clone(),
        internal: network.internal.unwrap_or(false),
        attachable: network.attachable.unwrap_or(false),
        ingress: network.ingress.unwrap_or(false),
        enable_ipv4: network.enable_ipv4,
        enable_ipv6: network.enable_ipv6,
        subnets,
        gateways,
        labels: network.labels.clone().unwrap_or_default(),
    }
}

pub fn network_detail_dto(network: &NetworkInspect) -> NetworkDetailDto {
    let mut containers: Vec<NetworkContainerDto> = network
        .containers
        .clone()
        .unwrap_or_default()
        .into_iter()
        .map(|(id, endpoint)| NetworkContainerDto {
            id,
            name: endpoint.name.unwrap_or_default(),
            ipv4_address: endpoint.ipv4_address,
            ipv6_address: endpoint.ipv6_address,
        })
        .collect();
    containers.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    NetworkDetailDto {
        network: inspect_network_dto(network),
        containers,
        options: network.options.clone().unwrap_or_default(),
    }
}

pub async fn list(client: &DockerClient) -> Result<Vec<NetworkDto>, AppError> {
    let networks = timed(
        LIST_TIMEOUT_SECS,
        client.raw().list_networks(None::<ListNetworksOptions>),
    )
    .await?;
    Ok(networks.iter().map(network_dto).collect())
}

pub async fn inspect(client: &DockerClient, name: &str) -> Result<NetworkDetailDto, AppError> {
    let name = required(name, "El nombre de la red")?;
    let network = timed(
        LIST_TIMEOUT_SECS,
        client
            .raw()
            .inspect_network(&name, None::<InspectNetworkOptions>),
    )
    .await?;
    Ok(network_detail_dto(&network))
}

pub async fn create(
    client: &DockerClient,
    spec: CreateNetworkSpec,
) -> Result<CreatedNetworkDto, AppError> {
    let name = required(&spec.name, "El nombre de la red")?;
    let driver = spec
        .driver
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "bridge".to_string());
    let request = NetworkCreateRequest {
        name,
        driver: Some(driver),
        internal: Some(spec.internal),
        attachable: Some(spec.attachable),
        labels: (!spec.labels.is_empty()).then_some(spec.labels),
        ..Default::default()
    };
    let response = timed(ACTION_TIMEOUT_SECS, client.raw().create_network(request)).await?;
    let warning = response.warning.trim().to_string();
    Ok(CreatedNetworkDto {
        id: response.id,
        warning: (!warning.is_empty()).then_some(response.warning),
    })
}

pub async fn remove(client: &DockerClient, name: &str) -> Result<(), AppError> {
    let name = required(name, "El nombre de la red")?;
    timed(ACTION_TIMEOUT_SECS, client.raw().remove_network(&name)).await
}

pub async fn prune(client: &DockerClient) -> Result<NetworkPruneResultDto, AppError> {
    let response = timed(
        ACTION_TIMEOUT_SECS,
        client.raw().prune_networks(None::<PruneNetworksOptions>),
    )
    .await?;
    Ok(NetworkPruneResultDto {
        deleted: response.networks_deleted.unwrap_or_default(),
    })
}

pub async fn connect(client: &DockerClient, name: &str, container: &str) -> Result<(), AppError> {
    let name = required(name, "El nombre de la red")?;
    let container = required(container, "El contenedor")?;
    let request = NetworkConnectRequest {
        container,
        endpoint_config: None,
    };
    timed(
        ACTION_TIMEOUT_SECS,
        client.raw().connect_network(&name, request),
    )
    .await
}

pub async fn disconnect(
    client: &DockerClient,
    name: &str,
    container: &str,
    force: bool,
) -> Result<(), AppError> {
    let name = required(name, "El nombre de la red")?;
    let container = required(container, "El contenedor")?;
    let request = NetworkDisconnectRequest {
        container,
        force: Some(force),
    };
    timed(
        ACTION_TIMEOUT_SECS,
        client.raw().disconnect_network(&name, request),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use bollard::models::{EndpointResource, IpamConfig};

    #[test]
    fn red_serializa_en_camel_case() {
        let dto = NetworkDto {
            id: "abc".to_string(),
            name: "bridge".to_string(),
            driver: "bridge".to_string(),
            scope: "local".to_string(),
            created: Some("2026-01-01T00:00:00Z".to_string()),
            internal: false,
            attachable: false,
            ingress: false,
            enable_ipv4: Some(true),
            enable_ipv6: Some(false),
            subnets: vec!["172.17.0.0/16".to_string()],
            gateways: vec!["172.17.0.1".to_string()],
            labels: HashMap::new(),
        };
        let value = serde_json::to_value(&dto).expect("debe serializar");
        assert!(value.get("enableIpv4").is_some());
        assert!(value.get("enableIpv6").is_some());
        assert!(value.get("id").is_some());
    }

    #[test]
    fn detalle_serializa_en_camel_case() {
        let dto = NetworkDetailDto {
            network: NetworkDto {
                id: "abc".to_string(),
                name: "bridge".to_string(),
                driver: "bridge".to_string(),
                scope: "local".to_string(),
                created: None,
                internal: false,
                attachable: false,
                ingress: false,
                enable_ipv4: None,
                enable_ipv6: None,
                subnets: Vec::new(),
                gateways: Vec::new(),
                labels: HashMap::new(),
            },
            containers: vec![NetworkContainerDto {
                id: "c1".to_string(),
                name: "api".to_string(),
                ipv4_address: Some("172.17.0.2/16".to_string()),
                ipv6_address: None,
            }],
            options: HashMap::new(),
        };
        let value = serde_json::to_value(&dto).expect("debe serializar");
        assert!(value.get("network").is_some());
        assert!(value.pointer("/containers/0/ipv4Address").is_some());
    }

    #[test]
    fn validacion_rechaza_vacios_y_recorta() {
        assert_eq!(required("  red  ", "Red").unwrap(), "red");
        assert_eq!(required("   ", "Red").unwrap_err().code, "invalidInput");
        assert_eq!(required("", "Contenedor").unwrap_err().code, "invalidInput");
    }

    #[test]
    fn mapea_red_con_ipam_y_labels() {
        let network = Network {
            id: Some("n1".to_string()),
            name: Some("red".to_string()),
            driver: Some("bridge".to_string()),
            scope: Some("local".to_string()),
            created: Some("2026-01-01T00:00:00Z".to_string()),
            internal: Some(true),
            attachable: Some(false),
            ingress: Some(false),
            enable_ipv4: Some(true),
            enable_ipv6: Some(false),
            ipam: Some(Ipam {
                config: Some(vec![IpamConfig {
                    subnet: Some("172.20.0.0/16".to_string()),
                    gateway: Some("172.20.0.1".to_string()),
                    ..Default::default()
                }]),
                ..Default::default()
            }),
            labels: Some(HashMap::from([("app".to_string(), "demo".to_string())])),
            ..Default::default()
        };
        let dto = network_dto(&network);
        assert_eq!(dto.id, "n1");
        assert_eq!(dto.subnets, vec!["172.20.0.0/16".to_string()]);
        assert_eq!(dto.gateways, vec!["172.20.0.1".to_string()]);
        assert!(dto.internal);
        assert_eq!(dto.labels.get("app").map(String::as_str), Some("demo"));
    }

    #[test]
    fn mapea_contenedores_conectados() {
        let inspect = NetworkInspect {
            id: Some("n1".to_string()),
            name: Some("red".to_string()),
            containers: Some(HashMap::from([(
                "c1".to_string(),
                EndpointResource {
                    name: Some("api".to_string()),
                    ipv4_address: Some("172.20.0.2/16".to_string()),
                    ipv6_address: None,
                    ..Default::default()
                },
            )])),
            ..Default::default()
        };
        let dto = network_detail_dto(&inspect);
        assert_eq!(dto.containers.len(), 1);
        assert_eq!(dto.containers[0].id, "c1");
        assert_eq!(dto.containers[0].name, "api");
        assert_eq!(
            dto.containers[0].ipv4_address.as_deref(),
            Some("172.20.0.2/16")
        );
    }
}
