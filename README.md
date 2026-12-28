<p align="center"><b>English</b> · <a href="README.es.md">Español</a></p>

<img alt="WinClean: clean Windows your way and see every change before it happens" src="docs/readme/cover-en.webp" width="100%">

<p align="center">
  <b>Less telemetry, fewer ads, no surprises.</b><br>
  A free, open-source debloater and cleaner for Windows 11 and 10.<br>It explains every change before making it, and remembers how to undo it.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>3 levels</h3>or pick every<br>setting by hand</td>
    <td align="center" width="25%"><h3>Review first</h3>now, after, risk and<br>what you lose</td>
    <td align="center" width="25%"><h3>6 protections</h3>that no level<br>ever touches</td>
    <td align="center" width="25%"><h3>0 telemetry</h3>no account, no ads,<br>nothing sent</td>
  </tr>
</table>

<p align="center">
  <a href="../../actions/workflows/ci.yml"><img alt="CI" src="../../actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Windows 10 | 11" src="https://img.shields.io/badge/Windows-10_%7C_11-3d3d44?labelColor=17191a">
  <img alt="Rust + Tauri 2" src="https://img.shields.io/badge/Rust-Tauri_2-3d3d44?labelColor=17191a">
  <a href="LICENSE"><img alt="MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=17191a"></a>
  <img alt="Status: first test version" src="https://img.shields.io/badge/status-first_test_version-9fe3d6?labelColor=17191a">
</p>

> [!IMPORTANT]
> **WinClean is new.** It applies and undoes [48 settings](docs/SETTINGS.md), all documented by Microsoft, but so far only
> automatic tests on Windows Server have run them. Try it on a virtual machine or create a restore point first.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/home-dark-en.webp">
  <img alt="WinClean home screen: Basic, Medium, Maximum and Manual, with what each one includes" src="docs/readme/home-light-en.webp" width="100%">
</picture>

<sub>Images show the real settings on a simulated PC.</sub>

## See it in 30 seconds

<p align="center">
  <a href="docs/video/winclean-en.mp4"><img alt="WinClean video: pop-ups swept away, the three levels, the review screen and undo" src="docs/video/winclean-en.webp" width="300"></a><br>
  <sub><a href="docs/video/winclean-en.mp4">Watch it with sound</a></sub>
</p>

## Install

### With the installer (recommended)

1. Download **`WinClean-Setup.exe`** from the [latest release](../../releases/latest).
2. Double-click it. If SmartScreen shows a warning, choose **More info → Run anyway**: the installer is not signed yet.
3. Accept the administrator prompt and follow the steps.
4. Open **WinClean** from the Start menu.

To remove it: **Settings → Apps → Installed apps → WinClean → Uninstall**.

**To update:** WinClean tells you when there is a new version, and you press **Update**. Your changes and their undo copy are kept.
Version 0.1.0 did not have this yet: from there, download the new installer once and install it on top.

<details>
<summary><b>With commands, step by step</b></summary>

First download `WinClean-Setup.exe` as in step 1. Then open the Start menu, type **PowerShell** and press Enter. Copy each
command, paste it with a right click and press Enter.

**1. Go to your Downloads folder**

```powershell
cd $HOME\Downloads
```

**2. Install without any windows to click through.** Windows will ask for permission: accept it.

```powershell
Start-Process .\WinClean-Setup.exe -ArgumentList "/S" -Wait
```

**3. Open WinClean**

```powershell
Start-Process "$env:ProgramFiles\WinClean\winclean.exe"
```

**To uninstall it**

```powershell
Start-Process "$env:ProgramFiles\WinClean\uninstall.exe" -ArgumentList "/S" -Wait
```

If it says the file cannot be found, check that the download is in your Downloads folder and is named exactly
`WinClean-Setup.exe`. Nobody from this project will ask you to paste a command that downloads something and runs it at once.
</details>

## Pick how far to go

| | What it covers | Risk |
|---|---|---|
| **Basic** | Ads, suggestions, Edge news and optional telemetry | Low only |
| **Medium** | Basic, plus Copilot, AI in Edge, Paint and Notepad, error reports, widgets, preinstalled apps, and Edge starting with Windows | Up to medium |
| **Maximum** | Medium, plus Recall, online speech, the Start menu's Recommended section, apps running in the background and window animations | Up to high |
| **Manual** | Only what you switch off yourself | Shown on each setting |

New to this? Start with Basic. You can always come back for more.

## See everything before it happens

