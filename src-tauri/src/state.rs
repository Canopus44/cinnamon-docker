//! Estado compartido de la aplicación.

use crate::docker::DockerClient;
use crate::error::AppError;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, Mutex, RwLock};
use tokio_util::sync::CancellationToken;

/// Margen de espera al escribir en la entrada de una terminal.
const TERMINAL_INPUT_TIMEOUT_SECS: u64 = 2;

#[derive(Default)]
pub struct AppState {
    docker: RwLock<Option<DockerClient>>,
    sessions: Arc<SessionRegistry>,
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

    /// Descarta el cliente guardado; la siguiente llamada reconecta.
    pub async fn disconnect(&self) {
        *self.docker.write().await = None;
    }

    /// Fuerza una conexión nueva, descartando la anterior.
    pub async fn reconnect(&self) -> Result<DockerClient, AppError> {
        *self.docker.write().await = None;
        self.connect().await
    }

    pub fn sessions(&self) -> Arc<SessionRegistry> {
        self.sessions.clone()
    }
}

/// Sesión de larga duración abierta desde la interfaz.
pub enum Session {
    Logs {
        cancel: CancellationToken,
    },
    Stats {
        cancel: CancellationToken,
    },
    Terminal {
        cancel: CancellationToken,
        exec_id: String,
        input: mpsc::Sender<Vec<u8>>,
    },
    Pull {
        cancel: CancellationToken,
    },
}

/// Registro acotado de sesiones activas con IDs únicos por proceso.
#[derive(Default)]
pub struct SessionRegistry {
    sessions: Mutex<HashMap<String, Session>>,
    counter: AtomicU64,
}

impl SessionRegistry {
    pub const MAX_SESSIONS: usize = 64;

    fn next_id(&self) -> String {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis() as u64)
            .unwrap_or_default();
        let counter = self.counter.fetch_add(1, Ordering::Relaxed);
        format!("{millis:x}-{counter:x}")
    }

    pub async fn insert(&self, session: Session) -> Result<String, AppError> {
        let mut sessions = self.sessions.lock().await;
        if sessions.len() >= Self::MAX_SESSIONS {
            return Err(too_many_sessions());
        }
        let id = self.next_id();
        sessions.insert(id.clone(), session);
        Ok(id)
    }

    /// Reserva el hueco antes de abrir recursos externos que luego habría que cerrar.
    pub async fn ensure_capacity(&self) -> Result<(), AppError> {
        if self.sessions.lock().await.len() >= Self::MAX_SESSIONS {
            return Err(too_many_sessions());
        }
        Ok(())
    }

    /// Solo elimina la entrada cuyo ID coincide con el de la tarea que termina.
    pub async fn remove(&self, id: &str) {
        self.sessions.lock().await.remove(id);
    }

    /// Cancela y olvida una sesión concreta.
    pub async fn stop(&self, id: &str) -> Result<(), AppError> {
        let session = self
            .sessions
            .lock()
            .await
            .remove(id)
            .ok_or_else(|| AppError::not_found(format!("No existe la sesión {id}"), None))?;
        cancel_session(session);
        Ok(())
    }

    pub async fn stop_all(&self) {
        let sessions: Vec<Session> = self.sessions.lock().await.drain().map(|(_, s)| s).collect();
        for session in sessions {
            cancel_session(session);
        }
    }

    /// ID de exec asociado a una terminal.
    pub async fn exec_id(&self, id: &str) -> Result<String, AppError> {
        match self.sessions.lock().await.get(id) {
            Some(Session::Terminal { exec_id, .. }) => Ok(exec_id.clone()),
            Some(_) => Err(AppError::invalid_input("La sesión no es una terminal")),
            None => Err(AppError::not_found(
                format!("No existe la sesión {id}"),
                None,
            )),
        }
    }

    pub async fn input(&self, id: &str, data: Vec<u8>) -> Result<(), AppError> {
        let sender = {
            let sessions = self.sessions.lock().await;
            match sessions.get(id) {
                Some(Session::Terminal { input, .. }) => input.clone(),
                Some(_) => return Err(AppError::invalid_input("La sesión no es una terminal")),
                None => {
                    return Err(AppError::not_found(
                        format!("No existe la sesión {id}"),
                        None,
                    ))
                }
            }
        };
        match tokio::time::timeout(
            Duration::from_secs(TERMINAL_INPUT_TIMEOUT_SECS),
            sender.send(data),
        )
        .await
        {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) => Err(AppError::internal("La terminal ya se cerró", None)),
            Err(_) => Err(AppError::timeout(TERMINAL_INPUT_TIMEOUT_SECS)),
        }
    }
}

