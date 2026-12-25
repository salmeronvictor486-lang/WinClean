# Ajustes de WinClean · WinClean settings

<!-- Generado desde el catálogo con `npm run generate`. No lo edites a mano. -->

Lista completa de lo que WinClean puede cambiar. Todo son valores `REG_DWORD`, y al deshacer
vuelve el valor anterior exacto. Microsoft documenta estas políticas para Pro, Enterprise y
Education; **en Home puede que no tengan efecto**.

This is everything WinClean can change. All of them are `REG_DWORD` values, and undo brings back
the exact previous one. Microsoft documents these policies for Pro, Enterprise and Education;
**on Home they may have no effect**.

## Identificador de publicidad · Advertising ID

- **ES:** Impide que las apps usen un identificador para seguirte de una a otra. *Pierdes:* La personalización de los anuncios. Verás los mismos, pero más genéricos.
- **EN:** Stops apps from using an ID to follow you from one to another. *You lose:* Ad personalisation. You see as many ads, but more generic ones.
- Básico · Basic · Windows 10, 11 (19041+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#disableadvertisingid)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo` → `DisabledByGroupPolicy` = `1`

## Datos de diagnóstico opcionales · Optional diagnostic data

- **ES:** Windows envía a Microsoft solo los datos obligatorios. Esos no se pueden apagar en Home ni Pro. *Pierdes:* El acceso al programa Windows Insider, que exige los datos opcionales.
- **EN:** Windows sends Microsoft only the required data. That part cannot be switched off on Home or Pro. *You lose:* Access to the Windows Insider Program, which needs the optional data.
- Básico · Basic · Windows 10, 11 (19041+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system#allowtelemetry)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection` → `AllowTelemetry` = `1`

## Historial de actividad · Activity history

- **ES:** Windows deja de guardar y subir la lista de lo que abres. *Pierdes:* Continuar una actividad en otro de tus equipos.
- **EN:** Windows stops saving and uploading the list of what you open. *You lose:* Picking up an activity on another of your devices.
- Básico · Basic · Windows 10, 11 (19041+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy#enableactivityfeed)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\System` → `EnableActivityFeed` = `0`

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\System` → `PublishUserActivities` = `0`

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\System` → `UploadUserActivities` = `0`

## Datos de escritura · Typing data

- **ES:** No se envía a Microsoft lo que escribes o dibujas para mejorar sus servicios. *Pierdes:* Nada en el uso diario.
- **EN:** What you type or draw is not sent to Microsoft to improve its services. *You lose:* Nothing day to day.
- Básico · Basic · Windows 10, 11 (19041+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-textinput#allowlinguisticdatacollection)

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\TextInput` → `AllowLinguisticDataCollection` = `0`

## Sugerencias personalizadas · Tailored suggestions

- **ES:** Windows no usa tus datos de diagnóstico para elegir consejos, anuncios y ofertas. *Pierdes:* Que se ajusten a lo que usas. Seguirán saliendo, pero más genéricos.
- **EN:** Windows does not use your diagnostic data to pick tips, ads and offers. *You lose:* Suggestions that match what you use. You still get generic ones.
- Básico · Basic · Windows 10, 11 (19041+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-experience#allowtailoredexperienceswithdiagnosticdata)

  `HKU\<SID>\Software\Policies\Microsoft\Windows\CloudContent` → `DisableTailoredExperiencesWithDiagnosticData` = `1`

## Encuestas de Windows · Windows surveys

- **ES:** Windows deja de pedirte tu opinión con notificaciones. *Pierdes:* Nada. Puedes seguir enviando opiniones desde la app.
- **EN:** Windows stops asking for your opinion with notifications. *You lose:* Nothing. You can still send feedback from the app.
- Básico · Basic · Windows 10, 11 (19041+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-experience#donotshowfeedbacknotifications)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection` → `DoNotShowFeedbackNotifications` = `1`

## Consejos en Configuración · Tips in Settings

- **ES:** La app Configuración no se conecta a Microsoft para mostrar consejos y ayuda. *Pierdes:* La ayuda en línea dentro de Configuración.
- **EN:** The Settings app does not contact Microsoft to show tips and help. *You lose:* Online help inside Settings.
- Básico · Basic · Windows 10, 11 (19041+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-settings#allowonlinetips)

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer` → `AllowOnlineTips` = `0`

## Contenido destacado en Buscar · Search highlights

- **ES:** Quita los dibujos y las noticias del cuadro de búsqueda. *Pierdes:* Las efemérides y tendencias del buscador. Buscar funciona igual.
- **EN:** Removes the pictures and news from the search box. *You lose:* The daily events and trends in search. Searching works the same.
- Básico · Basic · Windows 10, 11 (19042+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-search#allowsearchhighlights)

  `HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search` → `EnableDynamicContentInWSB` = `0`

## Widgets · Widgets

- **ES:** Quita el panel de widgets, con sus noticias, y su botón de la barra de tareas. *Pierdes:* El tiempo, las noticias y los demás widgets.
- **EN:** Removes the widgets panel, with its news, and its taskbar button. *You lose:* Weather, news and all other widgets.
- Intermedio · Medium · Windows 11 (22000+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-newsandinterests#allownewsandinterests)

  `HKLM\SOFTWARE\Policies\Microsoft\Dsh` → `AllowNewsAndInterests` = `0`

## IA en Paint · AI in Paint

- **ES:** Apaga Cocreator, el relleno generativo y el creador de imágenes de Paint. *Pierdes:* Crear imágenes con IA en Paint. El resto de Paint sigue igual.
- **EN:** Switches off Cocreator, generative fill and Image Creator in Paint. *You lose:* Creating images with AI in Paint. The rest of Paint stays the same.
- Intermedio · Medium · Windows 11 (22621+) · [Microsoft](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai#disablecocreator)

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint` → `DisableCocreator` = `1`

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint` → `DisableGenerativeFill` = `1`

  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint` → `DisableImageCreator` = `1`
