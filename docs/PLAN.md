# Plan de WinClean

## Cómo está organizado

| Carpeta | Qué contiene |
|---|---|
| `src/` | Interfaz en TypeScript. Solo muestra datos y envía el `id` de un ajuste. |
| `src-tauri/` | La ventana y las órdenes que la interfaz puede pedir. |
| `crates/winclean-core/` | La lógica: catálogo, motor de deshacer y acceso a Windows. |

La lógica está separada de la ventana para probarla con un registro de Windows simulado, sin
tocar un equipo real.

## Decisiones de seguridad

1. **Catálogo cerrado.** Va compilado dentro de la app. La interfaz nunca envía rutas ni comandos,
   solo un `id`, y Rust rechaza los que no existen.
2. **Primero guardar, luego cambiar.** Antes de escribir se guarda en disco el valor anterior y su
   tipo, o que no existía. Si no se puede guardar, no se aplica.
3. **Copia protegida.** Los valores anteriores se guardan en `HKLM\SOFTWARE\WinClean\Backups`, donde
   solo escriben los administradores. Así otro programa sin permisos no puede alterar lo que se
   restaura, y un punto de restauración devuelve a la vez los ajustes y sus copias. Al deshacer se
   comprueba además que la copia corresponde exactamente a un ajuste del catálogo.
4. **Lista de prohibidos.** Un test falla si algún ajuste toca Defender, cortafuegos, Windows
   Update, SmartScreen, UAC o WebView2.
5. **Usuario real.** Si se eleva con otra cuenta, `HKCU` es el de esa cuenta. WinClean busca el
   usuario de la sesión y escribe en `HKEY_USERS\<SID>`. Si no puede identificarlo con seguridad,
   bloquea los ajustes de usuario y lo explica.
6. **Red, solo para actualizarse** (`update.rs`). La interfaz no puede conectarse a ningún sitio (CSP), y no hay plugins de Tauri.
   - Dos peticiones a GitHub por HTTPS: cuál es la última versión y, si el usuario pulsa «Actualizar», su instalador. No llevan
     datos del PC. La comprobación al abrir se puede apagar.
   - De la respuesta solo se usan el número de versión (`1.2.3` exacto) y la huella SHA-256. La dirección la construye el programa,
     nunca se instala una versión anterior y, si la huella no coincide, el archivo no se guarda.
   - El instalador se guarda en la carpeta de WinClean, donde solo escribe un administrador, para que nadie lo cambie antes de abrirlo.
   - **Límite:** la confianza está en la cuenta de GitHub, igual que al descargarlo a mano. Quien la controle podría publicar una
     versión falsa. Por eso la cuenta necesita verificación en dos pasos, y lo siguiente es firmar el instalador.
7. **Nunca aflojar.** Si el valor actual ya es igual o más estricto, no se toca.
8. **Todo o nada.** Cada valor se lee después de escribirlo. Si uno falla, el ajuste entero vuelve a
   como estaba.
9. **Apps con nombre exacto.** Las apps se quitan con la API de Windows y solo por el nombre de familia que está en el
   catálogo, nunca con PowerShell. Si WinClean se abre con otra cuenta de administrador no se ofrecen, porque Windows
   quitaría las de esa cuenta.
10. **El historial solo informa.** Nunca se usa para deshacer.
11. **Órdenes con permiso explícito.** La ventana solo puede llamar a diecisiete órdenes, declaradas en
   `build.rs` y permitidas en `capabilities/default.json`.
12. **Borrar tiene reglas propias**, porque no se puede deshacer (`cleanup.rs`):
    - Solo una lista fija de sitios. La interfaz envía un `id`, nunca una ruta, y siempre pide confirmación.
    - Solo lo que lleva más de 7 días sin cambios ni creado hace menos. Una carpeta se borra entera o se queda entera.
    - Nunca sigue enlaces ni uniones de carpetas, así que nadie puede desviar el borrado a otro sitio.
    - Las carpetas del usuario se limpian **con los permisos del usuario**, no con los de administrador.
    - Antes de borrar una carpeta se renombra y se comprueba que ningún programa la usa ni se ejecuta desde ella.
13. **Una lista pegada es solo texto.** De ella salen únicamente `id` que ya existen en el catálogo. Pasa por la misma revisión, y
    las apps, lo que borra datos y lo que no está confirmado en esa edición llegan sin marcar.