<img alt="Review screen: each change shows its current value, the new one, what is lost and its risk" src="docs/readme/review-en.webp" width="100%">

Every level ends on this screen. Each line says what you have now, what you will have, what you lose and how risky it is.
Untick anything you want to keep. **Apps, and anything that deletes data, are never ticked for you.**

## Or decide one by one

<img alt="Manual mode: the Privacy page with one switch per setting" src="docs/readme/manual-en.webp" width="100%">

Flip the switches you want in each category. They only build a list: nothing is applied until you review it.

- **Looking for something?** Press **Ctrl+F** and type "Edge", "ads" or anything else.
- **Another PC, or a fresh Windows?** Copy your list of changes as text and paste it there. WinClean only recognises its own
  settings, and you go through the same review.

## If Windows reverts a change, you know

An update can switch back on something you switched off. When it opens, WinClean compares each setting with how you left it and, if
something has changed, tells you on Home so you can decide whether to apply it again. It does not stay in the background or change
it on its own.

## Free up space

<img alt="Cleanup: temporary files, crash dumps and the Recycle Bin, with the size of each" src="docs/readme/cleanup-en.webp" width="100%">

**Cleanup** works out how much temporary files, crash dumps and the Recycle Bin take, and deletes only what you tick.

- **This cannot be undone**, so it always asks first. Only temporary files are ticked for you.
- It only deletes what has not changed for **more than 7 days**. If a program is using something, that folder stays whole.
- The Recycle Bin is the exception: if you tick it, all of it is emptied.
- It does not touch Windows Update leftovers or previous versions of Windows. It takes you to Settings for those.

## Uninstall without leftovers

<img alt="Leftovers of a program: folder, shortcut, startup, registry and data, each with its own box" src="docs/readme/uninstall-en.webp" width="100%">

**Uninstall** shows all your programs with their icons, including those from the Microsoft Store. Removing one opens its own uninstaller and, when it
finishes, WinClean looks for what it left behind and asks what to delete.

- **Several at once:** tick the ones you want and they are removed one by one. You can skip any of them.
- **Without questions:** if the programs allow it, they are removed without showing their steps.
- **Does its uninstaller fail?** You can remove the program by force. You see everything it has before touching anything.
- **Do not know its name?** Open its window and WinClean finds it in the list. You can also open its folder, see its real size and
  copy the whole list.
- **Files go to the Recycle Bin.** Registry entries, services and scheduled tasks are copied first, and you can bring them back from
  **History**.
- **Does the uninstaller restart the PC?** Next time you open WinClean, it offers to look for the leftovers.
- **Your data is never ticked for you:** saved games, profiles and settings are listed apart.
- It only looks where programs keep their things, and only for their exact name. If another program may be using something, it is
  not listed. Some leftovers can go unnoticed, such as firewall rules or drivers.
- It never opens other programs as administrator: if the uninstaller needs permission, Windows asks you.

## Get it ready to play

<img alt="Games: screen refresh rate, Game Mode and settings that cut background work" src="docs/readme/gaming-en.webp" width="100%">

**Games** gathers what cuts background work: game recording, Power Throttling, the High performance plan, widgets, Edge, background
apps and animations. It also tells you if your screen runs at fewer hertz than it can.

You review everything first and can undo all of it, including the exact power plan you had. We do not promise more FPS: it depends
on your PC and the game. And we do not trade Windows protections for performance.

## How undo works

```mermaid
flowchart LR
  A[Pick] --> B[Review] --> C[Save the<br>current value] --> D[Apply]
  D -. Undo .-> E[Exact previous<br>value restored]
```

The previous value is saved **before** each change. If it cannot be saved, the change is not made. You can also create a
Windows restore point first.

- **To undo:** open **Active changes** and choose **Undo** on one setting, or **Undo everything**.
- **Apps** are installed again, from Windows itself or from the Microsoft Store. Data they kept on the PC may be lost.
- **Cleanup:** what you delete there does not come back. It does not go to the Recycle Bin.
- **Recall:** Windows deletes the snapshots you already have, and nothing can bring those back.
- **Before uninstalling WinClean**, undo what you do not want to keep: uninstalling undoes nothing. The uninstaller warns you.

## Real figures, no promises

<img alt="Before and after: memory in use, running processes and startup programs, with the history below" src="docs/readme/history-en.webp" width="100%">

WinClean measures your PC just before the first change and shows today's figures next to it. Below is the history of everything
you have applied and undone. The example shows a simulated PC.

## What it will never touch

