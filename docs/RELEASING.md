# Cómo publicar una versión

1. Cambia el número de versión en `package.json`, `src-tauri/tauri.conf.json` y `Cargo.toml` (un test comprueba que coinciden)
   y ejecuta `npm install` y `cargo check` para actualizar los archivos `lock`.
2. Escribe las novedades en `docs/releases/<versión>.md` y llévalo todo a `main` con un pull request.
3. En GitHub, abre **Actions → Release → Run workflow** con la rama `main`. Pasa todas las pruebas y deja un **borrador** con el
   instalador en Releases.
4. Descarga ese instalador y pruébalo en una máquina virtual con instantánea: instalar, aplicar, reiniciar, deshacer y
   desinstalar.
5. Si todo va bien, edita el borrador, quita «Set as a pre-release» si ya es una versión estable y pulsa **Publish release**.

No sustituyas nunca el archivo de una versión publicada: saca otra versión.

## winget

Hace falta una versión publicada y estable. En un PC con Windows:

```powershell
winget install wingetcreate
```

```powershell
wingetcreate new https://github.com/<cuenta>/WinClean/releases/download/v0.1.0/WinClean-Setup.exe
```

El asistente pregunta los datos y abre el pull request en el catálogo de Microsoft. Para las siguientes versiones se usa
`wingetcreate update`.

## Si el proyecto cambia de manos

Conviene que haya al menos dos personas con permiso de escritura en el repositorio. Todo lo necesario para compilar y publicar
está aquí: no hay contraseñas ni servidores aparte.
