<p align="center"><a href="README.md">English</a> · <b>Español</b></p>

<img alt="WinClean: limpia Windows a tu manera y ve cada cambio antes de aplicarlo" src="docs/readme/cover-es.webp" width="100%">

<p align="center">
  <b>Menos telemetría, menos anuncios y ninguna sorpresa.</b><br>
  Un panel de control para Windows 11 y 10 que explica cada cambio<br>antes de hacerlo y recuerda cómo deshacerlo.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>3 niveles</h3>o elige cada<br>ajuste a mano</td>
    <td align="center" width="25%"><h3>Revisas antes</h3>ahora, después, riesgo<br>y qué pierdes</td>
    <td align="center" width="25%"><h3>6 protecciones</h3>que ningún nivel<br>toca nunca</td>
    <td align="center" width="25%"><h3>0 telemetría</h3>sin cuenta, sin anuncios,<br>sin enviar nada</td>
  </tr>
</table>

<p align="center">
  <a href="../../actions/workflows/ci.yml"><img alt="CI" src="../../actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Windows 10 | 11" src="https://img.shields.io/badge/Windows-10_%7C_11-3d3d44?labelColor=17191a">
  <img alt="Rust + Tauri 2" src="https://img.shields.io/badge/Rust-Tauri_2-3d3d44?labelColor=17191a">
  <a href="LICENSE"><img alt="MIT" src="https://img.shields.io/badge/licencia-MIT-3d3d44?labelColor=17191a"></a>
  <img alt="Estado: en desarrollo" src="https://img.shields.io/badge/estado-en_desarrollo-9fe3d6?labelColor=17191a">
</p>

> [!IMPORTANT]
> **WinClean está en desarrollo y todavía no hay versión para descargar.** Ya aplica y deshace
> [10 ajustes](docs/SETTINGS.md), pero falta probarlo en equipos reales. En [Estado](#estado) ves exactamente qué está listo.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/home-dark-es.webp">
  <img alt="Pantalla de inicio de WinClean: Básico, Intermedio, Máximo y Manual, con lo que incluye cada uno" src="docs/readme/home-light-es.webp" width="100%">
</picture>

<sub>Las imágenes muestran los ajustes reales en un equipo simulado.</sub>

## Instalar

### Con el instalador (recomendado)

1. Descarga **`WinClean-Setup.exe`** desde [Releases](../../releases).
2. Haz doble clic. Si SmartScreen avisa, elige **Más información → Ejecutar de todas formas**: el instalador aún no está firmado.
3. Acepta el permiso de administrador y sigue los pasos.
4. Abre **WinClean** desde el menú Inicio.

Para quitarlo: **Configuración → Aplicaciones → Aplicaciones instaladas → WinClean → Desinstalar**.

> [!NOTE]
> La primera versión todavía no ha salido, así que Releases está vacío.

<details>
<summary><b>Con comandos, paso a paso</b></summary>

Primero descarga `WinClean-Setup.exe` como en el paso 1. Después abre el menú Inicio, escribe **PowerShell** y pulsa Intro.
Copia cada comando, pégalo con el botón derecho y pulsa Intro.

**1. Ve a tu carpeta de Descargas**

```powershell
cd $HOME\Downloads
```

**2. Instala sin ventanas que ir aceptando.** Windows te pedirá permiso: acéptalo.

```powershell
Start-Process .\WinClean-Setup.exe -ArgumentList "/S" -Wait
```

**3. Abre WinClean**

```powershell
Start-Process "$env:ProgramFiles\WinClean\winclean.exe"
```

**Para desinstalarlo**

```powershell
Start-Process "$env:ProgramFiles\WinClean\uninstall.exe" -ArgumentList "/S" -Wait
```

Si dice que no encuentra el archivo, comprueba que está en Descargas y que se llama exactamente `WinClean-Setup.exe`. Nadie
de este proyecto te pedirá pegar un comando que descargue algo y lo ejecute de golpe.
</details>

## Elige hasta dónde llegar

| | Qué incluye | Riesgo |
|---|---|---|
| **Básico** | Publicidad, sugerencias y telemetría opcional | Solo bajo |
| **Intermedio** | Básico, más widgets e IA en Paint. Llegarán Copilot y apps preinstaladas | Hasta medio |
| **Máximo** | De momento, lo mismo que Intermedio. Llegarán arranque, servicios y efectos visuales | Hasta alto |
| **Manual** | Solo lo que apagues tú | Se ve en cada ajuste |

¿Es tu primera vez? Empieza por Básico. Siempre puedes volver a por más. La lista completa, con la clave exacta y su fuente,
está en [Ajustes](docs/SETTINGS.md).

## Lo ves todo antes de que pase

<img alt="Pantalla de revisión: cada cambio muestra el valor actual, el nuevo, qué se pierde y su riesgo" src="docs/readme/review-es.webp" width="100%">

Todos los niveles terminan en esta pantalla. Cada línea dice qué tienes ahora, qué tendrás, qué pierdes y qué riesgo hay.
Desmarca lo que quieras conservar. **Lo que no se puede deshacer nunca sale marcado.**

## O decide uno a uno

<img alt="Modo manual: la página de Privacidad con un interruptor por ajuste" src="docs/readme/manual-es.webp" width="100%">

Apaga lo que quieras en cada categoría. Solo estás haciendo una lista: nada se aplica hasta que la revisas.

## Cómo funciona deshacer

```mermaid
flowchart LR
  A[Eliges] --> B[Revisas] --> C[Se guarda el<br>valor actual] --> D[Se aplica]
  D -. Deshacer .-> E[Vuelve el valor<br>anterior exacto]
```

El valor anterior se guarda **antes** de cada cambio. Si no se puede guardar, el cambio no se hace. También puedes crear
primero un punto de restauración de Windows.

- **Para deshacer:** abre **Cambios activos** y pulsa **Deshacer** en un ajuste, o **Deshacer todo**.
- **Antes de desinstalar WinClean**, deshaz lo que no quieras conservar: desinstalar no deshace nada. El desinstalador te avisa.

## Lo que nunca va a tocar

Microsoft Defender · Firewall de Windows · Windows Update · SmartScreen · UAC · WebView2

No hay ningún interruptor escondido para esto. Un PC un poco más ligero no compensa uno menos seguro.

## Lo que Windows no permite

Muchas herramientas prometen apagarlo todo. Según la propia documentación de Microsoft, no es posible:

| | El límite real |
|---|---|
| **Telemetría** | Home y Pro siempre envían los datos «obligatorios». Solo Enterprise, Education y Server pueden apagarla. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system) |
| **Copilot** | La antigua política para desactivarlo está obsoleta y no cubre la app nueva. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| **Windows Home** | Microsoft documenta estos ajustes para Pro, Enterprise y Education. En Home puede que no tengan efecto, así que WinClean los avisa y no los marca. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy) |
| **Recall** | La política figura para Pro, Enterprise y Education, no para Home. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |

