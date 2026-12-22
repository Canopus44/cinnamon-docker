# Cómo funciona

Documento técnico de `cinnamon-docker` 0.5.0. La app es Tauri 2.12.5: el backend
es Rust y el frontend es Svelte 5 sobre Vite 8 con TypeScript. El backend habla
con el daemon por `bollard` 0.21.1; el frontend nunca toca Docker directamente,
sólo llama comandos por `invoke` y escucha eventos.

## Mapa de módulos

Backend en `src-tauri/src`:

| Ruta | Contenido |
|---|---|
| `main.rs` | Entrada del binario; delega en `lib.rs`. |
| `lib.rs` | Constructor de la app Tauri, registro de comandos, plugins, bandeja y arranque. |
| `state.rs` | `AppState` y `SessionRegistry`. |
| `tray.rs` | Icono y menú de bandeja; emite eventos `tray://*`. |
| `cli.rs` | Modo consola: `--status`, `--containers`, `--images`, `--volumes`, `--help`. |
| `error.rs` | Tipo de error del backend y su conversión a mensaje para el frontend. |
| `util.rs` | Helpers compartidos (formato, tiempo, cancelación). |
| `docker/client.rs` | Conexión a bollard a partir de `DOCKER_HOST`. |
| `docker/containers.rs` | Listar, arrancar, parar, reiniciar, inspeccionar contenedores. |
| `docker/images.rs` | Listar imágenes, pull, borrado. |
| `docker/volumes.rs` | Listar y borrar volúmenes. |
| `docker/networks.rs` | Listar, inspeccionar, crear, borrar, prune y conectar o desconectar redes. |
| `docker/streams.rs` | Eventos (contenedor, imagen, volumen y red), logs, stats, terminal y recogida de logs para exportar. |
| `docker/system.rs` | Info del daemon, versión, estado, uso de disco (`/system/df`) y limpieza global. |
| `docker/engine.rs` | Arranque y parada del motor por `systemctl`. |
| `commands/daemon.rs` | Comandos de conexión, estado y motor. |
| `commands/engine.rs` | Comandos de motor expuestos a la UI. |
| `commands/containers.rs` | Comandos de contenedores. |
| `commands/images.rs` | Comandos de imágenes. |
| `commands/volumes.rs` | Comandos de volúmenes. |
| `commands/networks.rs` | Comandos de redes. |
| `commands/system.rs` | Comandos de uso de disco y limpieza global. |
| `commands/streams.rs` | Comandos de logs, stats, terminal, eventos, pull y exportación de logs. |

Frontend en `web/src`:

| Ruta | Contenido |
|---|---|
| `lib/api` | Envoltorio de `invoke` y `Channel` por comando. |
| `lib/components` | Piezas reutilizables (tablas, botones, diálogos, indicadores). |
| `lib/containers` | Lógica y vistas de contenedores. |
| `lib/motion` | Animaciones con `motion`. |
| `lib/router` | Router por hash. |
| `lib/screens` | Pantallas completas. |
| `lib/stores` | Estado con runes de Svelte 5. |
| `lib/styles` | Tokens CSS globales. |
| `lib/utils` | Formato y helpers. |

Dependencias de UI: `xterm.js` para la terminal, `motion` para animación,
`floating-ui` para posicionamiento de popovers y `lucide-svelte` para iconos.

## Flujo de una acción

Ejemplo: pulsar **Parar** en un contenedor.

1. La pantalla llama a un método del store; el store marca el recurso como
   ocupado y deshabilita el botón.
2. El store llama a `lib/api`, que hace `invoke("container_stop", { id })`.
3. Tauri despacha al comando de `commands/containers.rs`, que toma el
   `DockerClient` de `AppState`.
4. El comando llama a `docker/containers.rs`, que usa bollard contra el daemon.
5. El comando devuelve `Result` al frontend: éxito actualiza el store, error se
   muestra al usuario con el mensaje del daemon.
6. El cambio real llega además por el stream de eventos del daemon, y el
   frontend recarga la lista afectada.

Nada de este camino bloquea el hilo de UI: `invoke` es asíncrono y el trabajo
pesado vive en el backend.

## Estado y sesiones

`AppState` guarda:

- `RwLock<Option<DockerClient>>`: la conexión actual. `None` significa que no hay
  daemon conectado; los comandos que lo necesitan fallan con un error claro.
- `SessionRegistry`: registro de sesiones abiertas.

El registro admite hasta 64 sesiones simultáneas. Cada sesión es un stream de
tipo Logs, Stats, Terminal o Pull. Las cuatro son cancelables: la sesión guarda
un `CancellationToken` y cancelar cierra la tarea en el backend.

- Logs, Stats y Pull terminan cuando el token se dispara o el stream acaba.
- Terminal mantiene además un canal de entrada para escribir al proceso del
  contenedor. La escritura espera como máximo 2 s; si el canal no acepta datos en
  ese plazo, la sesión se considera muerta.
