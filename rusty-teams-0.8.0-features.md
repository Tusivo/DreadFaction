# Rusty Teams 0.8.0 (Windows x64): feature reference

Rusty Teams is a third-party Microsoft Teams desktop client written in Rust. The executable names `github.com/danieldaeschle/rusty-teams` as its project and update source.

## How to read this document

- **Method:** static analysis only, using REA (PE headers, imports, resources, signature) and read-only text extraction from the executable. **The program was never run.**
- **Not decompiled:** no decompiler (Ghidra or IDA) is available on this machine. Features come from embedded interface text, control identifiers, source file paths, API addresses and tool descriptions.
- **What that means:** a feature listed here is present in the shipped file. Whether it works, or is enabled for your account or tenant, has not been tested.
- The binary also contains demo data. It has been left out unless it points to a real feature.

## Contents

1. [File facts](#1-file-facts)
2. [Sign-in and accounts](#2-sign-in-and-accounts)
3. [Navigation and window](#3-navigation-and-window)
4. [Chats and channels](#4-chats-and-channels)
5. [Composing messages](#5-composing-messages)
6. [Reading and acting on messages](#6-reading-and-acting-on-messages)
7. [Files and media](#7-files-and-media)
8. [Teams and channel management](#8-teams-and-channel-management)
9. [Calls and meetings](#9-calls-and-meetings)
10. [Recording, transcripts and recap](#10-recording-transcripts-and-recap)
11. [Calendar](#11-calendar)
12. [Activity, search and notifications](#12-activity-search-and-notifications)
13. [AI features and agents](#13-ai-features-and-agents)
14. [Local MCP server](#14-local-mcp-server)
15. [Settings](#15-settings)
16. [Keyboard shortcuts](#16-keyboard-shortcuts)
17. [Slash commands](#17-slash-commands)
18. [Startup, updates, data and diagnostics](#18-startup-updates-data-and-diagnostics)
19. [Technical makeup](#19-technical-makeup)
20. [Limits and things to watch](#20-limits-and-things-to-watch)

---

## 1. File facts

| Item | Value |
|---|---|
| File | `rusty-teams-0.8.0-windows-amd64.exe` |
| Size | 183,313,408 bytes |
| SHA-256 | `975a178923f5dfe75b7df0a47f3dd30b1a438cbe2eb2877af074f4e70d1fd369` |
| Format | PE32+ (x86-64), 9 sections, no appended data |
| Signature | No embedded Authenticode signature |
| Imports | 594 functions from 39 DLL entries |
| Interface languages | English, German, Spanish, French, Dutch |

## 2. Sign-in and accounts

- Signs in through a **Teams session browser**: its own profile of Chrome, Edge, Brave, Helium, Firefox or Zen, hidden after sign-in.
  - "Automatic" uses your default browser if it is Chromium- or Firefox-based.
  - Changing the browser restarts the app.
- Work and school accounts, guest organisations, and switching between organisations.
- Sign-out removes the sign-in, cached chats, drafts and app settings from the device. Chats stay in Teams. It hangs up any active call.
- Connection banner states: connecting, reconnecting, offline, sign-in required, live updates unavailable, last synced time.
- **Personal Microsoft accounts:** the interface says they are "not supported yet". The code also holds a partial path for personal Teams Free (see [section 20](#20-limits-and-things-to-watch)).

## 3. Navigation and window

- Left rail: **Activity, Chat, Teams, Calendar, Calls, Agents**.
- Quick switcher to search and jump to chats and channels.
- Pop a chat out into its own window, and pop it back in.
- Zoom in, out and reset.
- System tray: Open, Notifications, Do not disturb, Mute sound, Quit.
- Close to tray, and confirm before quitting during a call.
- Single-instance handling.
- Keyboard shortcuts dialog.

## 4. Chats and channels

**Chat list**
- 1:1, group and meeting chats. New chat, group naming, group picture.
- Pinned chats, custom sections (create, rename, move, delete, collapse all), folders.
- Hide, mute, mark read or unread, mark all as read, leave chat, remove chat history.
- Filters: text, Unread, @Mentions, Chats, Meeting chats, Muted.
- Optional message previews. Muted items can have their own section.
- Quick views: **Mentions, Saved, Drafts**.

**Members**
- Add people, with a choice of how much history they see (none, a number of days).
- Remove members. View profile cards.

**Channels**
- Teams and channel list, hidden teams, show more or fewer channels.
- Threaded posts and replies, follow posts.
- Per-channel notifications: banner and activity, activity only, off.
- Channel details panel, channel tabs, and the channel file library.

**Profile cards**
- Chat, audio call, video call, schedule meeting, email, copy email.
- Organisation level and reports.
- "Notify when available" and follow presence.

## 5. Composing messages

**Formatting**
- Bold, italic, underline, strikethrough, superscript, subscript, small/normal/large text, font size.
- Text and highlight colour, clear formatting, indent.
- Headings, paragraph, bulleted and numbered lists, quote, horizontal rule.
- Inline code and code blocks with a language picker.
- Tables: insert, add or delete rows and columns.
- Links, paste as plain text, expanded compose box.
- Optional Markdown mode.

**Content**
- @mentions, including Everyone.
- Emoji with skin tones, recent emoji, emoticons, large "jumbo" emoji.
- GIFs (GIPHY) and stickers.
- Attachments: upload from this device, or attach cloud files (recent and searchable).
- Images, link previews, meeting join links.
- Channel **posts** and **announcements** (headline, colour theme or picture).

**Delivery**
- Scheduled send, with presets or a custom date and time. Edit or change scheduled messages.
- **Important** and **Urgent** delivery. Urgent notifies every 2 minutes for 20 minutes.
- Drafts are kept, and there is an outbox for unsent messages.
- Up arrow at the start of the box edits the last message (configurable).

**Rewrite**
- Rewrite, proofread, make concise or longer.
- Tones: casual, professional, confident, enthusiastic, or a custom instruction.

## 6. Reading and acting on messages

- Reply, reply with quote, forward (including multi-select).
- Edit and delete.
- Reactions, with customisable default reactions.
- Save and unsave.
- Pin in chat or channel, with a pin banner.
- Copy text, copy link, share to Outlook.
- Mark as unread.
- Turn notifications for a message or thread on or off.
- Read receipts and acknowledgement of urgent messages.
- Typing indicators and presence.
- **Translation:** ask first, auto-translate all, or never. Choose a target language, exclude languages, and switch between original and translation.
- **Adaptive Cards:** inputs, actions, refresh, charts, tables, carousels, code blocks, media, icons.
- Find in chat, jump to last read or newest.

## 7. Files and media

- Shared tab per chat, and a library browser for channels (new folder, upload, open in SharePoint).
- File types recognised: Word, Excel, PowerPoint, PDF, images, video, ZIP, Loop components.
- Downloads to the Downloads folder, or a save dialog if you turn that on.
- Text file preview, with download and open-in-browser fallbacks.
- Image viewer: zoom, rotate, copy, save, open, forward, previous/next.
- Inline video playback.

## 8. Teams and channel management

- Create channels, including private channels.
- Edit and delete channels.
- **Manage team** page for owners, members and team settings.
- Pin, show or hide channels, and copy channel links.

## 9. Calls and meetings

**Starting and joining**
- Audio and video calls, group calls, meet now.
- Join with a meeting ID and passcode, or from a link or calendar.
- Pre-join screen to choose camera, microphone, speaker and background.
- Incoming call window: accept audio, accept video, decline.
- Meeting reminders with join and snooze.
- Calls page: history, speed dial, filtering.
- Test call (echo bot) for speaker and microphone.

**Call controls**
- Mute, camera, push to talk (Ctrl+Space).
- Hold and resume, transfer, consult before transfer.
- Raise and lower hand, live reactions.
- Meeting chat panel.
- Leave, or end the meeting for everyone.

**Screen sharing**
- Entire screen, a chosen screen, or a single window.
- Include computer sound.
- "Show me over my content", optimise for motion.
- Zoom on shared content, pop out the shared stage.
- Open a meeting whiteboard.

**Layouts and view**
- Gallery, speaker and focus-on-content layouts, plus full screen.
- Pin for me, spotlight for everyone, fit or fill frame, hide a person.
- Hide people without video, hide yourself, hide the timer, chat bubbles.
- Mini window and separate call window.

**Audio and video processing**
- Noise suppression (the DeepFilter library is included), automatic mic sensitivity, music mode.
- Background blur, built-in or uploaded background images (local person segmentation).
- Auto framing, brightness adjustment, soft focus, mirroring, video quality.
- Warnings for an unstable network or overloaded computer, with one-click fixes.

**Organiser and moderation**
- Lobby: admit, deny, admit all.
- Mute one or all, remove participants, lower hands.
- Lock or unlock the meeting.
- Allow or disable attendee microphone and camera.
- Change roles.
- Meeting options, including who can bypass the lobby (everyone, my org and trusted orgs, my org, my org without guests, invited people, only me).
- Breakout rooms: join an assigned room and return to the main meeting.
- Invite people and copy join information.

## 10. Recording, transcripts and recap

- Start and stop recording, record audio only, or transcription only.
- Recording notice with consent. Microphone and camera stay off until you accept.
- Recordings are saved to the organiser's OneDrive, with a link in the meeting chat.
- **Live captions**, with a spoken-language choice, size and position. Languages listed: English (US/UK), German, French, Spanish, Italian, Dutch, Portuguese (Brazil), Japanese, Chinese (Simplified), Swedish, Polish.
- **Recap tab:** play, download, share or delete the recording.
- Transcript view with search, and download as `.vtt` or `.docx`.
- Attendance report (unless your organisation has turned it off).
- "Recap ready" notifications.

## 11. Calendar

**Views and events**
- Day, work week, week and month views, mini month, calendar list.
- New meeting: title, people, date, start and end, repeat, details, Teams link.
- Availability and schedule lookup.
- Event card: accept, tentative or decline (occurrence or series), message the organiser, email guests, view attendees and tracking.

**Calendar sources**

| Source | Access |
|---|---|
| Outlook (Microsoft mailbox) | Read and write, default home calendar |
| Google Calendar | OAuth sign-in. Built-in client or your own client ID and secret. Optional dual-write. |
| CalDAV | App password. Templates for Nextcloud, Fastmail and iCloud. |
| ICS subscription | Read-only |

**Settings:** default view, work days, work hours, time scale, weekend behaviour, first day of the week.

## 12. Activity, search and notifications

**Activity feed**
- Filters: All, @Mentions, Unread, Replies, Reactions, Missed calls.

**Search**
- Across chats and channels, including server-side search.
- Filters such as "has attachment" and "@Mentions".

**Notifications**
- Custom toast windows with Reply, Mark as read, Join, Snooze, Accept and Decline.
- Position on screen, message preview on or off, test notification.
- Separate choices for chat, meeting chat, channels, and likes and reactions.
- Sounds: notification, urgent and ringtone choices. Option to silence when busy.
- Flash the taskbar. Hide notifications during calls.

**Status**
- Available, Busy, Do not disturb, Be right back, Away, appear offline, reset.
- Status message with an expiry.
- Work location for today: office or remote.

## 13. AI features and agents

**Copilot and chat assistant**
- Ask questions about a chat. The built-in instruction tells the model to use only the chat's messages.
- Suggested replies and rewrite in the composer.
- Microsoft 365 Copilot endpoints are present. Using Microsoft Copilot needs the licence.

**Other model providers**
- Anthropic API, OpenAI-compatible endpoints, OpenRouter, and local servers (defaults `127.0.0.1:11434` for Ollama, `127.0.0.1:8080`).
- The interface says the model and key are stored in the local app database.

**Coding agents**
- Detects or configures **Claude, Copilot, Codex, Cursor and Antigravity** command-line tools, plus custom commands.
- Runs on this computer or in a WSL distribution.
- Built-in actions include **Answer this** and **Build this** on a message. You can add your own actions, prompt templates and extra arguments.
- Start a new session or send to a recent one, pick a working directory, stop, retry or open the session.
- Agents panel and notifications. Interrupted runs can be resumed, and agents can schedule their own wake-up.
- An agent gets the message, its sender and up to 20 earlier messages.
- Agents can **propose** replies, posts, reactions and meetings, which you accept, edit or discard.

## 14. Local MCP server

The app can run an MCP server on `127.0.0.1` so agents on this computer can use your Teams data. It has a configurable port and access tokens.

**Tools**

| Tool | Purpose |
|---|---|
| `list_chats`, `list_channels` | List the conversations you allowed |
| `read_messages` | Read a chat, channel or thread (default 30, max 200) |
| `recent_messages` | New messages across allowed conversations (default 50, max 200) |
| `search_messages` | Word-prefix search, `from:name` filter |
| `get_image` | Fetch an image from a message |
| `write_message` | Send or propose a message, with mentions and up to 4 images |
| `add_reaction` | Add or propose a reaction |
| `ask_free_writing` | Request a time window to write without review (5 to 480 minutes) |
| `wait_for_event` | Follow new messages and proposal outcomes |
| `schedule_wakeup` | Resume an app-started agent session later |
| `list_meetings` | Calendar meetings (default 7 days, max 62) |
| `get_transcript` | A meeting transcript |
| `find_availability` | Free/busy for up to 20 people |
| `create_meeting` | Create or propose a meeting (up to 50 attendees) |

**Permissions (Settings > MCP)**
- You choose which chats and channels are visible.
- Separate switches for writing, review before sending, calendar, organising meetings and transcripts.
- "Review before sending" is on by default.
- The app can add itself to the configuration of Claude Code, Codex, Copilot, VS Code and Cursor, including under WSL.

## 15. Settings

| Page | Options |
|---|---|
| General | Auto-start, open in background, close to tray, tray icon, quit confirmation, save location, link browser, session browser, translation |
| Appearance and accessibility | Theme (light, dark, high contrast, follow system), colour scheme (e.g. Indigo, Rose, Orange sherbet, Periwinkle), app icon, language, region, time format, first day of week |
| Chats and channels | Message density, Enter key behaviour, Markdown, Up arrow behaviour, right-click actions, muted section, read receipts |
| Notifications and activity | See [section 12](#12-activity-search-and-notifications) |
| Calendar / Calendar accounts | See [section 11](#11-calendar) |
| Calls / Devices | Ringtones, speaker, microphone, noise suppression, mic sensitivity, music mode, video effects, test call |
| Agents | CLI agents, actions, writing and rewrite provider |
| MCP | See [section 14](#14-local-mcp-server) |
| Help / About | Diagnostics, support packages, version |

Settings are searchable. Regions listed: AT, AU, BR, CA, CH, CZ, DE, DK, ES, FI, FR, GB, IE, IN, IT, JP, NL, NO, PL, SE, US.

## 16. Keyboard shortcuts

**General and navigation**

| Action | Keys |
|---|---|
| Search and switch chats | Ctrl+K |
| Go to a chat or channel | Ctrl+G |
| New chat | Ctrl+N |
| Pop out selected chat | Ctrl+Enter |
| Keyboard shortcuts / Settings | Ctrl+. / Ctrl+, |
| Zoom in / out / reset | Ctrl+= / Ctrl+- / Ctrl+0 |
| Activity, Chats, Channels, Saved, Calls, Agents | Ctrl+1, 2, 3, 4, 5, 6 |
| Calendar | Ctrl+Shift+4 |
| Previous / next chat or channel | Alt+Up / Alt+Down |
| Previous / next unread | Ctrl+Alt+Up / Ctrl+Alt+Down |
| Go to compose box | Ctrl+R |
| Open filter | Ctrl+Shift+F |
| Filter: unread / chats / meeting / muted / clear | Ctrl+Alt+U / C / B / Q / Z |
| Status: Available / Busy / DND / BRB / Away | Alt+Shift+Q / Y / U / K / W |

**Messages and composer**

| Action | Keys |
|---|---|
| Find in chat | Ctrl+F |
| Reply to message under pointer / last message | Alt+R / Alt+Shift+R |
| Edit last message | Ctrl+Up |
| Jump to last read or newest | Ctrl+J |
| Bold / italic / underline | Ctrl+B / I / U |
| Strikethrough / inline code | Ctrl+Alt+X / Ctrl+Shift+C |
| Expand compose box | Ctrl+Shift+X |
| Paste as plain text | Ctrl+Shift+V |
| Schedule send | Ctrl+Shift+Enter |
| Code block / quote | Ctrl+Shift+B / Ctrl+Alt+4 |
| Heading 1, 2, 3 / paragraph | Ctrl+Alt+1, 2, 3 / Ctrl+Alt+P |
| Insert / delete table row or column | Ctrl+Alt+= / Ctrl+Alt+- |

**Calls**

| Action | Keys |
|---|---|
| Accept video / audio / decline | Ctrl+Shift+A / S / D |
| Join from reminder | Ctrl+Shift+J |
| Hang up or leave | Ctrl+Shift+H |
| Mute / camera | Ctrl+Shift+M / O |
| Share menu or stop sharing | Ctrl+Shift+E |
| Raise or lower hand | Ctrl+Shift+K |
| Background blur / lobby list | Ctrl+Shift+P / Y |
| Live captions | Alt+Shift+C |
| Start audio / video call | Alt+Shift+A / V |
| Full screen | F11 |
| Shared content zoom in / out / reset | Alt+Shift+= / - / 0 |
| Hold to talk while muted | Ctrl+Space |

## 17. Slash commands

`/available`, `/busy`, `/dnd`, `/brb`, `/away`, `/offline`, `/reset`, `/goto`, `/leave`, `/mute`, `/unmute`, `/schedulemessage`, `/settings`, `/shortcuts`

## 18. Startup, updates, data and diagnostics

**Command-line options** (found as text; behaviour not tested)

| Option | Apparent use |
|---|---|
| `--autostart` | Used by the Windows startup entry (`HKCU\...\CurrentVersion\Run`) |
| `--open-conversation` | Open a given conversation |
| `--account`, `--refused-org` | Organisation selection, apparently internal restarts |
| `--database`, `--endpoint` | Custom session (sign-out is disabled in this mode) |

**Environment variables**
- General: `RUSTY_TEAMS_DEBUG_LOG`, `RUSTY_TEAMS_DISABLE_UPDATES`, `RUSTY_TEAMS_FRAME_LOG`, `RUSTY_TEAMS_MCP_PORT`, `RUSTY_TEAMS_RELAUNCH`
- Google: `TEAMS_GOOGLE_CLIENT_ID`, `TEAMS_GOOGLE_CLIENT_SECRET`
- Calling: `CALLING_AUDIO`, `CALLING_AUDIO_FILE`, `CALLING_AUDIO_DUMP`, `CALLING_VIDEO`, `CALLING_TRACE`, `CALLING_DATA_CHANNEL`, `CALLING_REGISTRATION`
- Transport: `TEAMS_PAGE_FETCH`, `TEAMS_PAGE_TROUTER`, `TEAMS_RELAY_HOST`
- Demo: `TEAMS_DEMO_OFFLINE`, `TEAMS_DEMO_CALL`, `TEAMS_DEMO_RING`, `TEAMS_DEMO_RING_KIND`, `TEAMS_DEMO_PROFILE_DELAY_MS`, `TEAMS_DEMO_UPDATE`
- Proxy: standard `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, and Windows proxy settings

**Modes:** the code also has a demo mode and a read-only mode, which blocks sending, editing, calls and meeting changes.

**Updates:** checks the GitHub releases feed and expects a release signature. An installed copy updates itself; other copies open the release page.

**Local data:** SQLite cache (`cache.sqlite3`, `cache-personal.sqlite3`), `account-context.json`, a `WebView2` folder, `diagnostics.log`, `crash.log`, call dumps, call reports and support bundles. The Windows credential storage library is included.

**Support:** optional debug logging, scrubbed support packages, log clearing, client summary copy, and a pre-filled GitHub issue. The interface says nothing is uploaded automatically.

## 19. Technical makeup

| Area | Component |
|---|---|
| Interface | GPUI (`gpui-kit` 0.7.1), DirectX / DirectWrite |
| Async and network | Tokio, Reqwest, Hyper, Rustls, Tungstenite |
| Calling | libwebrtc, cpal, Media Foundation |
| Local ML | tract / ONNX Runtime bindings (segmentation), DeepFilter |
| Storage | SQLite (`rusqlite`) |
| MCP | `rmcp` 3.5.1 with `axum` |
| Web sign-in | External browser and WebView2 |

**App modules:** `app`, `app-base`, `app-call-model`, `app-state`, `app-ui-kit`, `agents`, `calling`, `chatsvc`, `core`, `graph`, `mcp`, `session`, `store`, `webview`.

**Main services contacted:** `teams.cloud.microsoft`, `teams.live.com`, `graph.microsoft.com`, `presence.teams.microsoft.com`, `chatsvcagg.teams.microsoft.com`, `substrate.office.com`, `augloop.office.com`, `statics.teams.cdn.office.net`, `googleapis.com`, `api.github.com`, and the model providers you configure.

## 20. Limits and things to watch

**Personal accounts.** The sign-in screen says personal accounts are unsupported, yet there is code for personal Teams Free with notices that only plain chat messages can be sent, and that deletes and reactions are unavailable. Treat it as incomplete.

**Security points worth knowing before use**
- This is an unofficial client, and the file has no embedded code signature.
- It uses your Teams web session to call Microsoft services. Check that your organisation allows this.
- With MCP review turned off, or during a free-writing window, agents send messages and create meetings **as you**.
- "Build this" and "Answer this" pass other people's messages to a coding agent on your computer. The prompts tell the agent to treat that text as data, but that is not a guarantee against prompt injection. The binary contains the flag text `--permission-mode acceptEdits` next to these prompts.
- Enabling meeting transcripts for agents sends spoken text to the agent's model provider.

**Not established by this analysis**
- Runtime behaviour, network traffic, and how tokens are protected.
- Which features depend on licences or tenant policy.
- Default values of most settings.
- Any feature that leaves no readable text in the binary.
