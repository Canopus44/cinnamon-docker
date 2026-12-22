# Problemas frecuentes

## El daemon está apagado

Si la app muestra el daemon como desconectado, comprueba el servicio:

```bash
systemctl is-active docker
```

Enciéndelo desde la app con el botón de motor, o a mano:

```bash
sudo systemctl start docker.socket docker
```

El orden importa: primero el socket, después el servicio. Al detener, al revés.

Si `docker.service` está parado pero `docker.socket` sigue activo, cualquier
consulta al socket reactiva el servicio. Por eso la app detiene ambos.

## `permission denied` en `/var/run/docker.sock`

El usuario tiene que estar en el grupo `docker`:

```bash
sudo usermod -aG docker "$USER"
```

Cierra sesión y vuelve a entrar. `newgrp docker` aplica el grupo sólo en la
terminal actual y no arregla una sesión gráfica ya abierta.

Comprueba el resultado:

```bash
docker ps
```

Si sigue fallando, revisa el propietario del socket y los permisos del servicio.

## Falta WebKitGTK y la app no arranca

Tauri necesita WebKitGTK 4.1. Si el binario falla al iniciar con un error de
biblioteca compartida:

```bash
ldd $(which cinnamon-docker) | grep "not found"
```

En Arch:

```bash
sudo pacman -S webkit2gtk-4.1 gtk3 librsvg
```

En Debian y Ubuntu:

```bash
sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libgtk-3-dev
```

## No aparece el icono de la bandeja

La bandeja necesita `libayatana-appindicator` y un escritorio que la soporte.

En Arch:

```bash
sudo pacman -S libayatana-appindicator
```

En Debian y Ubuntu:

```bash
sudo apt install libappindicator3-dev
```

Si la biblioteca está pero el icono no sale, el escritorio puede no tener
soporte de bandeja. En GNOME hace falta una extensión de AppIndicator. En
escritorios sin bandeja, cerrar la ventana termina la app en vez de ocultarla.

## Ventana vacía o problemas de render en Wayland

La app funciona en Wayland, pero algunos compositores dan problemas con WebKitGTK.
Si la ventana sale en blanco o el render falla, fuerza X11:

```bash
GDK_BACKEND=x11 cinnamon-docker
```

Si con X11 funciona, el problema está en la ruta Wayland del compositor. Revisa
también que las bibliotecas de GTK y WebKitGTK estén completas.

## El pull de una imagen privada falla con 401

La app no gestiona credenciales de registros privados. Un 401 significa que el
daemon no tiene sesión iniciada en ese registro. Haz login con el CLI y vuelve a
intentar:

```bash
docker login
```

El daemon guarda las credenciales y el pull posterior las usa.

## `DOCKER_HOST` con TLS o contextos

TLS no está soportado y se rechaza a propósito. La app falla si encuentra
`DOCKER_TLS_VERIFY`, `DOCKER_CERT_PATH` o un `DOCKER_HOST` con `https://`.

Tampoco se leen los contextos de `docker context`. La app usa `DOCKER_HOST`
directo o el socket por defecto.

Para conectar sin cifrar:

```bash
export DOCKER_HOST=unix:///var/run/docker.sock
```

Para un daemon remoto sin TLS:

```bash
export DOCKER_HOST=tcp://192.168.1.10:2375
```

## No hay pestaña Files

La pestaña de archivos no existe en esta versión: el explorador de archivos del
contenedor está fuera del alcance de v1. Usa la terminal o el CLI:

```bash
docker exec -it <contenedor> sh
```

## Los logs no abren

- El contenedor tiene que existir y estar arrancado. Un contenedor parado no
  produce logs en vivo.
- Si el contenedor se reinicia en bucle, los logs llegan pero se cortan.
- Si el registro está vacío, el contenedor no escribió nada en stdout ni stderr.

Prueba desde el CLI para separar un fallo de la app de un fallo del contenedor:

```bash
docker logs --tail 100 <contenedor>
```

## La exportación de logs falla

La exportación escribe el archivo en la carpeta de Descargas del usuario. Si la
app muestra "No se pudo localizar la carpeta de Descargas", revisa que tu
escritorio tenga una carpeta de Descargas configurada:

```bash
xdg-user-dir DOWNLOAD
```

La exportación no guarda el historial completo: incluye hasta el buffer
configurado en Ajustes (10k, 50k o 100k líneas, con tope de 100 000). Si el
contenedor no escribió nada en stdout ni stderr, el archivo puede quedar vacío.

## No se puede eliminar una red

Docker no permite eliminar una red que tiene contenedores conectados. La app
muestra el conflicto y pide desconectarlos antes. Abre el detalle de la red,
desconecta los contenedores (marca Forzar si siguen en ejecución) y vuelve a
intentar la eliminación.

## La terminal no abre o se cierra al escribir

La terminal abre un `exec` con TTY dentro del contenedor. Fallos habituales:

- **Contenedor parado**: no hay proceso donde hacer `exec`. Arráncalo primero.
- **Sin shell**: imágenes `distroless` o mínimas no traen `sh`. No hay nada que
  ejecutar; usa otra imagen o un contenedor de depuración.
- **Se cierra al escribir**: el proceso del contenedor terminó o el canal de
  entrada dejó de aceptar datos. La escritura espera como máximo 2 s; pasado ese
  plazo la sesión se da por muerta.
- **Ctrl+C**: cancelar envía el byte `0x03` al proceso. Si el proceso no atiende
  señales, no se detiene.

Comprueba que el contenedor tiene shell:

```bash
docker exec <contenedor> sh -c "echo ok"
```

## El puerto 1420 está ocupado en desarrollo

`npm run tauri dev` usa el puerto 1420. Si ya hay un Vite corriendo:

```bash
ss -ltnp | grep 1420
```

Cierra el proceso que lo ocupa y vuelve a lanzar. También puede ser una instancia
anterior de la app que no terminó.

## La app consume mucha RAM

El WebView y la terminal pesan. Cada sesión de terminal y cada buffer de scroll
suman. Si notas consumo alto:

- Baja el buffer de la terminal en ajustes: 10k líneas en vez de 50k o 100k.
- Cierra las pestañas de detalle que no uses; cada una mantiene su sesión.
- Cierra la ventana si no la necesitas: con bandeja sigue viva, así que usa
  Salir para terminar el proceso.

Si el consumo aparece sólo con muchas sesiones abiertas, el límite de 64
sesiones del registro es el techo; por debajo de eso el consumo depende del
tamaño de los buffers.

## Nada de lo anterior lo resuelve

Comprueba primero si el fallo es de la app o del daemon:

```bash
docker ps
cinnamon-docker --status
```

Si `docker ps` falla, el problema es Docker y no la app. Si `docker ps` funciona y
la app no, revisa el mensaje de error que muestra la interfaz y el estado de la
conexión en la barra superior.
