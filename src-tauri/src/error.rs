//! Error tipado y serializable que cruza la frontera Tauri.

use serde::{Deserialize, Serialize};
use std::io::ErrorKind;

/// Error uniforme para todos los comandos de Docker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: String,
    pub message: String,
    pub detail: Option<String>,
    pub action: Option<String>,
    pub retryable: bool,
}

impl AppError {
    fn build(
        code: &str,
        message: impl Into<String>,
        detail: Option<String>,
        action: Option<&str>,
        retryable: bool,
    ) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
            detail,
            action: action.map(str::to_string),
            retryable,
        }
    }

    pub fn daemon_unavailable(message: impl Into<String>, detail: Option<String>) -> Self {
        Self::build(
            "daemonUnavailable",
            message,
            detail,
            Some("Comprueba que el daemon de Docker está en marcha y que DOCKER_HOST es correcto"),
            true,
        )
    }

    pub fn permission_denied(detail: Option<String>) -> Self {
        Self::build(
            "permissionDenied",
            "No hay permiso para acceder al socket de Docker",
            detail,
            Some(
                "Ejecuta: sudo usermod -aG docker $USER y vuelve a iniciar sesión. \
                 Si usas otro socket, ajusta sus permisos.",
            ),
            false,
        )
    }

    pub fn not_found(message: impl Into<String>, detail: Option<String>) -> Self {
        Self::build("notFound", message, detail, None, false)
    }

    pub fn conflict(detail: Option<String>) -> Self {
        Self::build(
            "conflict",
            "La operación entra en conflicto con el estado actual de Docker",
            detail,
            Some("Actualiza el estado y vuelve a intentarlo"),
            false,
        )
    }

    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::build("invalidInput", message, None, None, false)
    }

    pub fn timeout(seconds: u64) -> Self {
        Self::build(
            "timeout",
            format!("Docker no respondió en {seconds} segundos"),
            None,
            Some("Revisa la carga del daemon y vuelve a intentarlo"),
            true,
        )
    }

    pub fn internal(message: impl Into<String>, detail: Option<String>) -> Self {
        Self::build("internal", message, detail, None, false)
    }

    fn docker(detail: String) -> Self {
        Self::build(
            "docker",
            "Docker devolvió un error",
            Some(detail),
            None,
            false,
        )
    }
}

/// Concatena el mensaje del error con el de sus causas encadenadas.
fn error_chain(error: &bollard::errors::Error) -> String {
    let mut parts = vec![error.to_string()];
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        let message = cause.to_string();
        if !message.is_empty() && !parts.contains(&message) {
            parts.push(message);
        }
        source = cause.source();
    }
    parts.join(": ")
}

impl From<bollard::errors::Error> for AppError {
    fn from(error: bollard::errors::Error) -> Self {
        let detail = error_chain(&error);
        let lower = detail.to_lowercase();

        // bollard envuelve EACCES y ECONNREFUSED en errores de hyper sin conservar el kind.
        if lower.contains("permission denied") || lower.contains("os error 13") {
            return AppError::permission_denied(Some(detail));
        }
        if lower.contains("connection refused")
            || lower.contains("os error 111")
            || lower.contains("no such file")
            || lower.contains("socket not found")
        {
            return AppError::daemon_unavailable(
                "El daemon de Docker no está disponible",
                Some(detail),
            );
        }

        match error {
            bollard::errors::Error::DockerResponseServerError {
                status_code,
                message,
            } => match status_code {
                403 => AppError::permission_denied(Some(message)),
                404 => AppError::not_found("El recurso no existe en Docker", Some(message)),
                409 => AppError::conflict(Some(message)),
                _ => AppError::build(
                    "docker",
                    format!("Docker respondió con el código {status_code}"),
                    Some(message),
                    None,
                    status_code >= 500,
                ),
            },
            bollard::errors::Error::IOError { err } => match err.kind() {
                ErrorKind::PermissionDenied => AppError::permission_denied(Some(err.to_string())),
                ErrorKind::ConnectionRefused
                | ErrorKind::ConnectionReset
                | ErrorKind::ConnectionAborted => AppError::daemon_unavailable(
                    "El daemon de Docker rechazó la conexión",
                    Some(err.to_string()),
                ),
                ErrorKind::NotFound => AppError::daemon_unavailable(
                    "No se encontró el socket de Docker",
                    Some(err.to_string()),
                ),
                ErrorKind::TimedOut => AppError::timeout(20),
                _ => AppError::daemon_unavailable(
                    "No se pudo comunicar con el daemon de Docker",
                    Some(err.to_string()),
                ),
            },
            bollard::errors::Error::SocketNotFoundError(path) => AppError::build(
                "daemonUnavailable",
                "No se encontró el socket de Docker",
                Some(format!("Ruta comprobada: {path}")),
                Some("Arranca el daemon de Docker o define DOCKER_HOST"),
                true,
            ),
            bollard::errors::Error::RequestTimeoutError => AppError::timeout(20),
            other => AppError::docker(other.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AppError;

    fn server_error(status_code: u16) -> AppError {
        bollard::errors::Error::DockerResponseServerError {
            status_code,
            message: "detalle del daemon".to_string(),
        }
        .into()
    }

    #[test]
    fn mapea_403_a_permission_denied() {
        let error = server_error(403);
        assert_eq!(error.code, "permissionDenied");
        assert!(!error.retryable);
        assert_eq!(error.detail.as_deref(), Some("detalle del daemon"));
    }

    #[test]
    fn mapea_404_a_not_found() {
        let error = server_error(404);
        assert_eq!(error.code, "notFound");
        assert!(!error.retryable);
    }

    #[test]
    fn mapea_409_a_conflict() {
        let error = server_error(409);
        assert_eq!(error.code, "conflict");
        assert!(!error.retryable);
    }

    #[test]
    fn mapea_500_a_docker_reintentable() {
        let error = server_error(500);
        assert_eq!(error.code, "docker");
        assert!(error.retryable);
    }

    #[test]
    fn mapea_io_permission_denied() {
        let error: AppError = bollard::errors::Error::IOError {
            err: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
        }
        .into();
        assert_eq!(error.code, "permissionDenied");
        assert!(!error.retryable);
    }
}
