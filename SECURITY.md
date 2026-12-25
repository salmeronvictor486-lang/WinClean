# Seguridad · Security

**ES.** WinClean se ejecuta como administrador, así que los fallos de seguridad van primero. No los publiques en Issues: usa
**[Security → Report a vulnerability](../../security/advisories/new)**, que solo ven los responsables del proyecto. Cuenta qué
pasa, cómo repetirlo y con qué versión. Solo se corrige la última versión publicada.

**EN.** WinClean runs as administrator, so security problems come first. Please do not post them in Issues: use
**[Security → Report a vulnerability](../../security/advisories/new)**, which only the maintainers can see. Say what happens,
how to repeat it and in which version. Only the latest release gets fixes.

## Qué nos interesa · What we look for

- Escribir algo que no está en el catálogo · Writing anything that is not in the catalog
- Que un usuario sin permisos altere lo que se restaura · A standard user changing what gets restored
- Que «Deshacer» no devuelva el valor anterior · "Undo" not bringing back the previous value
- Borrar algo que no sea de Limpieza ni un resto elegido por el usuario · Deleting anything that is neither from Cleanup nor a
  leftover the user picked
- Que un desinstalador ajeno se abra con los permisos de WinClean · Another program's uninstaller running with WinClean's rights
- Instalar como actualización algo que no sea la última versión publicada aquí · Installing as an update anything other than the
  latest version published here
- Cualquier otra conexión a internet desde la app · Any other internet connection made by the app

El diseño de seguridad está en el [plan](docs/PLAN.md#decisiones-de-seguridad).
