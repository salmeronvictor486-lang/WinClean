<p align="center"><a href="README.md">English</a> · <b>Español</b></p>

<img alt="WinClean: limpia Windows a tu manera y ve cada cambio antes de aplicarlo" src="docs/readme/cover-es.webp" width="100%">

<p align="center">
  <b>Menos telemetría, menos anuncios y ninguna sorpresa.</b><br>
  Un programa gratis y de código abierto para limpiar y optimizar Windows 11 y 10.<br>Explica cada cambio antes de hacerlo y recuerda cómo deshacerlo.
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
  <img alt="Estado: primera versión de prueba" src="https://img.shields.io/badge/estado-primera_versión_de_prueba-9fe3d6?labelColor=17191a">
</p>

> [!IMPORTANT]
> **WinClean es nuevo.** Aplica y deshace [48 ajustes](docs/SETTINGS.md), todos documentados por Microsoft, pero de momento solo
> han pasado pruebas automáticas en Windows Server. Pruébalo en una máquina virtual o crea antes un punto de restauración.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/home-dark-es.webp">
  <img alt="Pantalla de inicio de WinClean: Básico, Intermedio, Máximo y Manual, con lo que incluye cada uno" src="docs/readme/home-light-es.webp" width="100%">
</picture>

<sub>Las imágenes muestran los ajustes reales en un equipo simulado.</sub>

## Míralo en 30 segundos

<p align="center">
  <a href="docs/video/winclean-es.mp4"><img alt="Vídeo de WinClean: avisos que se barren, los tres niveles, la pantalla de revisión y deshacer" src="docs/video/winclean-es.webp" width="300"></a><br>
  <sub><a href="docs/video/winclean-es.mp4">Verlo con sonido</a></sub>
</p>

## Instalar

### Con el instalador (recomendado)

1. Descarga **`WinClean-Setup.exe`** desde la [última versión](../../releases/latest).
2. Haz doble clic. Si SmartScreen avisa, elige **Más información → Ejecutar de todas formas**: el instalador aún no está firmado.
3. Acepta el permiso de administrador y sigue los pasos.
4. Abre **WinClean** desde el menú Inicio.

Para quitarlo: **Configuración → Aplicaciones → Aplicaciones instaladas → WinClean → Desinstalar**.

**Para actualizar:** WinClean te avisa cuando hay una versión nueva y tú pulsas **Actualizar**. Se conservan tus cambios y su copia
para deshacer. La 0.1.0 todavía no lo tenía: desde ella, descarga una vez el instalador nuevo e instálalo encima.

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
| **Básico** | Publicidad, sugerencias, noticias de Edge y telemetría opcional | Solo bajo |
| **Intermedio** | Básico, más Copilot, IA en Edge, Paint y Bloc de notas, informes de errores, widgets, apps preinstaladas y Edge al encender el PC | Hasta medio |
| **Máximo** | Intermedio, más Recall, voz en línea, «Recomendaciones» de Inicio, apps en segundo plano y animaciones de las ventanas | Hasta alto |
| **Manual** | Solo lo que apagues tú | Se ve en cada ajuste |

¿Es tu primera vez? Empieza por Básico. Siempre puedes volver a por más. La lista completa, con la clave exacta y su fuente,
está en [Ajustes](docs/SETTINGS.md).

## Lo ves todo antes de que pase

<img alt="Pantalla de revisión: cada cambio muestra el valor actual, el nuevo, qué se pierde y su riesgo" src="docs/readme/review-es.webp" width="100%">

Todos los niveles terminan en esta pantalla. Cada línea dice qué tienes ahora, qué tendrás, qué pierdes y qué riesgo hay.
Desmarca lo que quieras conservar. **Las apps y lo que borra datos nunca salen marcados.**

## O decide uno a uno

<img alt="Modo manual: la página de Privacidad con un interruptor por ajuste" src="docs/readme/manual-es.webp" width="100%">

Apaga lo que quieras en cada categoría. Solo estás haciendo una lista: nada se aplica hasta que la revisas.

- **¿Buscas algo concreto?** Pulsa **Ctrl+F** y escribe «Edge», «anuncios» o lo que quieras.
- **¿Otro PC, o Windows recién instalado?** Copia tu lista de cambios como texto y pégala allí. WinClean solo reconoce sus propios
  ajustes, y pasas por la misma revisión.

## Si Windows deshace un cambio, te enteras

Una actualización puede volver a activar algo que apagaste. Al abrirse, WinClean compara cada ajuste con cómo lo dejaste y, si algo ha
cambiado, te lo dice en Inicio para que decidas si lo aplicas otra vez. No se queda en segundo plano ni lo cambia por su cuenta.