14. **Desinstalar programas** (`programs.rs`, `removal.rs`, `leftovers.rs`). Es la única parte que abre algo que no viene en la app:
    - La interfaz envía el `id` de un programa de la lista. La ruta y los argumentos los lee Rust del registro en ese momento.
    - El desinstalador lo abre el escritorio **con los permisos del usuario**, nunca WinClean con los suyos. Si necesita más, Windows
      muestra su aviso. Una clave del usuario puede escribirla cualquier programa suyo, así que ejecutarla como administrador
      sería regalar esos permisos.
    - A Windows Installer siempre se le pasan argumentos nuestros (`/X{código}`). Se rechazan rutas de red, relativas o con trucos.
    - Los restos solo se buscan en las carpetas y claves donde los programas guardan sus cosas, y por **nombre exacto**. Se descarta
      lo que coincida con otro programa instalado, los nombres genéricos y todo lo de Microsoft.
    - Nunca dentro de Windows, Documentos, Escritorio, Descargas, Imágenes, Música, Vídeos, Partidas guardadas ni OneDrive.
    - Los archivos van a la papelera; si no caben, Windows pregunta. Las claves se copian antes en `HKLM\SOFTWARE\WinClean\Removed`
      y se pueden devolver. Se conservan las 50 últimas copias.
    - No se manda a la papelera una carpeta si algo se está ejecutando desde ella o tiene abierto un archivo: Windows la movería igual.
    - Las carpetas del usuario se tratan con los permisos del usuario, y antes de borrar se comprueba que no hay enlaces por medio.
    - Servicios y tareas (`tasks.rs`): solo si **todo** lo que abren estaba en la carpeta del programa y ya no existe. Nunca
      controladores ni las tareas de `\Microsoft`. Se guarda antes la clave del servicio o el XML de la tarea. Un servicio devuelto
      funciona al reiniciar.
    - Mientras hay un desinstalador abierto se apunta cuál en `HKLM\SOFTWARE\WinClean`, donde solo escribe un administrador. Así, si
      reinicia el PC, WinClean sabe seguir.
    - **Sin preguntas:** solo si el programa declara cómo (`QuietUninstallString`) o es de Windows Installer (`/passive /norestart`).
      WinClean no prueba opciones a ciegas. También se abre con los permisos del usuario.
    - **A la fuerza:** pasa por la misma lista que los restos y con las mismas exclusiones. Primero para y quita los servicios, luego los
      archivos, y solo si salen todos quita el programa de la lista de Windows. No se ofrece para Windows Installer, que seguiría
      creyendo que el programa está, ni para lo que usan otros programas.
    - **Por su ventana** (`windows_open.rs`): mira qué archivo tiene abierta la ventana que pone delante el usuario. No lee su contenido.
    - Los iconos (`icons.rs`) solo se leen, con la misma función de Windows para extraer iconos: no se ejecuta nada del programa ni se
      buscan en la red. La interfaz los pide por `id` y los recibe como imagen.
    - No se listan WebView2, Defender, la Microsoft Store ni lo que Windows marca como parte del sistema.
    - **Límite:** entre comprobar una carpeta y mandarla a la papelera pasa un instante. En `ProgramData`, donde cualquier usuario puede
      crear carpetas, otro programa podría intentar cambiarla justo entonces. Por eso esas carpetas nunca vienen marcadas.
15. **Arranque con Windows** (`startup.rs`). Se guarda el valor exacto de la clave `Run` y se borra; al encenderlo vuelve el mismo. No se
    toca lo que abre un programa de la carpeta de Windows, como el icono de Seguridad de Windows. Si el programa se vuelve a apuntar,
    manda lo que ha escrito él. [Fuente](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys)
16. **Un solo WinClean a la vez** (`single.rs`), para que dos ventanas no cambien el PC a la vez.
17. **Nada en segundo plano.** El aviso de cambios revertidos se calcula al abrir la app, y no se vuelve a aplicar nada sin revisarlo.

## Límites conocidos

Telemetría, Copilot y Recall están comprobados en la documentación de Microsoft (diciembre de 2026).

