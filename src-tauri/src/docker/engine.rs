//! Arranque y parada del motor de Docker desde el escritorio.

use crate::docker::system::{self, DaemonStatus};
use crate::error::AppError;
use crate::state::AppState;
use std::path::PathBuf;
use std::time::Duration;

/// Margen para el diálogo de contraseña y el arranque del daemon.
pub const ENGINE_TIMEOUT_SECS: u64 = 180;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineOp {
    Start,
    Stop,
}

impl EngineOp {
    fn verb(self) -> &'static str {
        match self {
            EngineOp::Start => "start",
            EngineOp::Stop => "stop",
        }
    }

    /// Unidades que gestiona el motor: socket y servicio.
    fn units(self) -> [&'static str; 2] {
        ["docker.socket", "docker"]
    }
}

/// Cómo se piden los privilegios de systemctl.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Privilege {
    /// Shell de contraseña con pkexec.
    Pkexec,
    /// systemctl directo cuando pkexec no está instalado.
    Direct,
}

/// argv completo, sin shell.
pub fn engine_command(op: EngineOp, privilege: Privilege) -> Vec<&'static str> {
    let [socket, service] = op.units();
    match privilege {
        Privilege::Pkexec => vec!["pkexec", "/usr/bin/systemctl", op.verb(), socket, service],
        Privilege::Direct => vec!["systemctl", op.verb(), socket, service],
    }
}

/// Ejecuta la acción y devuelve el estado real del daemon tras reconectar.
pub async fn run(state: &AppState, op: EngineOp) -> Result<DaemonStatus, AppError> {
    if !cfg!(target_os = "linux") {
        return Err(unsupported_platform());
    }
    apply(op).await?;
    Ok(status_after(state).await)
}

async fn apply(op: EngineOp) -> Result<(), AppError> {
    let privilege = match find_in_path("pkexec") {
        Some(_) => Privilege::Pkexec,
        None if find_in_path("systemctl").is_some() => Privilege::Direct,
        None => return Err(missing_systemctl()),
    };

    let argv = engine_command(op, privilege);
    let mut command = tokio::process::Command::new(argv[0]);
    command.args(&argv[1..]);
    let output = match tokio::time::timeout(
        Duration::from_secs(ENGINE_TIMEOUT_SECS),
        command.output(),
    )
    .await
    {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => {
            let mut error = AppError::internal(
                format!("No se pudo ejecutar {}", argv[0]),
                Some(error.to_string()),
            );
            error.action = Some(argv.join(" "));
            return Err(error);
        }
        Err(_) => {
            let mut error = AppError::timeout(ENGINE_TIMEOUT_SECS);
            error.message = "El motor de Docker no respondió a tiempo".to_string();
            error.action = Some(argv.join(" "));
            return Err(error);
        }
    };

    if output.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let detail = if stderr.is_empty() {
        format!("El comando terminó con el estado {}", output.status)
    } else {
        stderr
    };
    let mut error = AppError::internal(
        "No se pudo cambiar el estado del motor de Docker",
        Some(detail),
    );
    error.action = Some(argv.join(" "));
    Err(error)
}

async fn status_after(state: &AppState) -> DaemonStatus {
    match state.reconnect().await {
        Ok(client) => system::daemon_status(&client).await,
        Err(error) => system::failure_status(error),
    }
}

fn unsupported_platform() -> AppError {
    let mut error = AppError::invalid_input("En macOS y Windows, inicia Docker Desktop");
    error.action =
        Some("Abre Docker Desktop y espera a que el motor de Docker esté en marcha".to_string());
    error
}

fn missing_systemctl() -> AppError {
    let mut error = AppError::internal(
        "No se encontró systemctl para gestionar el motor de Docker",
        None,
    );
    error.action = Some("Instala systemd o inicia el motor de Docker a mano".to_string());
    error
}

fn find_in_path(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|directory| directory.join(program))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::{engine_command, EngineOp, Privilege};

    #[test]
    fn arranca_con_pkexec() {
        assert_eq!(
            engine_command(EngineOp::Start, Privilege::Pkexec),
            [
                "pkexec",
                "/usr/bin/systemctl",
                "start",
                "docker.socket",
                "docker"
            ]
        );
    }

    #[test]
    fn arranca_sin_pkexec() {
        assert_eq!(
            engine_command(EngineOp::Start, Privilege::Direct),
            ["systemctl", "start", "docker.socket", "docker"]
        );
    }

    #[test]
    fn detiene_con_pkexec() {
        assert_eq!(
            engine_command(EngineOp::Stop, Privilege::Pkexec),
            [
                "pkexec",
                "/usr/bin/systemctl",
                "stop",
                "docker.socket",
                "docker"
            ]
        );
    }
}