## Libera espacio

<img alt="Limpieza: archivos temporales, volcados y papelera, con lo que ocupa cada uno" src="docs/readme/cleanup-es.webp" width="100%">

**Limpieza** calcula cuánto ocupan los archivos temporales, los volcados de fallos y la papelera, y borra solo lo que marques.

- **Esto no se puede deshacer**, así que siempre pregunta antes. De serie solo vienen marcados los temporales.
- Solo borra lo que lleva **más de 7 días** sin cambios. Si un programa está usando algo, esa carpeta se queda entera.
- La papelera es la excepción: si la marcas, se vacía entera.
- No toca los restos de Windows Update ni las versiones anteriores de Windows. Te lleva a Configuración para eso.

## Desinstala sin dejar restos

<img alt="Restos de un programa: carpeta, acceso directo, arranque, registro y datos, cada uno con su casilla" src="docs/readme/uninstall-es.webp" width="100%">

**Desinstalar** enseña todos tus programas con su icono, también los de la Microsoft Store. Al quitar uno se abre su propio desinstalador y,
cuando termina, WinClean busca lo que ha dejado y te pregunta qué borrar.

- **Varios a la vez:** marca los que quieras y se quitan de uno en uno. Puedes saltarte cualquiera.
- **Sin preguntas:** si los programas lo permiten, se quitan sin enseñarte sus pasos.
- **¿Falla su desinstalador?** Puedes quitar el programa a la fuerza. Ves todo lo que tiene antes de tocar nada.
- **¿No sabes cómo se llama?** Abre su ventana y WinClean lo encuentra en la lista. También puedes abrir su carpeta, ver lo que ocupa de
  verdad y copiar la lista entera.
- **Los archivos van a la papelera.** Del registro, los servicios y las tareas programadas se guarda una copia, que puedes devolver
  desde el **Historial**.
- **¿El desinstalador reinicia el PC?** Al volver a abrir WinClean, te ofrece buscar los restos.
- **Tus datos nunca vienen marcados:** partidas, perfiles y configuración aparecen aparte.
- Solo busca donde los programas guardan sus cosas y con su nombre exacto. Si otro programa puede estar usando algo, no lo enseña.
  Puede quedar algún resto sin encontrar, por ejemplo reglas del cortafuegos o controladores.
- No abre nada ajeno como administrador: si el desinstalador necesita permiso, te lo pide Windows.

## Prepáralo para jugar

<img alt="Juegos: hercios de la pantalla, Modo de juego y ajustes para que haya menos trabajo de fondo" src="docs/readme/gaming-es.webp" width="100%">

**Juegos** reúne lo que reduce el trabajo de fondo: grabación de partidas, ahorro de energía por programa, plan Alto rendimiento,
widgets, Edge, apps en segundo plano y animaciones. También te avisa si tu pantalla va a menos hercios de los que puede.

Todo se revisa antes y se puede deshacer, incluido el plan de energía exacto que tenías. No prometemos más FPS: depende de tu PC y
del juego. Y no apagamos protecciones de Windows a cambio de rendimiento.

## Cómo funciona deshacer

```mermaid
flowchart LR
  A[Eliges] --> B[Revisas] --> C[Se guarda el<br>valor actual] --> D[Se aplica]
  D -. Deshacer .-> E[Vuelve el valor<br>anterior exacto]
```

El valor anterior se guarda **antes** de cada cambio. Si no se puede guardar, el cambio no se hace. También puedes crear
primero un punto de restauración de Windows.

- **Para deshacer:** abre **Cambios activos** y pulsa **Deshacer** en un ajuste, o **Deshacer todo**.
- **Las apps** se vuelven a instalar, desde el propio Windows o desde la Microsoft Store. Los datos que guardaban en el PC pueden perderse.
- **Limpieza:** lo que borras ahí no vuelve. No pasa por la papelera.
- **Recall:** Windows borra las capturas que ya tengas, y esas no se pueden recuperar.
- **Antes de desinstalar WinClean**, deshaz lo que no quieras conservar: desinstalar no deshace nada. El desinstalador te avisa.

## Cifras reales, sin promesas

<img alt="Antes y después: memoria en uso, procesos abiertos y programas de arranque, con el historial debajo" src="docs/readme/history-es.webp" width="100%">

WinClean mide tu PC justo antes del primer cambio y te enseña al lado las cifras de hoy. Debajo está el historial de todo lo que
has aplicado y deshecho. El ejemplo es de un equipo simulado.

## Lo que nunca va a tocar

Microsoft Defender · Firewall de Windows · Windows Update · SmartScreen · UAC · WebView2

