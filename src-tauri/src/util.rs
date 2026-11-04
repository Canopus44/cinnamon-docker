//! Helpers compartidos: timeouts, serialización y formato.

use crate::error::AppError;
use std::future::Future;
use std::time::Duration;

pub const LIST_TIMEOUT_SECS: u64 = 20;
pub const ACTION_TIMEOUT_SECS: u64 = 60;

/// Ejecuta una llamada a bollard con timeout y traduce el error.
pub async fn timed<T>(
    seconds: u64,
    future: impl Future<Output = Result<T, bollard::errors::Error>>,
) -> Result<T, AppError> {
    match tokio::time::timeout(Duration::from_secs(seconds), future).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(AppError::from(error)),
        Err(_) => Err(AppError::timeout(seconds)),
    }
}

/// Serializa un modelo de bollard para devolverlo tal cual al frontend.
pub fn to_value<T: serde::Serialize>(value: &T) -> Result<serde_json::Value, AppError> {
    serde_json::to_value(value).map_err(|error| {
        AppError::internal(
            "No se pudo serializar la respuesta de Docker",
            Some(error.to_string()),
        )
    })
}

pub fn short_id(id: &str) -> String {
    id.chars().take(12).collect()
}

/// Tamaño legible para las tablas de la CLI.
pub fn format_size(bytes: i64) -> String {
    if bytes < 0 {
        return "-".to_string();
    }
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
