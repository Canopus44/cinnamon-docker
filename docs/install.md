# Instalación

Guía de instalación de `cinnamon-docker` 0.5.0 en Linux. Para el resumen corto,
ver [README.md](../README.md).

## 1. Dependencias

Necesitas Node.js, npm, Rust y las bibliotecas de WebKitGTK que usa Tauri.

Arch:

```bash
sudo pacman -S --needed webkit2gtk-4.1 gtk3 libayatana-appindicator \
  librsvg patchelf nodejs npm rust
```

Debian y Ubuntu:

```bash
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev \
  patchelf libgtk-3-dev build-essential curl
```

Instala también Docker con el plugin Compose v2 si vas a usar la app contra un
daemon local. Comprueba:

```bash
docker --version
docker compose version
```

## 2. Clonar e instalar dependencias de Node

```bash
git clone https://github.com/Canopus44/cinnamon-docker.git
cd cinnamon-docker
npm install
```

## 3. Desarrollo

```bash
npm run tauri dev
```

Esto compila el backend Rust, arranca Vite y abre la ventana. El puerto de
desarrollo es el 1420.

## 4. Build de producción

```bash
npm run tauri build
```

Los paquetes quedan en:

```
src-tauri/target/release/bundle/
```

Ahí están el `.deb` y el AppImage. Instala el `.deb` con el gestor de paquetes o
ejecuta el AppImage directamente.

## 5. Instalación con `install.sh`

El script instala bajo `PREFIX`. Por defecto usa el prefijo de usuario, así que
no necesita root:

```bash
./install.sh
```

Para instalar en el sistema:

```bash
sudo env PREFIX=/usr/local ./install.sh
```

`PREFIX` cambia la raíz de todo lo instalado. El script no compila: ejecuta
`npm run tauri build` antes.

Si instalas fuera de las rutas habituales, asegúrate de que el binario esté en el
`PATH`.

## 6. Checks antes de enviar cambios

```bash
npm run check
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

`npm run check` valida tipos y plantillas de Svelte; `npm run build` valida el
empaquetado del frontend.

## 7. Docker sin sudo

La app habla con el daemon por el socket. Para no necesitar `sudo` en cada
operación:

```bash
sudo usermod -aG docker "$USER"
```

Cierra sesión y vuelve a entrar para que el grupo se aplique.

El botón de motor usa `pkexec` para `systemctl`, porque arrancar y parar el
servicio es una operación de sistema. Con el usuario en el grupo `docker`, el
resto de acciones no pide contraseña.

## 8. Autostart opcional

La app no trae arranque automático propio. Si lo quieres, crea un `.desktop` en
`~/.config/autostart` con `Exec` apuntando a la ruta absoluta del binario:

```bash
mkdir -p ~/.config/autostart
```

```ini
[Desktop Entry]
Type=Application
Name=Cinnamon Docker
Exec=/home/TU_USUARIO/.local/bin/cinnamon-docker
X-GNOME-Autostart-enabled=true
```

Sustituye la ruta por la real. Con bandeja disponible, cerrar la ventana la deja
oculta y el proceso sigue vivo.

## 9. Desinstalación

Borra el binario y los archivos que haya dejado `install.sh` bajo el `PREFIX` que
usaste, y elimina las preferencias del WebView. La app no guarda ajustes en
disco: tema, movimiento, transparencia, contraste, shell
(`cinnamon-docker.shell`), buffer (`cinnamon-docker.logBuffer`: 10k, 50k o 100k líneas)
y auto-refresco (`cinnamon-docker.refreshInterval`: 30 s, 1, 2 o 5 min; 30 s por
defecto) viven en `localStorage`, así que desaparecen al borrar los datos del
WebView.

Desinstalar no toca Docker, contenedores, imágenes ni volúmenes. La app no los
crea y el script tampoco los borra.

## 10. Problemas

Fallos de socket, bandeja, motor, WebKitGTK o Wayland: ver
[troubleshooting.md](troubleshooting.md). Módulos, streams y puntos de extensión
en [architecture.md](architecture.md).