Microsoft Defender · Windows Firewall · Windows Update · SmartScreen · UAC · WebView2

There is no hidden switch for these. A slightly lighter PC is not worth a less secure one.

## What Windows does not allow

Many tools promise to switch everything off. According to Microsoft's own documentation, that is not possible:

| | The real limit |
|---|---|
| **Telemetry** | Home and Pro always send "required" data. Only Enterprise, Education and Server can turn it off. [Source](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system) |
| **Copilot** | The old "turn off" policy is deprecated and does not cover the new app, so WinClean uninstalls the app. Copilot inside Edge and Office stays. [Source](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| **Windows Home** | Microsoft documents most of these settings only for Pro, Enterprise and Education. They may have no effect on Home, so WinClean says so and does not tick them. Edge settings and apps do not have that limit. [Source](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy) |
| **Services** | We found no Microsoft page that recommends switching off services on a home PC, so WinClean does not touch them. |
| **Recall** | The policy is listed for Pro, Enterprise and Education, not for Home. [Source](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |

If a setting cannot be verified in official documentation, it does not go in.

## Status

- [x] Interface in English and Spanish, light and dark
- [x] Installer built, installed and started on Windows by CI
- [x] Engine that saves first and can undo, and checks each value after writing it
- [x] Levels and manual mode connected to real settings, and "Undo everything"
- [x] Copilot, Recall, preinstalled apps, startup, background, animations and games: 48 settings
- [x] History, and before and after
- [x] Cleanup of temporary files, crash dumps and the Recycle Bin
- [x] Program uninstaller that looks for leftovers
- [x] Search, a list for another PC, notice of reverted changes and a switch for each program that starts with Windows
- [x] New versions offered and installed from the app
- [ ] Every setting confirmed on real Windows 10, 11 Home and 11 Pro
- [ ] Signed installer, and `winget`

CI runs on Windows Server. On every change it applies and undoes the registry settings on a real machine and checks that
everything ends up identical, deletes test temporary files, uninstalls test programs and updates WinClean while it is open. What comes next is in the [roadmap](docs/ROADMAP.md).

## Questions

<details>
<summary><b>Will it make my PC faster?</b></summary>

It depends on your PC, so WinClean makes no promises. It shows real figures from before and after, so you can judge.
</details>

<details>
<summary><b>Does it free RAM, clean the registry or clear the browser cache?</b></summary>

No. Forcing memory out makes Windows load it again, cleaning the registry can break programs, and the browser cache is better
cleared from the browser itself. WinClean only does what it can explain with a Microsoft page.
</details>

<details>
<summary><b>Why does it need administrator rights?</b></summary>

Some settings apply to the whole computer, and Windows only lets an administrator change them.
</details>

<details>
<summary><b>Can it switch off the programs that start with Windows?</b></summary>

Yes, under **Startup and services**. WinClean keeps an exact copy of the entry before removing it, so you can switch it on again there or
with "Undo everything". Those of the Microsoft Store and of Windows itself are switched off on the Windows page, which it opens for
you. A program can ask to start again when you open it: you will see it in the list.
</details>

<details>
<summary><b>Does it connect to the internet?</b></summary>

Only to update itself. When it opens, it asks GitHub which version is the latest, and it downloads that version if you press
**Update**. It sends nothing about you or your PC, but GitHub sees your IP address, like any website. You can switch the check
off: click the version number, bottom left.

There is no telemetry. The installer may download WebView2, the Microsoft
component that draws the window, if your computer does not have it.
</details>

## Build it yourself

You need [Node 22](https://nodejs.org), [Rust](https://rustup.rs) and the C++ Build Tools for Windows.

```bash
npm ci
```

```bash
npm run tauri dev
```

| Folder | What is inside |
|---|---|
| `src/` | Interface, in TypeScript with no framework |
| `src-tauri/` | The window and the commands the interface may call |
| `crates/winclean-core/` | The logic, separate so it can be tested without Windows |

The design decisions are in the [project plan](docs/PLAN.md) (in Spanish).

## Contributing

You do not need to know Rust. The most useful thing right now is to **try it and [say what works and what does
not](../../issues/new/choose)** on your version of Windows. To suggest a setting, include the Microsoft page that documents it.

[How to contribute](CONTRIBUTING.md) · [Roadmap](docs/ROADMAP.md) · [Report a security problem](SECURITY.md)

## License

[MIT](LICENSE). WinClean is not affiliated with Microsoft. Windows, Copilot and Recall are names of Microsoft products.
