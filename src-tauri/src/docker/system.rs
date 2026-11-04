//! Estado del daemon y datos del sistema.

use crate::docker::client::{CAN_MANAGE_ENGINE, CAN_START_ENGINE};
use crate::docker::DockerClient;
use crate::error::AppError;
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

#[cfg(test)]
mod tests {
    use super::failure_status;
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
}
