//! CLI básica sobre la misma capa Docker que usa la interfaz.

use crate::docker::containers::{self, PortDto};
use crate::docker::images;
use crate::docker::system;
use crate::docker::volumes;
use crate::docker::DockerClient;
use crate::error::AppError;
use crate::util::{format_size, short_id};
use std::io::Write;

pub fn run() -> Option<i32> {
    let argument = std::env::args().nth(1)?;
    if !argument.starts_with('-') {
        return None;
    }

    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("No se pudo iniciar el runtime de la CLI: {error}");
            return Some(1);
        }
    };

    Some(runtime.block_on(execute(&argument)))
}

async fn execute(argument: &str) -> i32 {
    match argument {
        "--help" | "-h" => {
            print_help();
            0
        }
        "--status" => status().await,
        "--containers" => containers().await,
        "--images" => images().await,
        "--volumes" => volumes().await,
        other => {
            eprintln!("Opción no reconocida: {other}");
            print_help();
            1
        }
    }
}

async fn status() -> i32 {
    let client = match connect().await {
        Ok(client) => client,
        Err(code) => return code,
    };
    let status = system::daemon_status(&client).await;
    out(format!("Estado: {}", status.state));
    out(format!(
        "Versión: {}",
        status.version.as_deref().unwrap_or("-")
    ));
    out(format!(
        "Versión de API: {}",
        status.api_version.as_deref().unwrap_or("-")
    ));
    out(format!("Sistema: {}", status.os.as_deref().unwrap_or("-")));
    out(format!(
        "Arquitectura: {}",
        status.arch.as_deref().unwrap_or("-")
    ));
    out(format!("Nombre: {}", status.name.as_deref().unwrap_or("-")));

    if status.state == "running" {
        0
    } else {
        if let Some(error) = status.error.as_ref() {
            report(error);
        }
        1
    }
}

async fn containers() -> i32 {
    let client = match connect().await {
        Ok(client) => client,
        Err(code) => return code,
    };
    match containers::list(&client).await {
        Ok(items) => {
            let rows = items
                .iter()
                .map(|item| {
                    vec![
                        short_id(&item.id),
                        item.name.clone(),
                        item.image.clone(),
                        item.state.clone(),
                        item.health.clone(),
                        ports_label(&item.ports),
                    ]
                })
                .collect();
            print_table(
                &["ID", "NOMBRE", "IMAGEN", "ESTADO", "SALUD", "PUERTOS"],
                rows,
            );
            0
        }
        Err(error) => {
            report(&error);
            1
        }
    }
}

async fn images() -> i32 {
    let client = match connect().await {
        Ok(client) => client,
        Err(code) => return code,
    };
    match images::list(&client).await {
        Ok(items) => {
            let rows = items
                .iter()
                .map(|item| {
                    vec![
                        short_id(&item.id),
                        if item.tags.is_empty() {
                            "-".to_string()
                        } else {
                            item.tags.join(", ")
                        },
                        format_size(item.size),
                        item.containers.to_string(),
                        if item.dangling { "si" } else { "no" }.to_string(),
                    ]
                })
                .collect();
            print_table(&["ID", "TAGS", "TAMAÑO", "CONTENEDORES", "DANGLING"], rows);
            0
        }
        Err(error) => {
            report(&error);
            1
        }
    }
}

async fn volumes() -> i32 {
    let client = match connect().await {
        Ok(client) => client,
        Err(code) => return code,
    };
    match volumes::list(&client).await {
        Ok(items) => {
            let rows = items
                .iter()
                .map(|item| {
                    vec![
                        item.name.clone(),
                        item.driver.clone(),
                        item.size
                            .map(format_size)
                            .unwrap_or_else(|| "-".to_string()),
                        item.ref_count
                            .map(|count| count.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        item.mountpoint.clone(),
                    ]
                })
                .collect();
            print_table(&["NOMBRE", "DRIVER", "TAMAÑO", "REFS", "MONTAJE"], rows);
            0
        }
        Err(error) => {
            report(&error);
            1
        }
    }
}

async fn connect() -> Result<DockerClient, i32> {
    let client = match DockerClient::connect() {
        Ok(client) => client,
        Err(error) => {
            report(&error);
            return Err(1);
        }
    };
    match client.ping().await {
        Ok(()) => Ok(client),
        Err(error) => {
            report(&error);
            Err(1)
        }
    }
}

fn report(error: &AppError) {
    eprintln!("{}", error.message);
    if let Some(detail) = error.detail.as_deref() {
        eprintln!("Detalle: {detail}");
    }
    if let Some(action) = error.action.as_deref() {
        eprintln!("Acción: {action}");
    }
}

fn ports_label(ports: &[PortDto]) -> String {
    if ports.is_empty() {
        return "-".to_string();
    }
    ports
        .iter()
        .map(|port| match port.public_port {
            Some(public) => format!("{public}->{}/{}", port.private_port, port.protocol),
            None => format!("{}/{}", port.private_port, port.protocol),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn print_table(headers: &[&str], rows: Vec<Vec<String>>) {
    let mut widths: Vec<usize> = headers
        .iter()
        .map(|header| header.chars().count())
        .collect();
    for row in &rows {
        for (index, cell) in row.iter().enumerate() {
            if let Some(width) = widths.get_mut(index) {
                *width = (*width).max(cell.chars().count());
            }
        }
    }

    print_row(
        &headers
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>(),
        &widths,
    );
    let separators: Vec<String> = widths.iter().map(|width| "-".repeat(*width)).collect();
    print_row(&separators, &widths);
    for row in rows {
        print_row(&row, &widths);
    }
}

fn print_row(cells: &[String], widths: &[usize]) {
    let line = cells
        .iter()
        .enumerate()
        .map(|(index, cell)| {
            let width = widths.get(index).copied().unwrap_or(0);
            format!("{cell:<width$}")
        })
        .collect::<Vec<_>>()
        .join("  ");
    out(line);
}

/// `println!` panica con un pipe cerrado; la CLI debe callarse y salir bien.
fn out(line: String) {
    let _ = writeln!(std::io::stdout(), "{line}");
}

fn print_help() {
    out("Panel de escritorio para Docker".to_string());
    out(String::new());
    out("Uso: cinnamon-docker [opción]".to_string());
    out(String::new());
    out("  --status       Estado del daemon de Docker".to_string());
    out("  --containers   Lista de contenedores".to_string());
    out("  --images       Lista de imágenes".to_string());
    out("  --volumes      Lista de volúmenes".to_string());
    out("  --help         Muestra esta ayuda".to_string());
    out(String::new());
    out("Sin opciones se abre la interfaz gráfica.".to_string());
}