- Cancelar una terminal no mata el proceso a la fuerza: envía el byte `0x03`
  (Ctrl+C) por el canal de entrada.

Las sesiones se liberan al desmontar el componente que las abrió. Si el límite
de 64 está lleno, abrir otra devuelve error en vez de crecer sin control.

## Conexión

`docker/client.rs` construye el cliente de bollard según `DOCKER_HOST`:

- `unix:///ruta/al.sock` para socket local.
- `tcp://host:puerto` para daemon remoto sin TLS.
- `npipe://...` para named pipes de Windows.

TLS no está soportado y se rechaza de forma explícita. La app falla con mensaje
propio si detecta `DOCKER_TLS_VERIFY`, `DOCKER_CERT_PATH` o un `DOCKER_HOST` con
esquema `https://`. No hay descenso silencioso a conexión sin cifrar.

Si `DOCKER_HOST` no está definida se usa el socket por defecto del sistema.

`can_manage_engine` sólo es cierto en Linux: arrancar y parar el motor usa
`systemctl`, que no existe en macOS ni Windows.

## Motor

`docker/engine.rs` ejecuta:

```
pkexec /usr/bin/systemctl start docker.socket docker
pkexec /usr/bin/systemctl stop docker.socket docker
```

Arranca el socket antes que el servicio y al parar los detiene en orden inverso:
si se para sólo el servicio, la siguiente petición al socket lo relanza.

Si `pkexec` no está disponible, cae a `systemctl` directo, que fallará sin
privilegios y devuelve el error al usuario. El timeout de la operación es 180 s.

En macOS y Windows el comando de motor devuelve el error "En macOS y Windows,
inicia Docker Desktop": la app no gestiona el motor fuera de Linux.

## Streams

`docker/streams.rs` cubre estos flujos.

**Eventos.** Suscripción global a `/events` con filtros de tipo container, image,
volume y network. El bucle reconecta con backoff `[1, 2, 5, 10, 30]` segundos. El
contador se reinicia si la conexión duró 10 s o más, o si llegó al menos un
evento. Emite al frontend:

- `docker://event` con el evento del daemon.
- `daemon://status` con el estado de la conexión.
- `daemon://connected` al establecerla.
- `daemon://disconnected` al perderla.

**Logs.** Sigue la salida de un contenedor con las opciones `follow`,
`timestamps` y `tail` que pida la UI. Cada sesión tiene su token de cancelación.

**Exportación de logs.** `export_container_logs` recoge los logs en modo no-follow
con `collect_logs`, con `tail` por defecto 10 000 y tope duro de 100 000 líneas.
El archivo se escribe en la carpeta de Descargas del sistema (`download_dir` de
Tauri) con nombre saneado y `create_new` para no sobrescribir; el frontend no
elige la ruta. Tampoco se llama a ningún shell del host.

**Stats.** Métricas por contenedor visible. Cada sesión abre su propio cliente,
de modo que una sesión lenta no arrastra a las demás. Hay throttle de 1 s entre
muestras.

**Terminal.** `exec` con TTY y soporte de resize. La entrada va por el canal de
la sesión; la salida se emite al frontend como datos crudos para xterm.js.

**Pull.** Descarga de imagen con progreso incremental y cancelación por token.

## Frontend

- **Stores**: estado con runes de Svelte 5. Cada dominio (contenedores, imágenes,
  volúmenes, redes, daemon) tiene su store; las pantallas leen y escriben ahí, no
  en variables locales.
- **Canales**: los streams llegan por `ipc::Channel` de Tauri. El store se
  suscribe al abrir la vista y se da de baja al cerrarla.
- **Debounce**: los eventos del daemon se agrupan con 120 ms de retardo antes de
  recargar, para que un `compose up` no dispare una recarga por contenedor.
- **Polling de respaldo**: auto-refresco configurable en Ajustes entre 30 s (por
  defecto), 1, 2 y 5 minutos, para recuperar eventos perdidos. No se refresca si
  la ventana no está visible; si el daemon está caído, se reintenta cada 10 s.
- **Router**: por hash. Rutas `#/containers`, `#/images`, `#/volumes`,
  `#/networks`, `#/settings`, `#/about`. Detalle en `#/containers/<id>/<tab>`,
  `#/images/<id>`, `#/volumes/<name>` y `#/networks/<name>`.
- **Tokens**: `lib/styles` define color, espaciado, radios y tipografía. Los
  componentes usan variables, no valores sueltos.
- **Atajos**: `Ctrl+K` abre la búsqueda, `Ctrl+R` refresca, `?` abre la ayuda,
  `1`/`2`/`3`/`4` cambian de sección y `Escape` cierra el diálogo o el panel
  abierto.

## Almacenamiento y limpieza

La sección **Almacenamiento** de Ajustes llama a `system_df`, que consulta
`GET /system/df` en bollard y devuelve el total, lo reclamable y el número de
elementos de imágenes, contenedores, volúmenes y caché de build. Se carga al
entrar en Ajustes o al pulsar Refrescar, sin polling automático.

