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

- **ES:** Edge deja de mostrar avisos para que pruebes sus funciones. No actúa en un perfil con cuenta de Microsoft. *Pierdes:* Los consejos sobre Edge. Mostrará que lo gestiona una organización.
- **EN:** Edge stops showing prompts to try its features. It does not apply to a profile with a Microsoft account. *You lose:* Tips about Edge. It will say that an organisation manages it.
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

## Microsoft Copilot (antes Office) · Microsoft Copilot (formerly Office)

- **ES:** Desinstala la app que reúne tus documentos y Copilot. Microsoft la está uniendo con la app Copilot. *Pierdes:* El acceso directo a tus documentos. Word y Excel no se tocan.
- **EN:** Uninstalls the app that gathers your documents and Copilot. Microsoft is merging the Copilot app into it. *You lose:* The shortcut to your documents. Word and Excel are not touched.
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

## Noticias · News

- **ES:** Desinstala la app Microsoft Noticias. *Pierdes:* La app y los temas que sigues.
- **EN:** Uninstalls the Microsoft News app. *You lose:* The app and the topics you follow.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/configuration/policy-based-inbox-app-removal/policy-based-inbox-app-removal)

  `Microsoft.BingNews_8wekyb3d8bbwe`

## Sugerencias · Tips

- **ES:** Desinstala la app que enseña trucos de Windows. *Pierdes:* Los tutoriales. También están en la web de Microsoft.
- **EN:** Uninstalls the app that teaches Windows tricks. *You lose:* The tutorials. They are also on Microsoft's website.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.Getstarted_8wekyb3d8bbwe`

## Contactos · People

- **ES:** Desinstala la antigua app de contactos. *Pierdes:* La app. Los contactos de tu cuenta siguen en ella.
- **EN:** Uninstalls the old contacts app. *You lose:* The app. Contacts in your account stay there.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.People_8wekyb3d8bbwe`

## Mapas · Maps

- **ES:** Desinstala la app Mapas de Windows. *Pierdes:* La app, sus sitios guardados y los mapas descargados.
- **EN:** Uninstalls the Windows Maps app. *You lose:* The app, its saved places and downloaded maps.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.WindowsMaps_8wekyb3d8bbwe`

## Skype · Skype

- **ES:** Desinstala la app Skype. *Pierdes:* La app y lo que solo esté guardado en este PC.
- **EN:** Uninstalls the Skype app. *You lose:* The app and anything stored only on this PC.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.SkypeApp_kzf8qxf38zg5c`

## Visor 3D · 3D Viewer

- **ES:** Desinstala el visor de modelos 3D. *Pierdes:* Abrir modelos 3D con doble clic.
- **EN:** Uninstalls the 3D model viewer. *You lose:* Opening 3D models with a double click.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.Microsoft3DViewer_8wekyb3d8bbwe`

## Películas y TV · Films & TV

- **ES:** Desinstala la app Películas y TV. *Pierdes:* La app y los vídeos que hayas descargado con ella.
- **EN:** Uninstalls the Films & TV app. *You lose:* The app and any videos you downloaded with it.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.ZuneVideo_8wekyb3d8bbwe`

## OneNote para Windows 10 · OneNote for Windows 10

- **ES:** Desinstala la versión antigua de OneNote. La de Office no se toca. *Pierdes:* Las notas que no se hayan sincronizado con tu cuenta.
- **EN:** Uninstalls the old version of OneNote. The Office one is not touched. *You lose:* Any notes not yet synced to your account.
- Máximo · Maximum · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update)

  `Microsoft.Office.OneNote_8wekyb3d8bbwe`

## Correo y Calendario · Mail and Calendar

- **ES:** Desinstala las apps Correo y Calendario. *Pierdes:* Los mensajes que solo estén en este PC. Los de tu cuenta siguen en ella.
- **EN:** Uninstalls the Mail and Calendar apps. *You lose:* Messages stored only on this PC. Those in your account stay there.
- Máximo · Maximum · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/microsoft-365-apps/outlook/get-started/control-install)

  `microsoft.windowscommunicationsapps_8wekyb3d8bbwe`

## Outlook nuevo · New Outlook

- **ES:** Desinstala el Outlook gratuito que viene con Windows. El de Office no se toca. *Pierdes:* La app. Tendrás que volver a añadir tus cuentas si la reinstalas.
- **EN:** Uninstalls the free Outlook that comes with Windows. The Office one is not touched. *You lose:* The app. You will need to add your accounts again if you reinstall it.
- Máximo · Maximum · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/microsoft-365-apps/outlook/get-started/control-install)

  `Microsoft.OutlookForWindows_8wekyb3d8bbwe`

## Microsoft Teams · Microsoft Teams

- **ES:** Desinstala Teams de tu usuario. *Pierdes:* Las llamadas y reuniones de Teams. No lo quites si lo usas para clase o el trabajo.
- **EN:** Uninstalls Teams for your user. *You lose:* Teams calls and meetings. Keep it if you use it for school or work.
- Máximo · Maximum · Windows 10, 11 (19041+) · Home: sí (yes) · Se reinstala, sin sus datos · Reinstall, data is lost · [Microsoft](https://learn.microsoft.com/en-us/microsoftteams/teams-client-vdi-requirements-deploy)

  `MSTeams_8wekyb3d8bbwe`

## Webs recomendadas en Inicio · Recommended websites in Start

- **ES:** El menú Inicio deja de sugerirte páginas web según tu historial. *Pierdes:* Los accesos a webs en «Recomendaciones». Los archivos y las apps siguen saliendo.
- **EN:** The Start menu stops suggesting websites based on your history. *You lose:* Website links in Recommended. Files and apps still show up.
- Básico · Basic · Windows 11 (22621+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-start#hiderecommendedpersonalizedsites)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\Explorer` → `HideRecommendedPersonalizedSites` = `1`

