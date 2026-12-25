# Cómo publicar una versión

1. Cambia el número de versión en `package.json`, `src-tauri/tauri.conf.json` y `Cargo.toml` (un test comprueba que coinciden)
   y ejecuta `npm install` y `cargo check` para actualizar los archivos `lock`.
2. Escribe las novedades en `docs/releases/<versión>.md` y llévalo todo a `main` con un pull request.
3. En GitHub, abre **Actions → Release → Run workflow** con la rama `main`. Pasa todas las pruebas y deja un **borrador** con el
   instalador en Releases.
4. Descarga ese instalador y pruébalo en una máquina virtual con instantánea: instalar, aplicar, reiniciar, deshacer y
   desinstalar.
5. Si todo va bien, edita el borrador y pulsa **Publish release**.

**Al publicar, se ofrece a todos los que abran WinClean con la comprobación activada.** Si marcas «Set as a pre-release»
no se ofrece a nadie: sirve para que la prueben antes unos pocos con el enlace.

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

Quien publica versiones puede instalar programas como administrador en el PC de todos los usuarios. Todas esas cuentas deben tener
la verificación en dos pasos. Conviene activar también **Settings → General → Releases → Enable release immutability**, para que
nadie pueda cambiar el archivo de una versión ya publicada.

Las copias instaladas buscan las versiones en el repositorio que las compiló. Si se cambia de nombre o de cuenta, GitHub redirige
las peticiones mientras nadie cree otro repositorio con el nombre antiguo.

## La web

Está en `site/index.html`, con los dos idiomas en el mismo archivo: `[[español||English]]`. Se abre en inglés; el español queda en `/es/`. `npm run site` la genera en
`dist-site/` con la lista de ajustes del catálogo y la interfaz real con datos simulados como demostración. El texto de la versión sale
de `package.json` y el botón de descarga busca solo el instalador más nuevo.

Se publica sola al llegar un cambio a `main`. Hace falta activarlo una vez en **Settings → Pages → Source: GitHub Actions**.
La letra es Mona Sans, con licencia SIL OFL (`site/font/LICENSE.txt`).

## El logo

El original es `src-tauri/icons/icon.svg`. Si cambia, `npm run icons` rehace los iconos de la app, del instalador y de la web, y
`npm run readme-images` las capturas. La marca pequeña de la barra de título está dibujada en `src/main.ts` y `site/index.html`.
