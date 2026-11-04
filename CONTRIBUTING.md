# Contribuir

Gracias por el interés. Antes de abrir un pull request, lee esta guía y ejecuta los checks.

## Checks obligatorios

Todo cambio debe pasar, en este orden:

```sh
npm run check
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

Un PR con cualquier check en rojo no se revisa. Si el cambio toca comportamiento, añade o ajusta pruebas en el mismo PR.

## Estilo

### Frontend

- Svelte 5 con runes (`$state`, `$derived`, `$effect`), no sintaxis de Svelte 4.
- TypeScript estricto. Sin `any` implícito ni `@ts-ignore` sin justificar.
- Componentes pequeños con una responsabilidad clara. La lógica reutilizable va fuera del componente.
- Estilos con los tokens existentes. No introduzcas colores, espaciados o radios en crudo.
- Accesibilidad: HTML semántico, etiquetas en controles, foco visible, navegación por teclado y contraste suficiente.
- Respeta `prefers-reduced-motion`: toda animación nueva debe tener su variante sin movimiento.

### Backend

- Rust estable, `rustfmt` y `clippy` sin avisos.
- Sin `unwrap()` ni `expect()` en rutas de ejecución. Devuelve errores tipados y regístralos.
- Los comandos Tauri validan la entrada y no exponen detalles internos al frontend.

### General

- Comentarios solo para el porqué, nunca para repetir el código.
- Nada de dependencias nuevas sin justificarlo en el PR. Si una función cabe en pocas líneas, escríbela en lugar de añadir un crate o un paquete npm.

## Commits

Conventional Commits:

```
feat: añade prune de volúmenes
fix: corrige resize del terminal al cambiar de pestaña
docs: actualiza requisitos de WebKitGTK
chore: sube bollard a 0.21.1
```

Un commit por cambio lógico. Mensajes en imperativo y en español, igual que el resto del repo.

## Cómo probar con Docker

1. Arranca el daemon y comprueba que responde:

```sh
docker info
```

2. Levanta un entorno de prueba con contenedores en varios estados:

```sh
docker run -d --name prueba-nginx nginx:alpine
docker run -d --name prueba-pausa alpine sleep 3600
docker pause prueba-pausa
```

3. Ejecuta la app en modo desarrollo:

```sh
npm run tauri dev
```

4. Verifica al menos:
   - Lista, búsqueda, filtros y agrupación.
   - Iniciar, detener, reiniciar, pausar y reanudar.
   - Eliminar con y sin volúmenes anónimos.
   - Logs con follow, búsqueda y timestamps.
   - Terminal con `bash` y con `sh`.
   - Stats con datos y con el contenedor detenido.
   - Pull de una imagen y ejecución desde imagen.
   - Crear, inspeccionar y eliminar volúmenes, incluido el aviso de uso.
   - CLI: `--status`, `--containers`, `--images`, `--volumes` y `--help`.
   - Temas claro, oscuro y sistema, además de movimiento reducido.

5. Limpia el entorno:

```sh
docker rm -f prueba-nginx prueba-pausa
```

Prueba también el caso de daemon detenido y el de `DOCKER_HOST` apuntando a un socket inexistente.

## Compatibilidad

- No rompas el arranque en Linux ni la compilación en macOS y Windows. Si no puedes probar una plataforma, dilo en el PR.
- Mantén el formato de las salidas de la CLI y los códigos de salida. Son interfaz pública.
- Los cambios de comportamiento destructivo necesitan confirmación explícita en la UI.
- No cambies la ubicación de las preferencias en `localStorage` sin migración.
- La app no debe requerir permisos nuevos ni telemetría.

## Pull requests

- Describe el problema, la solución y cómo lo probaste.
- Incluye capturas si cambia la interfaz.
- Mantén el diff acotado. Un PR grande se divide.
- Actualiza `README.md` o `docs/` si el cambio afecta a uso, requisitos o arquitectura.