## Sugerencias de otras empresas · Suggestions from other companies

- **ES:** Windows deja de recomendarte apps y contenido de terceros en la pantalla de bloqueo, Inicio y los consejos. *Pierdes:* Esas recomendaciones. Pueden seguir saliendo las de Microsoft.
- **EN:** Windows stops recommending third-party apps and content on the lock screen, in Start and in tips. *You lose:* Those recommendations. You may still see ones from Microsoft.
- Básico · Basic · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-experience#allowthirdpartysuggestionsinwindowsspotlight)

  `HKU\<SID>\Software\Policies\Microsoft\Windows\CloudContent` → `DisableThirdPartySuggestions` = `1`

## Noticias en la pestaña nueva de Edge · News in the Edge new tab

- **ES:** La pestaña nueva de Edge se abre sin noticias ni contenido de Microsoft. *Pierdes:* Las noticias al abrir una pestaña. Edge mostrará que lo gestiona una organización.
- **EN:** The Edge new tab opens without news or Microsoft content. *You lose:* News when you open a tab. Edge will say that an organisation manages it.
- Básico · Basic · Windows 10, 11 (19041+) · Home: sí (yes) · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/newtabpagecontentenabled)

  `HKLM\SOFTWARE\Policies\Microsoft\Edge` → `NewTabPageContentEnabled` = `0`

## Compras en Edge · Shopping in Edge

- **ES:** Edge deja de buscar cupones y comparar precios en las tiendas que visitas. No actúa en un perfil con cuenta de Microsoft. *Pierdes:* Cupones y comparación de precios. Edge mostrará que lo gestiona una organización.
- **EN:** Edge stops looking for coupons and comparing prices in the shops you visit. It does not apply to a profile with a Microsoft account. *You lose:* Coupons and price comparison. Edge will say that an organisation manages it.
- Básico · Basic · Windows 10, 11 (19041+) · Home: sí (yes) · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/edgeshoppingassistantenabled)

  `HKLM\SOFTWARE\Policies\Microsoft\Edge` → `EdgeShoppingAssistantEnabled` = `0`

## Informes de errores · Error reports

- **ES:** Cuando un programa se cierra solo, Windows no envía el informe a Microsoft. *Pierdes:* Las soluciones que Windows propone a partir de esos informes.
- **EN:** When a program crashes, Windows does not send the report to Microsoft. *You lose:* The solutions that Windows suggests from those reports.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-errorreporting#werdisable_1)

  `HKU\<SID>\Software\Policies\Microsoft\Windows\Windows Error Reporting` → `Disabled` = `1`

## Datos de uso de Edge · Edge usage data

- **ES:** Edge envía a Microsoft solo los datos obligatorios, sin las webs que visitas ni cómo usas el navegador. *Pierdes:* Nada en el uso normal. Edge mostrará que lo gestiona una organización.
- **EN:** Edge sends Microsoft only the required data, without the websites you visit or how you use the browser. *You lose:* Nothing in normal use. Edge will say that an organisation manages it.
- Básico · Basic · Windows 10, 11 (19041+) · Home: sí (yes) · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/diagnosticdata)

  `HKLM\SOFTWARE\Policies\Microsoft\Edge` → `DiagnosticData` = `1`

## Modelo de IA de Edge · Edge AI model

- **ES:** Edge no descarga su modelo de IA y borra el que ya tenga en el disco. *Pierdes:* Las funciones de Edge que usan IA dentro del PC. Al deshacerlo, lo vuelve a descargar.
- **EN:** Edge does not download its AI model and deletes the one it already has on the disk. *You lose:* Edge features that use AI on the PC. If you undo this, Edge downloads it again.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/genailocalfoundationalmodelsettings)

  `HKLM\SOFTWARE\Policies\Microsoft\Edge` → `GenAILocalFoundationalModelSettings` = `1`

## Barra lateral de Edge · Edge sidebar

- **ES:** Edge no muestra la barra de iconos de la derecha. El botón de Copilot sigue arriba. No actúa en un perfil con cuenta de Microsoft. *Pierdes:* Las herramientas de esa barra. Edge mostrará que lo gestiona una organización.
- **EN:** Edge does not show the bar of icons on the right. The Copilot button stays at the top. It does not apply to a profile with a Microsoft account. *You lose:* The tools in that bar. Edge will say that an organisation manages it.
- Intermedio · Medium · Windows 10, 11 (19041+) · Home: sí (yes) · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/hubssidebarenabled)

  `HKLM\SOFTWARE\Policies\Microsoft\Edge` → `HubsSidebarEnabled` = `0`