No hay ningún interruptor escondido para esto. Un PC un poco más ligero no compensa uno menos seguro.

## Lo que Windows no permite

Muchas herramientas prometen apagarlo todo. Según la propia documentación de Microsoft, no es posible:

| | El límite real |
|---|---|
| **Telemetría** | Home y Pro siempre envían los datos «obligatorios». Solo Enterprise, Education y Server pueden apagarla. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system) |
| **Copilot** | La antigua política para desactivarlo está obsoleta y no cubre la app nueva, así que WinClean desinstala la app. El Copilot de Edge y Office sigue ahí. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| **Windows Home** | Microsoft documenta la mayoría de estos ajustes solo para Pro, Enterprise y Education. En Home puede que no tengan efecto, así que WinClean lo avisa y no los marca. Los de Edge y las apps no tienen ese límite. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy) |
| **Servicios** | No hemos encontrado ninguna página de Microsoft que recomiende apagar servicios en un PC doméstico, así que WinClean no los toca. |
| **Recall** | La política figura para Pro, Enterprise y Education, no para Home. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |

Si un ajuste no se puede verificar en documentación oficial, no entra.

## Estado

- [x] Interfaz en español e inglés, clara y oscura
- [x] Instalador creado, instalado y arrancado en Windows por la CI
- [x] Motor con copia previa y deshacer, que comprueba cada valor después de escribirlo
- [x] Niveles y modo manual conectados a ajustes reales, y «Deshacer todo»
- [x] Copilot, Recall, apps preinstaladas, arranque, segundo plano, animaciones y juegos: 48 ajustes
- [x] Historial, y antes y después
- [x] Limpieza de archivos temporales, volcados y papelera
- [x] Desinstalador de programas que busca los restos
- [x] Buscador, lista para otro PC, aviso de cambios revertidos y un interruptor para cada programa que arranca con Windows
- [x] Versiones nuevas avisadas e instaladas desde la app
- [ ] Cada ajuste confirmado en Windows 10, 11 Home y 11 Pro reales
- [ ] Instalador firmado, y `winget`

La CI usa Windows Server. En cada cambio aplica y deshace los ajustes del registro en una máquina real y comprueba que todo queda
idéntico, borra archivos temporales de prueba y desinstala una app de prueba. Lo que viene después está en la [hoja de ruta](docs/ROADMAP.md).

## Preguntas

<details>
<summary><b>¿Hará que mi PC vaya más rápido?</b></summary>

Depende de tu PC, así que WinClean no promete nada. Muestra cifras reales de antes y después para que lo juzgues tú.
</details>

<details>
<summary><b>¿Libera memoria RAM, limpia el registro o borra la caché del navegador?</b></summary>

No. Vaciar la memoria a la fuerza obliga a Windows a volver a cargarla, limpiar el registro puede romper programas y la caché del
navegador se borra mejor desde el propio navegador. WinClean solo hace lo que puede explicar con una página de Microsoft.
</details>

<details>
<summary><b>¿Por qué pide permisos de administrador?</b></summary>

Algunos ajustes afectan a todo el equipo, y Windows solo deja que los cambie un administrador.
</details>

<details>
<summary><b>¿Puede apagar los programas que arrancan con Windows?</b></summary>

Sí, en **Arranque y servicios**. WinClean guarda una copia exacta de la entrada antes de quitarla, así que puedes volver a encenderlo ahí o
con «Deshacer todo». Los de la Microsoft Store y los del propio Windows se apagan en la página de Windows, y te la abre. Un programa
puede pedir arrancar otra vez cuando lo abres: lo verás en la lista.
</details>

<details>
<summary><b>¿Se conecta a internet?</b></summary>

Solo para actualizarse. Al abrirse pregunta a GitHub cuál es la última versión, y la descarga si pulsas **Actualizar**. No envía
nada sobre ti ni sobre tu PC, pero GitHub ve tu dirección IP, como cualquier web. Puedes apagar esa comprobación: pulsa el número
de versión, abajo a la izquierda.

No tiene telemetría. El instalador puede descargar WebView2, el componente de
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

No hace falta saber Rust. Lo más útil ahora es **probarlo y [contar qué funciona y qué no](../../issues/new/choose)** en tu versión
de Windows. Para proponer un ajuste, incluye la página de Microsoft que lo documenta.

[Cómo contribuir](CONTRIBUTING.md) · [Hoja de ruta](docs/ROADMAP.md) · [Avisar de un fallo de seguridad](SECURITY.md)

## Licencia

[MIT](LICENSE). WinClean no está afiliado a Microsoft. Windows, Copilot y Recall son nombres de productos de Microsoft.
