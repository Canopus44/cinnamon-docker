//! Conexión con el daemon de Docker.

use crate::error::AppError;
use crate::util::{timed, LIST_TIMEOUT_SECS};
use bollard::models::{SystemInfo, SystemVersion};
use bollard::Docker;
use std::sync::Arc;
use std::time::Duration;

const PING_TIMEOUT_SECS: u64 = 3;

/// Cliente clonable sobre una conexión de bollard.
#[derive(Clone)]
pub struct DockerClient {
    inner: Arc<Docker>,
}

impl DockerClient {
    /// Crea la conexión según `DOCKER_HOST` o los valores locales por defecto.
    pub fn connect() -> Result<Self, AppError> {
        if host_requires_tls() {
            return Err(AppError::daemon_unavailable(
                "La conexión TLS con Docker no está soportada",
                Some(
                    "Este binario habla por socket local o TCP sin cifrar; quita DOCKER_TLS_VERIFY, DOCKER_CERT_PATH y el esquema https de DOCKER_HOST"
                        .to_string(),
                ),
            ));
        }

        let has_host = std::env::var_os("DOCKER_HOST").is_some();

        preflight_socket()?;

        let docker = if has_host {
            Docker::connect_with_defaults()
        } else {
            Docker::connect_with_local_defaults()
        };

        let docker = docker.map_err(|error| {
            if tls_requested() {
                AppError::daemon_unavailable(
                    "La conexión TLS con Docker no está soportada",
                    Some(format!(
                        "{} Quita DOCKER_TLS_VERIFY y DOCKER_CERT_PATH para usar el socket local",
                        error
                    )),
                )
            } else {
                AppError::daemon_unavailable(
                    "No se pudo preparar la conexión con el daemon de Docker",
                    Some(error.to_string()),
                )
            }
        })?;

        Ok(Self {
            inner: Arc::new(docker),
        })
    }

    pub fn raw(&self) -> &Docker {
        &self.inner
    }

    /// Comprueba que el daemon responde. El timeout es de 3 segundos.
    pub async fn ping(&self) -> Result<(), AppError> {
        match tokio::time::timeout(Duration::from_secs(PING_TIMEOUT_SECS), self.inner.ping()).await
        {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(error)) => Err(AppError::from(error)),
            Err(_) => Err(AppError::timeout(PING_TIMEOUT_SECS)),
        }
    }

    pub async fn version(&self) -> Result<SystemVersion, AppError> {
        timed(LIST_TIMEOUT_SECS, self.inner.version()).await
    }

    pub async fn info(&self) -> Result<SystemInfo, AppError> {
        timed(LIST_TIMEOUT_SECS, self.inner.info()).await
    }
}

/// bollard sin la feature `ssl` solo habla por socket o TCP sin cifrar.
fn tls_requested() -> bool {
    std::env::var_os("DOCKER_TLS_VERIFY").is_some()
        || std::env::var_os("DOCKER_CERT_PATH").is_some()
}

/// Evita degradar a texto plano una conexión configurada como TLS.
fn host_requires_tls() -> bool {
    let host = std::env::var("DOCKER_HOST").unwrap_or_default();
    host.starts_with("https://") || (host.starts_with("tcp://") && tls_requested())
}

/// El preflight distingue EACCES del error genérico de hyper.
#[cfg(unix)]
fn preflight_socket() -> Result<(), AppError> {
    let path = match std::env::var("DOCKER_HOST") {
        Ok(host) => match host.strip_prefix("unix://") {
            Some(path) => std::path::PathBuf::from(path),
            None => return Ok(()),
        },
        Err(_) => std::path::PathBuf::from("/var/run/docker.sock"),
    };

    if !path.exists() {
        return Ok(());
    }

    match std::os::unix::net::UnixStream::connect(&path) {
        Ok(stream) => {
            drop(stream);
            Ok(())
        }
        Err(error) => match error.kind() {
            std::io::ErrorKind::PermissionDenied => Err(AppError::permission_denied(Some(
                format!("No se pudo abrir {}: {error}", path.display()),
            ))),
            std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound => {
                Err(AppError::daemon_unavailable(
                    "El daemon de Docker no está disponible",
                    Some(format!("No se pudo abrir {}: {error}", path.display())),
                ))
            }
            _ => Ok(()),
        },
    }
}

#[cfg(not(unix))]
fn preflight_socket() -> Result<(), AppError> {
    Ok(())
}

/// `can_start_engine` solo tiene sentido donde el motor se puede arrancar localmente.
pub const CAN_START_ENGINE: bool = cfg!(target_os = "linux");

/// `can_manage_engine` marca las plataformas donde systemctl gestiona el motor.
pub const CAN_MANAGE_ENGINE: bool = cfg!(target_os = "linux");