Si un ajuste no se puede verificar en documentación oficial, no entra.

## Estado

- [x] Interfaz en español e inglés, clara y oscura
- [x] Instalador creado, instalado y arrancado en Windows por la CI
- [x] Motor con copia previa y deshacer, y los primeros 10 ajustes de riesgo bajo
- [x] Niveles y modo manual conectados a ajustes reales, y «Deshacer todo»
- [ ] Copilot, Recall, apps preinstaladas, arranque y servicios, e historial
- [ ] Antes y después: memoria en uso, procesos y programas de arranque
- [ ] Revisión de seguridad y primera versión

La CI usa Windows Server. En cada cambio aplica y deshace todos los ajustes en un registro real y comprueba que queda idéntico. Falta
probarlo en equipos reales con Windows 10 y 11.

## Preguntas

<details>
<summary><b>¿Hará que mi PC vaya más rápido?</b></summary>

Depende de tu PC, así que WinClean no promete nada. Mostrará cifras reales de antes y después para que lo juzgues tú.
</details>

<details>
<summary><b>¿Por qué pide permisos de administrador?</b></summary>

Algunos ajustes afectan a todo el equipo, y Windows solo deja que los cambie un administrador.
</details>

<details>
<summary><b>¿Se conecta a internet?</b></summary>

WinClean no tiene telemetría ni código que se conecte a internet. El instalador puede descargar WebView2, el componente de
Microsoft que dibuja la ventana, si tu equipo no lo tiene.
</details>

## Compílalo tú

Necesitas [Node 22](https://nodejs.org), [Rust](https://rustup.rs) y las C++ Build Tools de Windows.

```bash
npm ci
```

```bash
npm run tauri dev
```

| Carpeta | Qué contiene |
|---|---|
| `src/` | La interfaz, en TypeScript sin frameworks |
| `src-tauri/` | La ventana y las órdenes que puede pedir la interfaz |
| `crates/winclean-core/` | La lógica, separada para poder probarla sin Windows |

Las decisiones de diseño están en el [plan del proyecto](docs/PLAN.md).

## Contribuir

Ideas y errores, en [Issues](../../issues). Para proponer un ajuste, incluye el enlace a la página de Microsoft que lo
documenta.

## Licencia

[MIT](LICENSE). WinClean no está afiliado a Microsoft. Windows, Copilot y Recall son nombres de productos de Microsoft.
