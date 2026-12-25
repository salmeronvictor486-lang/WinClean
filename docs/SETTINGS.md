# Ajustes de WinClean · WinClean settings

<!-- Generado desde el catálogo con `npm run generate`. No lo edites a mano. -->

Lista completa de lo que WinClean puede cambiar. «Home: no» quiere decir que Microsoft solo lo
documenta para Pro, Enterprise y Education, así que en Home puede que no tenga efecto.

This is everything WinClean can change. "Home: no" means that Microsoft documents it
only for Pro, Enterprise and Education, so it may have no effect on Home.

## Identificador de publicidad · Advertising ID

- **ES:** Impide que las apps usen un identificador para seguirte de una a otra. *Pierdes:* La personalización de los anuncios. Verás los mismos, pero más genéricos.
- **EN:** Stops apps from using an ID to follow you from one to another. *You lose:* Ad personalisation. You see as many ads, but more generic ones.
- Básico · Basic · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#disableadvertisingid)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo` → `DisabledByGroupPolicy` = `1`

## Datos de diagnóstico opcionales · Optional diagnostic data

- **ES:** Windows envía a Microsoft solo los datos obligatorios. Esos no se pueden apagar en Home ni Pro. *Pierdes:* El acceso al programa Windows Insider, que exige los datos opcionales.
- **EN:** Windows sends Microsoft only the required data. That part cannot be switched off on Home or Pro. *You lose:* Access to the Windows Insider Program, which needs the optional data.
- Básico · Basic · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system#allowtelemetry)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection` → `AllowTelemetry` = `1`

## Historial de actividad · Activity history

- **ES:** Windows deja de guardar y subir la lista de lo que abres. *Pierdes:* Continuar una actividad en otro de tus equipos.
- **EN:** Windows stops saving and uploading the list of what you open. *You lose:* Picking up an activity on another of your devices.
- Básico · Basic · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#enableactivityfeed)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\System` → `EnableActivityFeed` = `0`

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\System` → `PublishUserActivities` = `0`

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\System` → `UploadUserActivities` = `0`

## Datos de escritura · Typing data

- **ES:** No se envía a Microsoft lo que escribes o dibujas para mejorar sus servicios. *Pierdes:* Nada en el uso diario.
- **EN:** What you type or draw is not sent to Microsoft to improve its services. *You lose:* Nothing day to day.
- Básico · Basic · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-textinput#allowlinguisticdatacollection)

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\TextInput` → `AllowLinguisticDataCollection` = `0`

## Sugerencias personalizadas · Tailored suggestions

- **ES:** Windows no usa tus datos de diagnóstico para elegir consejos, anuncios y ofertas. *Pierdes:* Que se ajusten a lo que usas. Seguirán saliendo, pero más genéricos.
- **EN:** Windows does not use your diagnostic data to pick tips, ads and offers. *You lose:* Suggestions that match what you use. You still get generic ones.
- Básico · Basic · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-experience#allowtailoredexperienceswithdiagnosticdata)

  `HKU\<SID>\Software\Policies\Microsoft\Windows\CloudContent` → `DisableTailoredExperiencesWithDiagnosticData` = `1`

## Encuestas de Windows · Windows surveys

- **ES:** Windows deja de pedirte tu opinión con notificaciones. *Pierdes:* Nada. Puedes seguir enviando opiniones desde la app.
- **EN:** Windows stops asking for your opinion with notifications. *You lose:* Nothing. You can still send feedback from the app.
- Básico · Basic · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-experience#donotshowfeedbacknotifications)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection` → `DoNotShowFeedbackNotifications` = `1`

## Consejos en Configuración · Tips in Settings

- **ES:** La app Configuración no se conecta a Microsoft para mostrar consejos y ayuda. *Pierdes:* La ayuda en línea dentro de Configuración.
- **EN:** The Settings app does not contact Microsoft to show tips and help. *You lose:* Online help inside Settings.
- Básico · Basic · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-settings#allowonlinetips)

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer` → `AllowOnlineTips` = `0`

## Contenido destacado en Buscar · Search highlights

- **ES:** Quita los dibujos y las noticias del cuadro de búsqueda. *Pierdes:* Las efemérides y tendencias del buscador. Buscar funciona igual.
- **EN:** Removes the pictures and news from the search box. *You lose:* The daily events and trends in search. Searching works the same.
- Básico · Basic · Windows 10, 11 (19042+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-search#allowsearchhighlights)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search` → `EnableDynamicContentInWSB` = `0`