/// Error único del límite de sesiones, compartido por `insert` y `ensure_capacity`.
fn too_many_sessions() -> AppError {
    let mut error = AppError::conflict(None);
    error.message = "Demasiadas sesiones abiertas".to_string();
    error
}

/// Ctrl+C, cierre del canal de entrada y cancelación del token.
fn cancel_session(session: Session) {
    match session {
        Session::Terminal { cancel, input, .. } => {
            let _ = input.try_send(vec![0x03]);
            cancel.cancel();
            // Al soltar `input` se cierra el canal y el escritor termina.
        }
        Session::Logs { cancel } | Session::Stats { cancel } | Session::Pull { cancel } => {
            cancel.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Session, SessionRegistry};
    use tokio_util::sync::CancellationToken;

    fn logs_session() -> Session {
        Session::Logs {
            cancel: CancellationToken::new(),
        }
    }

    #[tokio::test]
    async fn rechaza_mas_de_sesenta_y_cuatro() {
        let registry = SessionRegistry::default();
        for _ in 0..SessionRegistry::MAX_SESSIONS {
            registry.insert(logs_session()).await.unwrap();
        }
        let error = registry.insert(logs_session()).await.unwrap_err();
        assert_eq!(error.code, "conflict");
        assert_eq!(error.message, "Demasiadas sesiones abiertas");
    }

    #[tokio::test]
    async fn sin_capacidad_al_llegar_a_sesenta_y_cuatro() {
        let registry = SessionRegistry::default();
        assert!(registry.ensure_capacity().await.is_ok());
        for _ in 0..SessionRegistry::MAX_SESSIONS {
            registry.insert(logs_session()).await.unwrap();
        }
        let error = registry.ensure_capacity().await.unwrap_err();
        assert_eq!(error.code, "conflict");
        assert_eq!(error.message, "Demasiadas sesiones abiertas");
    }

    #[tokio::test]
    async fn elimina_por_id_y_no_libera_otra_sesion() {
        let registry = SessionRegistry::default();
        let first = registry.insert(logs_session()).await.unwrap();
        let second = registry.insert(logs_session()).await.unwrap();
        registry.remove(&first).await;
        assert_eq!(registry.stop(&first).await.unwrap_err().code, "notFound");
        assert!(registry.stop(&second).await.is_ok());
    }

    #[tokio::test]
    async fn sesion_desconocida_devuelve_not_found() {
        let registry = SessionRegistry::default();
        let error = registry.stop("no-existe").await.unwrap_err();
        assert_eq!(error.code, "notFound");
        let error = registry.input("no-existe", Vec::new()).await.unwrap_err();
        assert_eq!(error.code, "notFound");
        let error = registry.exec_id("no-existe").await.unwrap_err();
        assert_eq!(error.code, "notFound");
    }

    #[tokio::test]
    async fn stop_de_terminal_cancela_y_cierra_entrada() {
        let registry = SessionRegistry::default();
        let cancel = CancellationToken::new();
        let (input, mut receiver) = tokio::sync::mpsc::channel(4);
        let id = registry
            .insert(Session::Terminal {
                cancel: cancel.clone(),
                exec_id: "exec-1".to_string(),
                input,
            })
            .await
            .unwrap();
        registry.stop(&id).await.unwrap();
        assert!(cancel.is_cancelled());
        assert_eq!(receiver.recv().await, Some(vec![0x03]));
        assert_eq!(receiver.recv().await, None);
    }
}
