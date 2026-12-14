<div align="center">

<img src="crates/app/assets/icon/dreadfaction-256.png" alt="DreadFaction icon" width="112">

# DreadFaction

This will be a very lightweight version of Microslop Beans.

A native Microsoft Teams chat client written in Rust, with one all-black AMOLED theme.

**A fork of [Rusty Teams](https://github.com/danieldaeschle/rusty-teams) by Daniel Däschle.**

</div>

> Unofficial. Not affiliated with or endorsed by Microsoft. It uses the same web APIs as the
> Teams web app, which can change at any time.

## What it does

- Chats, group chats, teams and channels with posts, threads, pins, folders and unread tracking
- Rich composer: formatting, Markdown, emoji, GIFs, stickers, mentions, scheduled send, drafts
- Voice and video calls, meetings, screen sharing, background effects
- Calendar (Outlook, Google, CalDAV, ICS), activity feed, search over a local cache
- Notifications, tray icon, multiple accounts, optional MCP server for AI agents

## Look

- One AMOLED theme: pure black background, soft off-white text, a muted accent
- **Settings → Chats → Message density**: *Comfy* gives roomy messages and a roomy chat list,
  *Compact* tightens both
- Two app icons

## Get it

Download `DreadFaction-<version>-windows-amd64.exe` from
[Releases](https://github.com/tusivo/DreadFaction/releases). It is a single file: put it in any
folder you can write to and run it. There is no installer.

It needs the Microsoft Edge WebView2 runtime, which Windows 11 includes, for signing in.

Updates: the app checks this repository's releases, and **Settings → General** has a
*Check now* button. It replaces its own exe and restarts.

## Build

Rust (stable, MSVC), Visual Studio Build Tools with a Windows SDK, and git:

```powershell
pwsh scripts/build-windows.ps1
```

Releases are signed: the app installs an update only when its `.sig` matches
[release-public-key.txt](release-public-key.txt). The release workflow signs with the
`RELEASE_SIGNING_KEY` repository secret.

The exe lands in `target\dist`. `teams.exe --demo` (in `target\release`) opens the app with
made-up data and no account.

## Credit

DreadFaction is built on [Rusty Teams](https://github.com/danieldaeschle/rusty-teams) by
Daniel Däschle, used under the MIT licence. See [LICENSE](LICENSE).
