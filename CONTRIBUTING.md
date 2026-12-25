# Contributing · Contribuir

[English](#english) · [Español](#español)

## English

You do not need to know Rust to help:

- **Try it** on a real PC or a virtual machine and [say what works and what does not](../../issues/new/choose). This is what the
  project needs most.
- **Suggest a setting** with the Microsoft page that documents it.
- **Improve the texts** in `src/i18n.ts` and in the catalog.

### Set it up

You need [Node 22](https://nodejs.org) and [Rust](https://rustup.rs). On Windows, also the C++ Build Tools.

| Command | What it does |
|---|---|
| `npm ci` | Installs the packages |
| `npm run tauri dev` | Opens the app. Without administrator rights it only looks |
| `npm run demo` | The interface in your browser with a simulated PC. Works on any system |
| `cargo test --workspace` | The tests. They do not change your PC |

Do **not** run the tests marked `--ignored` on your own PC: they really apply every setting and delete temporary files. CI runs them on a throwaway machine.

### Add a setting

1. Add an entry to `crates/winclean-core/src/catalog.rs`, copying a similar one.
2. Fill in both languages: what it does, **what is lost** and the exact Microsoft page.
3. Use `any_edition: true` only if that page does not limit it to Pro, Enterprise or Education.
4. Run `npm run generate` to update the public list, then `cargo fmt --all` and `cargo test --workspace`.

What does not go in: anything that touches Defender, the firewall, Windows Update, SmartScreen, UAC or WebView2; anything
without official documentation; scripts or commands; anything else that connects to the internet (only the updater does); and performance promises.

### Send it

Fork, make a branch and open a pull request against `main`. CI must be green. Small pull requests get reviewed sooner. By
contributing, you agree to publish your work under the [MIT licence](LICENSE).

## Español

No hace falta saber Rust para ayudar:

- **Pruébalo** en un PC real o en una máquina virtual y [cuenta qué funciona y qué no](../../issues/new/choose). Es lo que más
  necesita el proyecto.
- **Propón un ajuste** con la página de Microsoft que lo documenta.
- **Mejora los textos** en `src/i18n.ts` y en el catálogo.

### Prepáralo

Necesitas [Node 22](https://nodejs.org) y [Rust](https://rustup.rs). En Windows, también las C++ Build Tools.

| Comando | Qué hace |
|---|---|
| `npm ci` | Instala los paquetes |
| `npm run tauri dev` | Abre la app. Sin permisos de administrador solo mira |
| `npm run demo` | La interfaz en el navegador con un PC simulado. Sirve en cualquier sistema |
| `cargo test --workspace` | Los tests. No cambian tu PC |

**No** ejecutes en tu PC los tests marcados con `--ignored`: aplican los ajustes de verdad y borran archivos temporales. La CI los pasa en una máquina
de usar y tirar.

### Añade un ajuste

1. Añade una entrada en `crates/winclean-core/src/catalog.rs` copiando una parecida.
2. Rellena los dos idiomas: qué hace, **qué se pierde** y la página exacta de Microsoft.
3. Pon `any_edition: true` solo si esa página no lo limita a Pro, Enterprise o Education.
4. Ejecuta `npm run generate` para actualizar la lista pública, y después `cargo fmt --all` y `cargo test --workspace`.

Lo que no entra: nada que toque Defender, el cortafuegos, Windows Update, SmartScreen, UAC o WebView2; nada sin documentación
oficial; scripts o comandos; nada más que se conecte a internet (solo lo hace el actualizador); ni promesas de rendimiento.

### Envíalo

Haz un fork, crea una rama y abre un pull request contra `main`. La CI tiene que estar en verde. Los cambios pequeños se
revisan antes. Al contribuir aceptas publicar tu trabajo con la [licencia MIT](LICENSE).