El diálogo de limpieza llama a `system_prune` solo con las categorías marcadas:
contenedores detenidos, redes sin usar y caché de build. Imágenes y volúmenes
conservan sus propios flujos de prune en sus secciones. Si todas las categorías
pedidas fallan, el comando devuelve el error; si solo falla alguna, devuelve el
resultado parcial con avisos.

## Bandeja

`tray.rs` registra el icono y su menú: Abrir panel, Contenedores, Imágenes,
Volúmenes, Actualizar, Iniciar/Detener motor y Salir.

El menú no ejecuta lógica propia: emite eventos y el frontend actúa.

- `tray://navigate` con la sección pedida.
- `tray://refresh` para recargar.
- `tray://error` si la acción falló.

Con bandeja presente, cerrar la ventana la oculta y el proceso sigue vivo. Sin
bandeja, cerrar termina la app. El plugin `tauri-plugin-single-instance` está
registrado; en Linux la reutilización de la ventana no está garantizada y una
segunda ejecución puede abrir otra ventana (limitación conocida).

## CLI

`cli.rs` atiende el modo consola sin levantar la ventana:

| Flag | Salida |
|---|---|
| `--status` | Estado del daemon y del motor. |
| `--containers` | Lista de contenedores. |
| `--images` | Lista de imágenes. |
| `--volumes` | Lista de volúmenes. |
| `--help` | Uso y flags disponibles. |

## Persistencia

No hay archivo de ajustes. Las preferencias viven en `localStorage` del WebView:

- tema.
- movimiento reducido.
- transparencia.
- contraste.
- shell por defecto de la terminal.
- tamaño de buffer de la terminal: 10k, 50k o 100k líneas.
- auto-refresco (`cinnamon-docker.refreshInterval`): 30 s por defecto; 30 s,
  1, 2 o 5 min.

El backend no guarda preferencias. Si el `localStorage` se borra, la app vuelve a
los valores por defecto sin perder nada de Docker.

## Seguridad

- **Sin shell del host.** Ningún comando se construye concatenando texto y
  pasándolo a `sh -c` en la máquina anfitriona. Las llamadas a bollard son
  llamadas de API, no líneas de shell.
- **Terminal dentro del contenedor.** La terminal abre un `exec` con TTY en el
  contenedor elegido. Lo que se escribe se ejecuta allí, con los permisos del
  proceso del contenedor, no en el host.
- **Confirmaciones.** Las acciones destructivas piden confirmación explícita
  antes de ejecutarse.
- **TLS rechazado.** No se acepta una conexión cifrada a medias: si la
  configuración pide TLS, la app falla en vez de ignorarlo.

## Invariantes

1. **No bloquear la UI.** Todo lo que habla con el daemon es asíncrono. El
   frontend nunca espera una respuesta de Docker en el hilo de pintado.
2. **No polling agresivo.** El estado se refresca por eventos con debounce y por
   un respaldo configurable (30 s por defecto, hasta 5 min). No hay bucles de
   sondeo cortos.
3. **No acoplamiento a compose.** La app funciona con contenedores sueltos. El
   compose sólo se usa para las acciones que lo piden; nada asume que el stack
   existe.
4. **Cerrar streams al desmontar.** Cada vista que abre una sesión la cancela al
   salir. Una sesión huérfana ocupa cupo del registro.
5. **El límite de sesiones es duro.** Al llegar a 64, abrir otra falla con error,
   no espera.
6. **Cancelar terminal no es matar.** Se envía Ctrl+C y se deja que el proceso
   del contenedor decida.

## Límites conocidos

- **Files fuera de v1.** No hay explorador de archivos del contenedor.
- **TLS y contextos no soportados.** Sólo `DOCKER_HOST` directo; no se leen
  contextos de `docker context`.
- **Registros privados no soportados.** El pull no lleva credenciales propias; un
  401 pide `docker login` hecho por el usuario.
- **Motor sólo Linux.** En macOS y Windows se usa Docker Desktop.
- **Probado sólo en Linux.** La bandeja con menú es la de Linux.

## Puntos de extensión

**Nuevo comando.** Añadir la función en `docker/<área>.rs`, registrarla en
`commands/<área>.rs`, declararla en el `invoke_handler` de `lib.rs` y envolverla
en `lib/api`.

**Nueva pantalla.** Crear el componente en `lib/screens`, añadir la ruta en
`lib/router` y, si aparece en el menú, la entrada correspondiente.

**Nuevo stream.** Añadir la función en `docker/streams.rs` con su
`CancellationToken`, registrarla en `SessionRegistry` y exponer el comando en
`commands/streams.rs`. En el frontend, abrir el `ipc::Channel` al montar y
cancelar la sesión al desmontar.

**Nuevo ajuste.** Añadir la clave al store de preferencias, leerla al arrancar,
escribirla al cambiar y consumirla donde corresponda. Si afecta a una sesión
abierta, reiniciarla para aplicar el cambio.
