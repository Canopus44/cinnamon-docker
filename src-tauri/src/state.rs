//! Estado compartido de la aplicación.

use crate::docker::DockerClient;
use crate::error::AppError;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct AppState {
    docker: RwLock<Option<DockerClient>>,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cliente ya conectado, sin intentar reconectar.
    pub async fn client(&self) -> Result<DockerClient, AppError> {
        self.docker.read().await.clone().ok_or_else(|| {
            AppError::daemon_unavailable("Todavía no hay conexión con el daemon de Docker", None)
        })
    }

    /// Conecta, comprueba el ping y guarda el cliente.
    pub async fn connect(&self) -> Result<DockerClient, AppError> {
        let client = DockerClient::connect()?;
        client.ping().await?;
        *self.docker.write().await = Some(client.clone());
        Ok(client)
    }

    /// Devuelve el cliente guardado o conecta si aún no existe.
    pub async fn client_or_connect(&self) -> Result<DockerClient, AppError> {
        match self.client().await {
            Ok(client) => Ok(client),
            Err(_) => self.connect().await,
        }
    }

    /// Fuerza una conexión nueva, descartando la anterior.
    pub async fn reconnect(&self) -> Result<DockerClient, AppError> {
        *self.docker.write().await = None;
        self.connect().await
    }
}
