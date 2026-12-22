# Docker Cinnamon

App de escritorio para el motor Docker: contenedores, imágenes, volúmenes, redes, logs, terminal y estadísticas en una sola ventana, sin usar la CLI.

<p align="center"><img src="assets/icon.svg" width="112" alt="Icono de Docker Cinnamon"></p>

[![CI](https://github.com/Canopus44/cinnamon-docker/actions/workflows/ci.yml/badge.svg)](https://github.com/Canopus44/cinnamon-docker/actions/workflows/ci.yml)
[![Licencia: MIT](https://img.shields.io/badge/license-MIT-46C2A3.svg)](LICENSE)

| Tema claro | Tema oscuro |
|---|---|
| ![Captura clara](docs/screenshot.png) | ![Captura oscura](docs/screenshot-dark.png) |

## Funciones

### Contenedores

- Lista con búsqueda, filtros por estado, orden y agrupación por proyecto compose.
- Selección múltiple y acciones en lote.
- Iniciar, detener, reiniciar, pausar, reanudar y eliminar (con opción de borrar volúmenes anónimos).
- Detalle con cinco pestañas:
  - Resumen con política de reinicio, healthcheck, puertos publicados, montajes y redes con IP y gateway, con enlace a cada red.
  - Logs con follow, timestamps, búsqueda, coloreado ANSI y buffer configurable. Permite copiar la selección, copiar todo el buffer y exportar los logs a un archivo `.log` en Descargas hasta las líneas del buffer configurado (máximo 100 000).
  - Inspect con el JSON completo.
  - Terminal TTY con resize, detección automática de shell (`bash` o `sh`) y entrada interactiva.
  - Estadísticas de CPU, RAM, red, bloque y PIDs con sparklines.

### Imágenes

- Lista de imágenes locales.
- Pull con progreso real por capa.
- Ejecutar un contenedor desde una imagen.
- Inspect e historial.
- Eliminar y prune.

### Volúmenes

- Lista y creación de volúmenes.
- Detalle con metadatos.
- Eliminar con aviso cuando el volumen está en uso.
- Prune.

### Redes

- Lista con búsqueda por nombre, driver, subred y etiquetas.
- Detalle con metadatos, subredes, contenedores conectados y etiquetas.
- Crear redes con driver (`bridge` u `overlay`), opciones `internal` y `attachable` y etiquetas.
- Conectar y desconectar contenedores, con opción de forzar la desconexión.
- Eliminar con confirmación y limpiar redes sin usar.

### General

- Eventos del daemon Docker en tiempo real.
- Estado del daemon con reintento manual.
- Temas sistema, claro y oscuro.
- Respeto de movimiento reducido, transparencia y contraste.
- Icono simplificado, legible a 16 y 32 px, con variante simbólica.
- Bandeja del sistema, con menú en Linux.
- Cerrar la ventana la oculta en la bandeja; el proceso se termina desde la bandeja o Ajustes.
- CLI para consultar estado, contenedores, imágenes y volúmenes.
- Auto-refresco configurable en Ajustes: 30 s por defecto, 1, 2 o 5 minutos.
- Almacenamiento en Ajustes con uso de disco por categoría (total, reclamable y elementos).
- Limpieza global de contenedores detenidos, redes sin usar y caché de build; las imágenes y los volúmenes se limpian desde sus propias secciones.
- Ajustes de shell por defecto y tamaño del buffer de logs.

## Requisitos

- Docker Engine o Docker Desktop en ejecución.
- Linux con WebKitGTK 4.1, GTK3, `libayatana-appindicator3` y sesión X11 o Wayland.
- Rust stable, Node 24 y npm para compilar.

Estado de plataformas:

| Plataforma | Estado |
|---|---|
| Linux | Probado. Inicio y parada del motor integrados con `pkexec` y `systemctl`. |
| macOS | No probado. Requiere Docker Desktop abierto. |
| Windows | No probado. Requiere Docker Desktop abierto. |

El acceso al socket de Docker requiere pertenecer al grupo `docker` o tener permisos equivalentes.

## Build y desarrollo

```sh
npm install
npm run tauri dev
npm run tauri build
```

Checks que debe pasar cualquier cambio:

```sh
npm run check
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

Los paquetes generados quedan en `src-tauri/target/release/bundle/` (deb y AppImage).

## Instalación

1. Compila con `npm run tauri build`, o descarga un paquete de la última release.
2. Instala el paquete:

```sh
sudo dpkg -i src-tauri/target/release/bundle/deb/*.deb
```

3. O usa el instalador de usuario, que copia binario, iconos y archivo `.desktop`:

```sh
./install.sh
```

`install.sh` instala bajo `PREFIX`, que por defecto es `~/.local`:

```sh
PREFIX=/usr/local ./install.sh
```

## CLI

El binario acepta estos comandos. Salen con código 0 si la consulta funciona.

| Comando | Salida |
|---|---|
| `cinnamon-docker --status` | Estado del daemon Docker. |
| `cinnamon-docker --containers` | Contenedores del daemon. |
| `cinnamon-docker --images` | Imágenes locales. |
| `cinnamon-docker --volumes` | Volúmenes. |
| `cinnamon-docker --help` | Ayuda. |

## Configuración

Las preferencias se guardan en `localStorage`: tema, movimiento reducido, transparencia, contraste, shell por defecto (`cinnamon-docker.shell`), buffer de logs (`cinnamon-docker.logBuffer`: 10k, 50k o 100k líneas) y auto-refresco (`cinnamon-docker.refreshInterval`: 30 s, 1, 2 o 5 min; 30 s por defecto).

`DOCKER_HOST` define el endpoint del daemon y acepta `unix://`, `tcp://` y `npipe://`.

```sh
DOCKER_HOST=unix:///run/user/1000/docker.sock cinnamon-docker
```

No se soportan TLS ni contextos Docker: si se configuran, la app los rechaza con un mensaje explícito. Tampoco se soportan registros privados; ante un 401, ejecuta `docker login` y reintenta el pull.

## Límites y seguridad

Límites conocidos:

- La pestaña Files queda fuera de la v1.
- Iniciar y detener el motor solo funciona en Linux. En macOS y Windows la app pide iniciar Docker Desktop y no gestiona el motor.
- Solo hay pruebas de uso en Linux.
- El consumo de RAM es mayor que en la versión anterior basada en egui por el uso de WebView. Consulta la tabla de rendimiento más abajo.
- En Linux la bandeja muestra menú, pero el clic izquierdo no abre la ventana por una limitación de `tray-icon`.

Seguridad:

- No hay telemetría ni envío de datos.
- No se ejecuta el shell del host.
- La terminal corre dentro del contenedor.
- Las acciones destructivas piden confirmación.
- El socket de Docker da acceso root efectivo: protege los permisos del grupo `docker`.

## Rendimiento

Medido en este equipo (Linux, 7 contenedores) al arrancar:

| Versión | Binario | Instalable | RSS en reposo |
|---|---|---|---|
| 0.3.0, egui | 14,8 MiB | 4,95 MiB (tar.gz) | 89 MiB |
| 0.4.0, Tauri | 20,7 MiB | 5,75 MiB (deb) | 172 MiB |

El AppImage pesa 111,5 MiB porque incluye las librerías WebKit; el deb usa WebKitGTK del sistema. La RAM es la mediana de 3 arranques medidos a los 8 s. Es el coste de WebView frente a egui.

## Arquitectura

- `web/src/`: frontend Svelte 5, TypeScript y Vite.
- `src-tauri/src/`: backend Rust con bollard.

Detalles en [docs/architecture.md](docs/architecture.md). Instalación en [docs/install.md](docs/install.md). Problemas frecuentes en [docs/troubleshooting.md](docs/troubleshooting.md).

## Licencia

MIT. Consulta [LICENSE](LICENSE).
