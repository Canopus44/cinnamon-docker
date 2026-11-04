//! Bandeja del sistema: menú, navegación y control del motor.

use crate::commands::engine;
use crate::docker::engine::EngineOp;
use crate::state::AppState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, Wry};

const ID_OPEN: &str = "open";
const ID_CONTAINERS: &str = "containers";
const ID_IMAGES: &str = "images";
const ID_VOLUMES: &str = "volumes";
const ID_REFRESH: &str = "refresh";
const ID_ENGINE_START: &str = "engine-start";
const ID_ENGINE_STOP: &str = "engine-stop";
const ID_QUIT: &str = "quit";

/// Estado que la ventana necesita aunque la bandeja no llegue a crearse.
#[derive(Default)]
pub struct TrayState {
    available: AtomicBool,
    quitting: AtomicBool,
    engine_running: AtomicBool,
    items: OnceLock<EngineItems>,
}

struct EngineItems {
    start: MenuItem<Wry>,
    stop: MenuItem<Wry>,
}

impl TrayState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Solo con bandeja viva cerrar la ventana significa ocultarla.
    pub fn is_available(&self) -> bool {
        self.available.load(Ordering::Relaxed)
    }

    /// Salida pedida explícitamente desde la bandeja o la interfaz.
    pub fn quit_requested(&self) -> bool {
        self.quitting.load(Ordering::Relaxed)
    }

    pub fn request_quit(&self) {
        self.quitting.store(true, Ordering::Relaxed);
    }

    fn engine_running(&self) -> bool {
        self.engine_running.load(Ordering::Relaxed)
    }

    fn set_engine_running(&self, running: bool) {
        self.engine_running.store(running, Ordering::Relaxed);
        if let Some(items) = self.items.get() {
            let _ = items.start.set_enabled(!running);
            let _ = items.stop.set_enabled(running);
        }
    }
}

/// Crea la bandeja y engancha su menú. Un fallo no debe impedir arrancar.
pub fn init(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<TrayState>();
    let running = state.engine_running();
    let can_manage = crate::docker::client::CAN_MANAGE_ENGINE;

    let open = MenuItemBuilder::with_id(ID_OPEN, "Abrir panel").build(app)?;
    let containers = MenuItemBuilder::with_id(ID_CONTAINERS, "Contenedores").build(app)?;
    let images = MenuItemBuilder::with_id(ID_IMAGES, "Imágenes").build(app)?;
    let volumes = MenuItemBuilder::with_id(ID_VOLUMES, "Volúmenes").build(app)?;
    let refresh = MenuItemBuilder::with_id(ID_REFRESH, "Actualizar").build(app)?;
    let engine_start = MenuItemBuilder::with_id(ID_ENGINE_START, "Iniciar motor")
        .enabled(can_manage && !running)
        .build(app)?;
    let engine_stop = MenuItemBuilder::with_id(ID_ENGINE_STOP, "Detener motor")
        .enabled(can_manage && running)
        .build(app)?;
    let quit = MenuItemBuilder::with_id(ID_QUIT, "Salir").build(app)?;

    let menu = MenuBuilder::new(app)
        .item(&open)
        .item(&containers)
        .item(&images)
        .item(&volumes)
        .item(&refresh)
        .separator()
        .item(&engine_start)
        .item(&engine_stop)
        .separator()
        .item(&quit)
        .build()?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .on_menu_event(|app, event| handle_menu(app, event.id().as_ref()));
    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    builder.build(app)?;

    let _ = state.items.set(EngineItems {
        start: engine_start,
        stop: engine_stop,
    });
    state.available.store(true, Ordering::Relaxed);
    Ok(())
}

/// Muestra y enfoca la ventana principal.
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Refleja el estado del daemon en los items del menú.
pub fn set_engine_running(app: &AppHandle, running: bool) {
    app.state::<TrayState>().set_engine_running(running);
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        ID_OPEN => show_main(app),
        ID_CONTAINERS | ID_IMAGES | ID_VOLUMES => {
            show_main(app);
            let _ = app.emit("tray://navigate", id);
        }
        ID_REFRESH => {
            let _ = app.emit("tray://refresh", ());
        }
        ID_ENGINE_START => run_engine(app, EngineOp::Start),
        ID_ENGINE_STOP => run_engine(app, EngineOp::Stop),
        ID_QUIT => {
            app.state::<TrayState>().request_quit();
            app.exit(0);
        }
        _ => {}
    }
}

fn run_engine(app: &AppHandle, op: EngineOp) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        match engine::run(&app, &state, op).await {
            Ok(status) => {
                set_engine_running(&app, status.state == "running");
                let _ = app.emit("daemon://status", status);
            }
            Err(error) => {
                let _ = app.emit("tray://error", error);
            }
        }
    });
}