## Sección «Recomendaciones» de Inicio · Recommended section in Start

- **ES:** El menú Inicio deja de mostrar archivos recientes y apps sugeridas. *Pierdes:* Abrir desde Inicio lo último que usaste. En algunas versiones de Windows puede no notarse.
- **EN:** The Start menu stops showing recent files and suggested apps. *You lose:* Opening your latest files from Start. On some versions of Windows you may see no change.
- Máximo · Maximum · Windows 11 (22621+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-start#hiderecommendedsection)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\Explorer` → `HideRecommendedSection` = `1`

## Grabación de partidas · Game recording

- **ES:** Windows no graba ni emite tus partidas, tampoco en segundo plano. *Pierdes:* Grabar clips con la barra de juegos (Win + G). OBS y otros programas siguen igual.
- **EN:** Windows does not record or broadcast your games, not even in the background. *You lose:* Recording clips with the Game Bar (Win + G). OBS and other programs still work.
- Solo en Juegos · Only in Games · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-applicationmanagement#allowgamedvr)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\GameDVR` → `AllowGameDVR` = `0`

## Ahorro de energía por programa · Power Throttling

- **ES:** Windows deja de frenar a los programas en segundo plano para gastar menos. *Pierdes:* Batería: el PC gasta más. En un portátil sin enchufar no compensa.
- **EN:** Windows stops slowing down background programs to save power. *You lose:* Battery: the PC uses more power. Not worth it on an unplugged laptop.
- Solo en Juegos · Only in Games · Windows 10, 11 (19041+) · Home: no · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-power#powerthrottlingturnoff)

  `HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling` → `PowerThrottlingOff` = `1`

## Plan de energía Alto rendimiento · High performance power plan

- **ES:** Pone el plan de Windows que da prioridad a la velocidad y no al consumo. *Pierdes:* Más consumo, calor y ruido. Al deshacer vuelve el plan que tenías.
- **EN:** Uses the Windows plan that puts speed before power use. *You lose:* More power use, heat and noise. Undoing brings back the plan you had.
- Solo en Juegos · Only in Games · Windows 10, 11 (19041+) · Home: sí (yes) · Se deshace del todo · Full undo · [Microsoft](https://learn.microsoft.com/en-us/windows/win32/power/power-policy-settings)

  `PowerSetActiveScheme` → `8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c`

# Limpieza · Cleanup

Lo que se borra aquí no se puede recuperar. Solo se borra lo que lleva más de 7 días sin cambios,
salvo en la papelera, que se vacía entera.

What is deleted here cannot be recovered. Only things unchanged for more than 7 days are deleted,
except in the Recycle Bin, which is emptied completely.

## Archivos temporales de tus programas · Temporary files of your programs

- **ES:** Restos que los programas e instaladores dejan sin borrar. *Pierdes:* Nada en el uso normal.
- **EN:** Leftovers that programs and installers do not delete. *You lose:* Nothing in normal use.
- Marcado de serie · Ticked by default · [Microsoft](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cleanmgr)

  `%LOCALAPPDATA%\Temp`

## Archivos temporales de Windows · Temporary files of Windows

- **ES:** Lo mismo, pero de los servicios y del propio sistema. *Pierdes:* Nada en el uso normal.
- **EN:** The same, but from services and the system itself. *You lose:* Nothing in normal use.
- Marcado de serie · Ticked by default · [Microsoft](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cleanmgr)

  `%SystemRoot%\Temp`

## Volcados de programas que fallaron · Dumps of programs that crashed

- **ES:** Copias de la memoria de un programa en el momento de fallar. *Pierdes:* Datos para investigar por qué falló.
- **EN:** Copies of a program's memory at the moment it crashed. *You lose:* Data to find out why it crashed.
- Sin marcar · Not ticked · [Microsoft](https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps)

  `%LOCALAPPDATA%\CrashDumps`

## Volcados de pantallas azules · Blue screen dumps

- **ES:** Copias de la memoria que Windows guarda cuando se bloquea. Pueden ocupar varios GB. *Pierdes:* Datos para investigar esos fallos. Consérvalos si tu PC se bloquea a menudo.
- **EN:** Copies of memory that Windows saves when it crashes. They can take several GB. *You lose:* Data to find out why. Keep them if your PC crashes often.
- Sin marcar · Not ticked · [Microsoft](https://learn.microsoft.com/en-us/troubleshoot/windows-server/performance/memory-dump-file-options)

  `%SystemRoot%\Minidump`

  `%SystemRoot%\MEMORY.DMP`

## Papelera de reciclaje · Recycle Bin

- **ES:** La vacía entera, en todos los discos. *Pierdes:* Todo lo que tengas dentro. Míralo antes por si quieres recuperar algo.
- **EN:** Empties all of it, on every drive. *You lose:* Everything inside. Look first in case you want something back.
- Sin marcar · Not ticked · [Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shemptyrecyclebinw)
