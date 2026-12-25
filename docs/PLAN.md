# Plan de WinClean

## Cómo está organizado

| Carpeta | Qué contiene |
|---|---|
| `src/` | Interfaz en TypeScript. Solo muestra datos y envía el `id` de un ajuste. |
| `src-tauri/` | La ventana y las órdenes que la interfaz puede pedir. |
| `crates/winclean-core/` | La lógica: catálogo, motor de deshacer y acceso a Windows. |

La lógica está separada de la ventana para probarla con un registro de Windows simulado, sin
tocar un equipo real.

## Decisiones de seguridad (se implementan a partir de la fase 2)

1. **Catálogo cerrado.** Va compilado dentro de la app. La interfaz nunca envía rutas ni comandos,
   solo un `id`, y Rust rechaza los que no existen.
2. **Primero guardar, luego cambiar.** Antes de escribir se guarda en disco el valor anterior y su
   tipo, o que no existía. Si no se puede guardar, no se aplica.
3. **Copia protegida.** El historial se guarda en `ProgramData`, en una carpeta donde solo pueden
   escribir los administradores. Si no, otro programa podría alterar lo que se restaura.
4. **Lista de prohibidos.** Un test falla si algún ajuste toca Defender, cortafuegos, Windows
   Update, SmartScreen, UAC o WebView2.
5. **Usuario real.** Si se eleva con otra cuenta, `HKCU` es el de esa cuenta. WinClean buscará el
   usuario de la sesión y escribirá en `HKEY_USERS\<SID>`. Si no puede identificarlo con seguridad,
   bloqueará los ajustes de usuario y lo explicará.
6. **Sin red.** Sin plugins de Tauri y con una política (CSP) que bloquea conexiones externas desde
   la interfaz.

## Límites conocidos

Telemetría, Copilot y Recall están comprobados en la documentación de Microsoft (diciembre de 2026).

| Tema | Límite |
|---|---|
| Telemetría | El valor 0 (desactivada) solo funciona en Enterprise, Education y Server. En Home y Pro lo mínimo es el nivel «obligatorio». [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system) |
| Copilot | `TurnOffWindowsCopilot` está obsoleta y no sirve para la app nueva. La política que quita la app exige varias condiciones y su página se contradice sobre Pro: la tabla de ediciones lo excluye y el texto lo incluye. Habrá que tratarla como una app desinstalable. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| Recall | La política figura para Pro, Enterprise y Education, no para Home. Desactivarlo borra las capturas guardadas, y eso **no se puede deshacer**. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| Apps eliminadas | Deshacer significa reinstalar la app. Sus datos locales pueden perderse. Por eso no estarán en «Recomendado». |
| Restauración | Crear un punto puede fallar si la protección del sistema está desactivada. La app lo avisará. |

## Niveles y modo manual

La pantalla de inicio ofrece tres niveles, y cada uno incluye el anterior. También hay un modo
manual.

| Nivel | Qué toca | Riesgo |
|---|---|---|
| Básico (el recomendado) | Publicidad, sugerencias y telemetría opcional | Solo bajo |
| Intermedio | Además, funciones de IA y apps preinstaladas | Hasta medio |
| Máximo | Además, arranque, servicios opcionales y efectos visuales | Hasta alto |
| Manual | Solo lo que elija el usuario, uno a uno con interruptores | El de cada ajuste |

- **Aviso previo.** Antes de aplicar se ve cada cambio: valor de ahora, valor después, qué se
  pierde, riesgo y si se puede deshacer. Cada línea se puede desmarcar. El modo
  manual pasa por el mismo aviso.
- **Aviso posterior.** Al terminar se muestra qué se aplicó, qué falló y cómo deshacerlo.
- **Lo que no tiene vuelta atrás nunca sale marcado.** Hay que elegirlo a mano.
- **«Máximo» no se salta ninguna protección** ni promete una mejora concreta. La app enseñará las
  medidas reales de antes y después.

## Instalación

- Un solo archivo, `WinClean-Setup.exe`, con el mismo nombre en todas las versiones.
- La CI instala, abre y desinstala la app con los mismos comandos que la guía del README.
- **Desinstalar WinClean no deshace los ajustes.** Desde la fase 2, el desinstalador lo avisará y
  propondrá usar antes «Deshacer todo».
- Tras la primera versión se puede pedir su inclusión en `winget`, para instalarla con un comando.

## Fases

1. **Esqueleto** con CI, instalador y prueba de arranque.
2. **Motor** de ajustes con deshacer, simulación y tests. De 8 a 10 ajustes de riesgo bajo, sobre
   todo de privacidad y publicidad. Permisos explícitos para cada orden que escriba.
3. **Panel completo**: los tres niveles, modo manual, avisos, historial, «Deshacer todo», antes y después, y más ajustes.
4. **Revisión de seguridad**, README con capturas y primera versión como borrador.

Cada fase termina con un pull request y espera aprobación.
