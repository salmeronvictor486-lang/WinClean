# WinClean

[Español](#español) · [English](#english)

## Español

App de escritorio para Windows 11 y Windows 10 (desde la compilación 19041) con un panel para
desactivar telemetría, funciones de IA, publicidad y apps innecesarias.

> **En desarrollo.** Esta versión es solo el esqueleto: muestra la interfaz y datos básicos del
> sistema. Todavía **no cambia nada** en Windows.

**Principios**

- Cada ajuste se podrá deshacer: se guarda el valor anterior exacto antes de cambiarlo.
- Antes de aplicar se muestra qué va a cambiar.
- Solo se ejecutan operaciones del catálogo incluido en la app.
- Nunca se desactivan Defender, el cortafuegos, Windows Update, SmartScreen, UAC ni WebView2.
- WinClean no tiene telemetría ni código que se conecte a internet. El instalador sí puede
  descargar WebView2 de Microsoft si falta en el equipo.

**Avisos**

- La app pide permisos de administrador.
- El instalador no está firmado, así que SmartScreen puede avisar al abrirlo.
- Pruébala primero en una máquina virtual con instantánea.

**Desarrollo**: necesitas Node 22, Rust y, en Windows, las Build Tools de C++.

```bash
npm ci
npm run tauri dev
```

El plan del proyecto está en [docs/PLAN.md](docs/PLAN.md).

## English

Desktop app for Windows 11 and Windows 10 (build 19041 or later) with a panel to switch off
telemetry, AI features, ads and unneeded apps.

> **Work in progress.** This version is only the skeleton: it shows the interface and basic system
> information. It does **not change anything** in Windows yet.

**Principles**

- Every setting will be reversible: the exact previous value is saved before changing it.
- You see what is going to change before applying it.
- Only operations from the catalog built into the app are ever run.
- Defender, the firewall, Windows Update, SmartScreen, UAC and WebView2 are never disabled.
- WinClean has no telemetry and no code that connects to the internet. The installer may download
  WebView2 from Microsoft if the computer does not have it.

**Warnings**

- The app asks for administrator rights.
- The installer is not signed, so SmartScreen may show a warning.
- Try it first in a virtual machine with a snapshot.

**Development**: you need Node 22, Rust and, on Windows, the C++ Build Tools.

```bash
npm ci
npm run tauri dev
```

The project plan (in Spanish) is in [docs/PLAN.md](docs/PLAN.md).

## License

[MIT](LICENSE)