| Tema | Límite |
|---|---|
| Telemetría | El valor 0 (desactivada) solo funciona en Enterprise, Education y Server. En Home y Pro lo mínimo es el nivel «obligatorio». [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system) |
| Copilot | `TurnOffWindowsCopilot` está obsoleta y no sirve para la app nueva. La política que quita la app exige varias condiciones y su página se contradice sobre Pro: la tabla de ediciones lo excluye y el texto lo incluye. Por eso se desinstala la app, como explica Microsoft. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| Windows Home | Microsoft documenta estas políticas para Pro, Enterprise y Education. En Home la app las ofrece con un aviso y **sin marcar**, porque puede que no tengan efecto. |
| «Permitido» | Significa que ninguna política lo bloquea. Puede que ya lo hayas apagado tú en Configuración. |
| Recall | La política figura para Pro, Enterprise y Education, no para Home. Desactivarlo borra las capturas guardadas, y eso **no se puede deshacer**. [Fuente](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| Apps eliminadas | Deshacer significa reinstalar la app. Sus datos locales pueden perderse. Por eso nunca salen marcadas. |
| Limpieza | Lo borrado no se recupera. No se tocan los restos de Windows Update, `Windows.old`, la caché de sombreadores ni los informes de errores. |
| Restos de programas | No se buscan controladores, reglas del cortafuegos ni asociaciones de archivos. Las tareas que guardan una contraseña no se enseñan, porque no se podrían devolver. |
| Algunos ajustes de Edge | Las recomendaciones, las noticias, las compras y la barra lateral no actúan en un perfil con cuenta de Microsoft. La app lo dice en cada uno. |
| Alto rendimiento | Los equipos con espera moderna, como muchos portátiles, solo tienen el plan Equilibrado. Ahí no se ofrece. [Fuente](https://learn.microsoft.com/en-us/windows/win32/power/power-policy-settings) |
| Servicios | No hay ninguna página de Microsoft que recomiende apagar servicios en un PC doméstico, así que no se tocan. La categoría trata Edge y los mapas. |
| Restauración | Crear un punto puede fallar si la protección del sistema está desactivada. La app avisa y pregunta. Si ya hay uno de las últimas 24 horas, Windows usa ese. [Fuente](https://learn.microsoft.com/en-us/windows/win32/sr/calling-srsetrestorepoint) |

## Niveles y modo manual

La pantalla de inicio ofrece tres niveles, y cada uno incluye el anterior. También hay un modo
manual.

| Nivel | Qué toca | Riesgo |
|---|---|---|
| Básico (el recomendado) | Publicidad, sugerencias y telemetría opcional | Solo bajo |
| Intermedio | Además, Copilot y otra IA, widgets, apps preinstaladas y Edge al arrancar | Hasta medio |
| Máximo | Además, Recall, voz en línea, segundo plano y animaciones | Hasta alto |
| Manual | Solo lo que elija el usuario, uno a uno con interruptores | El de cada ajuste |

La página **Juegos** es un perfil aparte. Sus ajustes propios no entran en ningún nivel, porque gastan más
energía o solo importan al jugar.

- **Aviso previo.** Antes de aplicar se ve cada cambio: valor de ahora, valor después, qué se
  pierde, riesgo y si se puede deshacer. Cada línea se puede desmarcar. El modo
  manual pasa por el mismo aviso.
- **Aviso posterior.** Al terminar se muestra qué se aplicó, qué falló y cómo deshacerlo.
- **Las apps y lo que borra datos nunca salen marcados.** Hay que elegirlo a mano.
- **«Máximo» no se salta ninguna protección** ni promete una mejora concreta. La app enseñará las
  medidas reales de antes y después.

## Instalación

- Un solo archivo, `WinClean-Setup.exe`, con el mismo nombre en todas las versiones.
- La CI instala, abre y desinstala la app con los mismos comandos que la guía del README.
- **Desinstalar WinClean no deshace los ajustes.** Si quedan cambios activos, el desinstalador lo avisa
  y propone usar antes «Deshacer todo». En modo silencioso no pregunta.
- Tras la primera versión se puede pedir su inclusión en `winget`, para instalarla con un comando.

## Ajustes

La lista completa, con sus claves y sus fuentes, está en [SETTINGS.md](SETTINGS.md). Se genera desde
el catálogo con `npm run generate`, y un test falla si se queda antigua.

Descartados:

- **Consejos de Windows** y **funciones para consumidores** (`AllowWindowsTips` y
  `AllowWindowsConsumerFeatures`): Microsoft excluye la edición Pro.
- **Click to Do** y **búsqueda con IA de Configuración**: sus políticas solo figuran para versiones Insider.
- **Buscar en la web desde Inicio** (`DoNotUseWebResults`) y **apps promocionadas al compartir** (`DisableShareAppPromotions`):
  Microsoft excluye la edición Pro.
- **Optimización de entrega** (`DODownloadMode`): es parte de cómo se descarga Windows Update, que no se toca.
- **Apagar programas de arranque como el Administrador de tareas**: Microsoft no documenta dónde lo guarda. WinClean quita la entrada de la
  clave `Run`, que sí está documentada, y guarda una copia.
- **Buscar carpetas «huérfanas» en Archivos de programa**: no hay forma segura de saber si una carpeta sin dueño es un resto, una app
  portátil o parte de un controlador.
- **Vigilar instalaciones y limpiar el registro en general**: apuntan cambios de otros programas y de Windows, y pueden romper cosas.
- **Lista de apps de Windows** (`RemoveDefaultMicrosoftStorePackages`): solo Enterprise y Education.
- **Programación de GPU por hardware**, **Modo de juego** por registro y **`NetworkThrottlingIndex`**: no hemos encontrado una
  página de Microsoft que documente el valor o lo recomiende. Para el Modo de juego se abre Configuración.
- **Integridad de memoria (VBS)**: apagarla puede dar rendimiento, pero quita una protección.
- **Obtener ayuda** y las piezas de **Xbox**: Windows y muchos juegos las necesitan.

## Fases

1. **Esqueleto** con CI, instalador y prueba de arranque.
2. **Motor** de ajustes con deshacer, simulación y tests. De 8 a 10 ajustes de riesgo bajo, sobre
   todo de privacidad y publicidad. Permisos explícitos para cada orden que escriba.
3. **Panel completo**: los tres niveles, modo manual, avisos, historial, «Deshacer todo», antes y después, y más ajustes.
4. **Revisión de seguridad**, README con capturas y primera versión como borrador.

Cada fase termina con un pull request y espera aprobación.