## Widgets · Widgets

- **ES:** Quita el panel de widgets, con sus noticias, y su botón de la barra de tareas. *Pierdes:* El tiempo, las noticias y los demás widgets.
- **EN:** Removes the widgets panel, with its news, and its taskbar button. *You lose:* Weather, news and all other widgets.
- Intermedio · Medium · Windows 11 (22000+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-newsandinterests#allownewsandinterests)

  `HKLM\SOFTWARE\Policies\Microsoft\Dsh` → `AllowNewsAndInterests` = `0`

## IA en Paint · AI in Paint

- **ES:** Apaga Cocreator, el relleno generativo y el creador de imágenes de Paint. *Pierdes:* Crear imágenes con IA en Paint. El resto de Paint sigue igual.
- **EN:** Switches off Cocreator, generative fill and Image Creator in Paint. *You lose:* Creating images with AI in Paint. The rest of Paint stays the same.
- Intermedio · Medium · Windows 11 (22621+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai#disablecocreator)

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint` → `DisableCocreator` = `1`

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint` → `DisableGenerativeFill` = `1`

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint` → `DisableImageCreator` = `1`

## Datos de navegación en Edge · Browsing data in Edge

- **ES:** Edge no usa tu historial ni tus favoritos para personalizar anuncios y noticias. *Pierdes:* La personalización. Edge mostrará que lo gestiona una organización.
- **EN:** Edge does not use your history or favourites to personalise ads and news. *You lose:* The personalisation. Edge will say that an organisation manages it.
- Básico · Basic · Windows 10, 11 (19041+) · Home: sí (yes) · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/personalizationreportingenabled)

  `HKLM\SOFTWARE\Policies\Microsoft\Edge` → `PersonalizationReportingEnabled` = `0`

## Recomendaciones de Edge · Edge recommendations

- **ES:** Edge deja de mostrar avisos para que pruebes sus funciones. *Pierdes:* Los consejos sobre Edge. Mostrará que lo gestiona una organización.
- **EN:** Edge stops showing prompts to try its features. *You lose:* Tips about Edge. It will say that an organisation manages it.
- Básico · Basic · Windows 10, 11 (19041+) · Home: sí (yes) · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/showrecommendationsenabled)

  `HKLM\SOFTWARE\Policies\Microsoft\Edge` → `ShowRecommendationsEnabled` = `0`

## IA en el Bloc de notas · AI in Notepad

- **ES:** Apaga las funciones de IA del Bloc de notas. *Pierdes:* Reescribir y resumir texto con IA. Lo demás sigue igual.
- **EN:** Switches off the AI features of Notepad. *You lose:* Rewriting and summarising text with AI. The rest stays the same.
- Intermedio · Medium · Windows 11 (22621+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/manage-notepad#disableaifeaturesinnotepad)

  `HKLM\SOFTWARE\Policies\WindowsNotepad` → `DisableAIFeatures` = `1`

## Edge al encender el PC · Edge when the PC starts

- **ES:** Edge no arranca con Windows ni se queda abierto después de cerrarlo. *Pierdes:* Edge puede tardar un poco más en abrirse. Mostrará que lo gestiona una organización.
- **EN:** Edge does not start with Windows or stay open after you close it. *You lose:* Edge may take a little longer to open. It will say that an organisation manages it.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/startupboostenabled)

  `HKLM\SOFTWARE\Policies\Microsoft\Edge` → `StartupBoostEnabled` = `0`

  `HKLM\SOFTWARE\Policies\Microsoft\Edge` → `BackgroundModeEnabled` = `0`

## Descarga automática de mapas · Automatic map downloads

- **ES:** Windows deja de descargar y actualizar mapas sin conexión por su cuenta. *Pierdes:* Los mapas sin conexión que ya tengas no se actualizarán solos.
- **EN:** Windows stops downloading and updating offline maps on its own. *You lose:* Offline maps you already have will not update on their own.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-maps#enableofflinemapsautoupdate)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\Maps` → `AutoDownloadAndUpdateMapData` = `0`

## App Copilot · Copilot app

- **ES:** Desinstala la app Copilot de tu usuario. *Pierdes:* El asistente. No quita el Copilot que hay dentro de Edge u Office.
- **EN:** Uninstalls the Copilot app for your user. *You lose:* The assistant. It does not remove Copilot inside Edge or Office.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/manage-windows-copilot#remove-or-prevent-installation-of-the-microsoft-copilot-app)

  `Microsoft.Copilot_8wekyb3d8bbwe`

## El Tiempo · Weather

- **ES:** Desinstala la app El Tiempo. *Pierdes:* La app y sus ciudades guardadas.
- **EN:** Uninstalls the Weather app. *You lose:* The app and its saved cities.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.BingWeather_8wekyb3d8bbwe`

## Solitaire Collection · Solitaire Collection

- **ES:** Desinstala los juegos de cartas de Microsoft. *Pierdes:* Los juegos y las partidas que no estén en tu cuenta.
- **EN:** Uninstalls Microsoft's card games. *You lose:* The games and any progress not saved to your account.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.MicrosoftSolitaireCollection_8wekyb3d8bbwe`

## Centro de opiniones · Feedback Hub

- **ES:** Desinstala la app para enviar opiniones a Microsoft. *Pierdes:* Enviar errores y sugerencias desde Windows.
- **EN:** Uninstalls the app that sends feedback to Microsoft. *You lose:* Sending bugs and suggestions from Windows.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.WindowsFeedbackHub_8wekyb3d8bbwe`

## Microsoft 365 Copilot (antes Office) · Microsoft 365 Copilot (formerly Office)

- **ES:** Desinstala la app que reúne tus documentos y Copilot. *Pierdes:* El acceso directo a tus documentos. Word y Excel no se tocan.
- **EN:** Uninstalls the app that gathers your documents and Copilot. *You lose:* The shortcut to your documents. Word and Excel are not touched.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.MicrosoftOfficeHub_8wekyb3d8bbwe`

## Clipchamp · Clipchamp

- **ES:** Desinstala el editor de vídeo de Microsoft. *Pierdes:* La app y los proyectos que solo estén en este PC.
- **EN:** Uninstalls Microsoft's video editor. *You lose:* The app and any projects stored only on this PC.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://techcommunity.microsoft.com/blog/windows-itpro-blog/policy-based-removal-of-pre-installed-microsoft-store-apps/4463835)

  `Clipchamp.Clipchamp_yxz26nhyzhsrt`

## Apps de la Store en segundo plano · Store apps in the background

- **ES:** Las apps de la Microsoft Store dejan de trabajar cuando no las usas. *Pierdes:* Sus avisos y su sincronización con la app cerrada, como correo o alarmas.
- **EN:** Microsoft Store apps stop working while you are not using them. *You lose:* Their notifications and syncing while closed, such as mail or alarms.
- Máximo · Maximum · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#letappsruninbackground)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy` → `LetAppsRunInBackground` = `2`

## Animaciones de las ventanas · Window animations

- **ES:** Las ventanas se abren, minimizan y maximizan sin animación. Se nota al cerrar sesión. *Pierdes:* El efecto visual.
- **EN:** Windows open, minimise and maximise without animation. Needs signing out. *You lose:* The visual effect.
- Máximo · Maximum · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-dwm#dwmdisallowanimations_2)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\DWM` → `DisallowAnimations` = `1`

## Reconocimiento de voz en línea · Online speech recognition

- **ES:** Tu voz no se envía a Microsoft para convertirla en texto. *Pierdes:* El dictado y las apps que dependen de ese servicio.
- **EN:** Your voice is not sent to Microsoft to turn it into text. *You lose:* Dictation and apps that depend on that service.
- Máximo · Maximum · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#allowinputpersonalization)

  `HKLM\SOFTWARE\Policies\Microsoft\InputPersonalization` → `AllowInputPersonalization` = `0`

## Capturas de Recall · Recall snapshots

- **ES:** Windows no guarda capturas de tu pantalla para buscarlas después. *Pierdes:* Se borran para siempre las capturas que ya tengas. Deshacer solo permite guardar nuevas.
- **EN:** Windows does not save snapshots of your screen to search later. *You lose:* Any snapshots you already have are deleted for good. Undo only allows new ones.
- Máximo · Maximum · Windows 11 (26100+) · Home: no · Borra datos para siempre · Deletes data for good · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai#disableaidataanalysis)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI` → `DisableAIDataAnalysis` = `1`
