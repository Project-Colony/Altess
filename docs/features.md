# Features

Altess's features compared with Valve's Steam desktop client on
Windows and Linux.

**0** unavailable · **0.25** limited support · **0.5** usable with major gaps ·
**0.75** most common workflows covered · **1** covers the workflows Altess
targets for that feature. The table notes intentional exclusions, browser
handoffs, and Steam dependencies. Compatibility can vary by game, platform,
and package.

| Steam desktop feature | Altess / 1 | Coverage and limits |
| --- | ---: | --- |
| Sign-in and accounts | 1 | Password, Steam Guard, QR sign-in, and saved accounts. Sensitive account changes open Steam's website. |
| Steam Families | 0.75 | Shared library, family creation, invites, and member management. The family's playtime and requests can be read. Answering a request opens Steam's website. |
| Family View and parental controls | 0.75 | Closed games, closed parts of Steam, and playtime limits apply however something is opened or started, also without a connection. The PIN ends Family View until Altess closes. While Altess is closed, a running game uses up no playtime. The limits are changed on Steam's website. Tried with made-up accounts only. |
| Offline mode and reconnecting | 0.75 | Cached library, offline launches for supported games, and automatic reconnect. Steam's handling of reported offline playtime is unconfirmed. |
| Library and collections | 0.75 | Search, filters, non-Steam shortcuts, synced collections, and optional hiding of the What's new shelf. Steam's dynamic collections are filled by their filters; the Steam Desktop theme can make them and change their filters. |
| Downloads, installs, and storage | 1 | Queued and resumable downloads, drag reordering, scheduled updates, file verification, library moves, and backup and restore. Local network game transfers are outside Altess's scope. |
| Store and purchases | 1 | Search, trailers, wishlist, Discovery Queue, Points Shop, and review writing. The Steam Desktop theme has Steam's charts. Payment is handled on Steam's website, on Linux in Altess's own window. |
| Friends and chat | 0.75 | Friends list, presence, invites, direct messages, and group text chats. The Steam Desktop theme has the settings of a group chat: name and picture, channels, roles and their rights, invite links, invited and banned people. They have not been tried with a real account. Altess has no connection to Steam's voice servers yet: its buttons for voice chat open Steam's web chat in Chrome, Chromium or Edge. |
| Community | 0.75 | Activity feed, profile editing, game hubs, guides, discussions, and Steam groups. Posting and joining have not been tried with a real account. Some community actions still open Steam's website. |
| Workshop | 0.75 | Browse, subscribe, and download mods. With the Steam Desktop theme, a game's properties turn items off and set their load order, in the file that Steam's client uses, so a game that starts offline has them too. A collection is added to the subscriptions or replaces them in one step. Not yet tried with a real account. Collections are made and changed on Steam's website. Publishing support covers single-file uploads through the in-game API. |
| Inventory, trading, and Market | 0.5 | View inventory, check prices, list items, and send basic trade offers. The trade inbox and Market browsing open Steam's website. |
| Steam's own web pages | 0.75 | On Linux with WebKitGTK 4.1, signed in. The Steam Desktop theme shows them in the main window, the other themes in a second one. In that theme the address row leads from Altess's page to Steam's and back, and **Settings › Interface** can put Steam's store, community and profiles first. Payments use the second window. On Windows these pages open in the browser. |
| Steam Cloud | 1 | Per-game sync, conflict resolution with local backups, and viewing and deleting remote saves. |
| Game launch and Proton | 1 | Native Linux launches, per-game Proton selection, and installing Proton and the Steam Linux Runtimes. The windowless Steam host is the default when available. Altess asks how a game with anti-cheat starts. |
| In-game Steam features | 0.75 | Achievements, stats, lobbies, and other Steamworks features on supported routes. Altess's own implementation lacks Steam Datagram Relay for modern multiplayer. |
| Steam Input | 0.75 | Controller testing, calibration, per-game overrides, community layouts, and an editor for layouts with activators, action sets, layers, and mode shifts. What works in a game depends on the launch route. Layouts have not been tried with a real controller yet. |
| Shift+Tab overlay | 1 | In-game rendering on supported Windows games and via a Vulkan layer on Linux, with a window fallback on some launch paths. Includes notes, screenshots, and an FPS counter. An in-game browser is outside Altess's scope. |
| Desktop integration | 0.75 | Tray menus and a `steam://` link handler on Windows and Linux. On Linux also notifications through the desktop while the window is hidden, and starting with the session, in the tray if you like. The Flatpak has no link handler or autostart switch. |
| Settings, languages, and updates | 0.75 | English, French, Spanish, Russian, and Simplified Chinese UI. Windows installer updates automatically; Linux AppImage supports Gear Lever / `.zsync` updates. |
| Soundtracks | 0.75 | The Steam Desktop theme shows the tracks of an album and plays them, on Linux and with FFmpeg installed. The other themes only install albums. |
| Steam Broadcast | 0.25 | Altess can watch live broadcasts and the games of friends on Linux. Hosting broadcasts is unavailable. |
| Big Picture | 0.75 | Fullscreen Library, Store, Downloads, Friends, text chat, and settings with controller and keyboard navigation. |
| Remote Play | 0.25 | Invitations to Remote Play Together and Steam Link open in Valve's own programs. Altess streams no games. |
| Game Recording | 0.25 | In the Steam Desktop theme: plays what Steam recorded on this computer, cuts clips and exports them to MP4. Recording itself is Steam's, for games started through the official client. Not tried yet with a recording of Steam's own. |

Open Big Picture with the monitor button, the app menu, the controller's
Guide button while Altess is focused, or `altess --bigpicture`. Use
`--bigpicture=window` to open it in a window.

To try Altess's Deck interface on a desktop, use `altess --steam-deck`
(full screen) or `altess --steam-deck=window`. Press `F2` or click
**Quick Access** while Big Picture has focus. Press `Esc` to go back, `F1` for
the main menu, and `F11` to toggle fullscreen. The preview uses your normal
Altess library and settings; it does not emulate Deck hardware, claim a SteamOS
session, or activate system-level controls.

See [Steamworks compatibility](steam-compatibility.md) for in-game API
details and the [changelog](../CHANGELOG.md) for release history.

## How games start

Altess starts installed Steam games through the windowless Steam host by
default when Altess is online and the host is available. The host uses your
installed Steam engine for Steamworks and ownership checks.

On Linux, games with both builds installed use the native build by default.
**Manage › Compatibility** switches a game to Proton or to a specific Proton
version. On Windows, games run natively.

Altess installs, updates and removes Proton, the Steam Linux Runtimes and the
common redistributables (Visual C++, DirectX) itself: see **Settings ›
Library**. Proton and the runtimes can be moved to another library folder in
**Settings › Storage**. The files go into your Steam folder with the same
records, so the official client uses them too. When a game needs one that isn't
there, Altess asks before its first start and names the size. While the
official client is open, Altess leaves the installed ones to it.

Before the first start of a game with anti-cheat, Altess asks whether the
official Steam client or the windowless host starts it, and names the risk of
launch failures, kicks or bans on the host. It remembers the answer, and
**Manage › Launch route** changes it. The official client starts it without a
question when it is open already, or when there is no host.
Compatible games can also start when the host is unavailable.
