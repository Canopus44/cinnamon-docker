// En release no se abre consola en Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Some(code) = cinnamon_docker_lib::cli::run() {
        std::process::exit(code);
    }
    cinnamon_docker_lib::run()
}
