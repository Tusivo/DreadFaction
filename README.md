<div align="center">

<img src="crates/app/assets/icon/dreadfaction-256.png" alt="DreadFaction icon" width="112">

# DreadFaction

This will be a very lightweight version of Microslop Beans.

A native Microsoft Teams chat client written in Rust, with one all-black AMOLED theme.

**A fork of [Rusty Teams](https://github.com/danieldaeschle/rusty-teams) by Daniel Däschle.**

[Download](https://github.com/tusivo/DreadFaction/releases/latest) ·
[What it does](#what-it-does) ·
[Shortcuts](#keyboard-shortcuts) ·
[Build](#build)

<img src="docs/screenshots/chat.png" alt="Chat list and conversation, shown with made-up demo data" width="900">

</div>

> Unofficial. Not affiliated with or endorsed by Microsoft. It uses the same web APIs as the
> Teams web app, which can change at any time.

## Contents

- [What it does](#what-it-does)
- [What is different from Rusty Teams](#what-is-different-from-rusty-teams)
- [Look](#look)
- [Get it](#get-it)
- [Updates](#updates)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Your data](#your-data)
- [Build](#build)
- [Project layout](#project-layout)
- [Credit](#credit)

## What it does

**Chat**

- One-to-one chats, group chats, teams and channels with posts and threads
- Pins, folders, favourites, saved messages, unread tracking and chat list filters
- A chat list you can drag wider or narrower
- A profile card when you point at someone: status, last seen, contact details and a quick message
- Reactions, replies, forwarding, editing and translation of messages
- Search over chats, people and channels, backed by a local cache

**Writing**

- Formatting, Markdown, code blocks, tables, links
- Emoji, GIFs, stickers, mentions and file attachments
- Drafts and scheduled send
- Rewrite a draft or ask about a chat with Microsoft Copilot, where your account has it

**Calls and meetings**

- Voice and video calls, meetings and screen sharing
- Background blur and effects, noise suppression
- Live captions, raise hand, lobby, hold to talk

**Everything else**

- Outlook calendar and activity feed
- Desktop notifications and a tray icon
- Several accounts: start the app with `--account work` to keep a second one apart
- English, German, Spanish, French, Italian, Dutch, Polish and Brazilian Portuguese

Work and school accounts get all of the above. Personal Microsoft accounts get chat only.

<div align="center">
<img src="docs/screenshots/calendar.png" alt="Week view of the calendar, shown with made-up demo data" width="900">
</div>

## What is different from Rusty Teams

| | DreadFaction |
|---|---|
| Theme | One AMOLED theme, nothing else to choose |
| Chat list | Follows the *Comfy* or *Compact* density, like the messages |
| Calendars | Outlook only. Google, CalDAV and ICS calendars are gone |
| AI agents and MCP server | Removed. Microsoft Copilot is still there |
| Mermaid diagrams | Removed from the Markdown preview |
| Updates | Signed releases from this repository, installed by the app itself |
| Build | Fully optimized release build, a single Windows exe |

## Look

- Pure black background, soft off-white text, a muted accent
- **Settings → Chats → Message density**: *Comfy* gives roomy messages and a roomy chat list,
  *Compact* tightens both
- Two app icons, *DreadFaction* and *Ember*, under **Settings → Appearance**

## Get it

You need Windows and the Microsoft Edge WebView2 runtime, which Windows 11 includes. The app
uses it for signing in.

There are two downloads on [Releases](https://github.com/tusivo/DreadFaction/releases/latest):

- **Installer:** `DreadFaction-Setup-<version>.exe` installs into Program Files, adds a Start
  menu entry and can be removed under **Settings → Apps**. Windows asks for administrator
  permission.
- **Portable:** `DreadFaction-<version>-windows-amd64.exe` runs from any folder you can write to.

Windows may show a SmartScreen warning, because neither has a Windows code-signing
certificate. Choose **More info**, then **Run anyway**.

To try it without an account, start it with made-up data:

```powershell
.\DreadFaction-<version>-windows-amd64.exe --demo
```

## Updates

The app looks for a new release shortly after it starts and every six hours after that. It
installs one only when you are idle: the window is in the background, nothing is typed or
sending, and you are not in a call. Then it restarts.

An installed copy downloads the same way, but waits for you: click the update button in the
title bar, and Windows asks for permission to change Program Files.

**Settings → General** has a *Check now* button and a switch to turn automatic updates off.

Releases are signed. The app installs an update only when its `.sig` file matches
[release-public-key.txt](release-public-key.txt).

## Keyboard shortcuts

Press **Ctrl+.** in the app for the full list.

| Keys | Action |
|---|---|
| Ctrl+K | Search and switch chats |
| Ctrl+N | New chat |
| Ctrl+, | Settings |
| Ctrl++, Ctrl+-, Ctrl+0, Ctrl+mouse wheel | Zoom in, out, reset |
| Ctrl+1, 2, 3, 5 | Activity, Chats, Channels, Calls |
| Ctrl+Shift+4 | Calendar |
| Alt+Up, Alt+Down | Previous, next chat or channel |
| Ctrl+F | Find in chat |
| Ctrl+Up | Edit your last message |
| Ctrl+Shift+Enter | Schedule send |
| Ctrl+Shift+M | Mute or unmute |
| Ctrl+Shift+O | Camera on or off |
| Ctrl+Shift+H | Hang up or leave |
| Ctrl+Space | Hold to talk while muted |

## Your data

The app keeps its sign-in, cache and settings in `%APPDATA%\DreadFaction` and
`%LOCALAPPDATA%\DreadFaction`.

To remove the app, turn off **Auto-start** in Settings if you switched it on and quit the app
from the tray. Then uninstall it under Windows **Settings → Apps**, or delete the portable exe.
Delete those two folders to remove your accounts and settings too.

## Build

You need Rust (stable, MSVC), Visual Studio Build Tools with a Windows SDK, and git.

```powershell
pwsh scripts/build-windows.ps1
```

The exe lands in `target\dist`. A full release build takes about 15 minutes on a desktop PC.

Run it from source with demo data:

```powershell
cargo run -p app -- --demo
```

Test the crate you changed:

```powershell
cargo test -p app
```

To publish a release, set the version in `Cargo.toml` and push a matching tag such as
`v1.2.3`. The release workflow builds, signs with the `RELEASE_SIGNING_KEY` repository secret,
and publishes.

## Project layout

| Folder | What is in it |
|---|---|
| `crates/app` | Windows, views and settings screens |
| `crates/app-state` | What the screens show, and demo data |
| `crates/core` | Sync, sending and message handling |
| `crates/chatsvc`, `crates/graph`, `crates/session` | Talking to Microsoft's services |
| `crates/calling` | Audio, video and screen sharing |
| `crates/store` | The local database |
| `vendor` | Patched third-party code |

## Credit

DreadFaction is built on [Rusty Teams](https://github.com/danieldaeschle/rusty-teams) by
Daniel Däschle, used under the MIT licence. See [LICENSE](LICENSE).
