<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/png/altess-banner.png">
  <img src="assets/brand/png/altess-banner-light.png" alt="Altess: a stone tower whose door is lit by a line of light that ends in a ring" width="100%">
</picture>

**A native Steam client for Linux and Windows, for people who want their library without a browser around it.**

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-5b7a99)](LICENSE)
[![Platforms: Linux and Windows](https://img.shields.io/badge/platforms-linux%20%7C%20windows-5b7a99)](#installation)
[![Colony app: game](https://img.shields.io/badge/Colony-game-5b7a99)](https://github.com/Project-Colony/Colony)

</div>

Valve's Steam client draws its pages with an embedded Chromium. Altess is written in Rust and draws the store, your
library, downloads, friends and chats itself. Its default theme follows the layout of the Steam client, so you find
things where you know them.

> **Status:** release candidate. The library, the store, Steam Cloud and starting games have been used on Linux with a
> real account. The payment, trades, invitations, Family View, group roles, controller layouts and installing on a second
> computer have not. Voice chat isn't connected: its buttons open Steam's web chat. The Windows version is only built and
> tested in CI, nobody has reported on it yet.

<table>
  <tr>
    <td width="50%"><img src="docs/media/library.jpg" alt="The library home page"></td>
    <td width="50%"><img src="docs/media/game.jpg" alt="The page of a game"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/media/store.jpg" alt="The front page of the store"></td>
    <td width="50%"><img src="docs/media/friends.jpg" alt="The friends page with a chat"></td>
  </tr>
</table>

You can look around without an account: `altess --demo` opens Altess with invented data. The pictures show it.

## Next to Valve's client

![Steam and Altess starting side by side. The page of the store is complete after 19.8 seconds in Steam and after 3.8 seconds in Altess.](docs/media/compared-with-steam.webp)

| | Steam | Altess |
|---|---:|---:|
| Page of the store complete, in the film | 19.8 s | 3.8 s |
| Window ready | 17.2 s | 1.4 s |
| Memory | 1,636 MB | 235 MB |
| Processes | 28 | 1 |
| Processor, when nobody touches the computer | 29.6 % of a core | 1.3 % of a core |

Measured on 28 December 2026 on Arch Linux with a Ryzen 7 5800X3D and an RTX 5080, right after a restart and with the
same account. Both clients were opened five times in turn, and their files were dropped from memory before each start.
Apart from the film, the numbers are medians of the last four: another program was still closing during the first.
"Ready" means that Steam shows its main window, and that Altess has your library. Memory and processor were read from 45
seconds after that, with the front page of the winter sale open in both. Altess was at commit 7cfff47f.
In the film, the name of the account and the wallpaper are hidden, and the picture of Altess stands still from 7 seconds on.

## What it does

- Installs, updates, moves and backs up games, and starts them through Proton or natively. It downloads Proton and the
  Steam runtimes when a game needs them.
- Keeps saves in step with Steam Cloud, and says so when a game has reached its limit there.
- Shows the store, the community, the Workshop and the Market. On Linux the cart and the payment open in a window with
  Steam's own site; elsewhere they open in your browser.
- Has friends, group chats, emoticons, stickers and pictures.
- Has Big Picture for a controller (`altess --bigpicture`) and an overlay in games (Shift+Tab).
- Takes [themes](docs/THEMING.md) and [plugins](docs/plugins.md).

[Features](docs/features.md) compares all of it with Valve's client, gaps included.

Before the first start of a game with anti-cheat, Altess asks how to start it. Valve's official client is the safe answer,
and Altess does not touch the game then. On Linux, keep
Steam installed: Altess uses its files for Proton, for Steam's DRM and for those games.

## Installation

Take the file for your system from the [latest release](https://github.com/Project-Colony/Altess/releases/latest).

| System | File | How |
|---|---|---|
| Arch Linux | `altess-bin-*.pkg.tar.zst` | `sudo pacman -U` and the file |
| Debian 12, Ubuntu 22.04, Mint 21 and newer | `altess_*_amd64.deb` | `sudo apt install ./` and the file |
| Fedora | `altess-*.x86_64.rpm` | `sudo dnf install ./` and the file |
| SteamOS, Bazzite and other Linux systems | `Altess-*-x86_64.AppImage` | Make it executable and open it |
| Windows | `Altess-Setup-*.exe` | Open it. The file isn't signed, so Windows warns about an unknown publisher |

There are also a Flatpak, which can't start games through your installed Steam, a `.tar.gz` for Linux and a portable zip
for Windows. On Windows, Altess updates itself. On Linux, install the newer file the same way. Altess isn't in the
[Colony](https://github.com/Project-Colony/Colony) launcher yet.

### Build from source

You need [Rust](https://rustup.rs), and on Debian and Ubuntu `libudev-dev`.

```bash
git clone https://github.com/Project-Colony/Altess
cd Altess
cargo build --release -p altess -p steamhost -p vk_overlay -p html_shim -p html_helper
target/release/altess
```

Windows games that Altess starts without Valve's engine need two more files beside the program, built with MinGW:

```bash
rustup target add x86_64-pc-windows-gnu i686-pc-windows-gnu
cargo build --release -p steamclient --target x86_64-pc-windows-gnu
cargo build --release -p steamclient --target i686-pc-windows-gnu
cp target/x86_64-pc-windows-gnu/release/steamclient.dll target/release/steamclient64.dll
cp target/i686-pc-windows-gnu/release/steamclient.dll target/release/steamclient32.dll
```

Trailers and recordings need `ffmpeg`, their sound `libpulse`, and Steam's own pages `webkit2gtk-4.1`.

### Coming from Aurora

The first start copies Aurora's settings and sign-ins, and leaves Aurora as it was. Games and Proton prefixes that Aurora
keeps in its own folder are used where they are, so keep `~/.local/share/steaminrust` while Altess needs them. If Aurora
stopped in the middle of moving a game, let Aurora finish that first. If you never chose a theme in Aurora, Altess starts
with Steam Desktop; Settings › Appearance has Aurora's look too.

## Documentation

- [Features](docs/features.md), and how games start
- [Steam features in games](docs/steam-compatibility.md)
- [Themes](docs/THEMING.md) and [plugins](docs/plugins.md)

## Privacy

Altess has no telemetry and sends no crash reports.

| Data | Where it goes |
|---|---|
| Your password and Steam Guard code | To Steam only. They are not saved. |
| The sign-in | In the keyring of your computer, or in a file only you can read when there is none |
| Settings, notes and the log | In your configuration and data folders, under `altess` |
| What you do on Steam | To Steam's servers, as with Valve's client |

Outside Steam, Altess asks GitHub for new versions, `open.er-api.com` for exchange rates when you compare the prices of
gifts, YouTube for the preview picture of a video, and IsThereAnyDeal for prices if you give it your own key. On a
computer without a color font for emoji, it loads their pictures from `cdn.jsdelivr.net`.

## Credits

Altess is built on [Aurora](https://github.com/mollie2999/Aurora) by mollie2999 and its contributors, which is built on
[SteamInRust](https://github.com/madonchik123/SteamInRust) by madonchik123. Their commits are in the history of this
repository.

Fonts: [Noto Sans](https://notofonts.github.io), [Geist](https://github.com/vercel/geist-font) and
[Inter](https://rsms.me/inter/). Icons: [Phosphor](https://phosphoricons.com). Protocol definitions:
[SteamDatabase/Protobufs](https://github.com/SteamDatabase/Protobufs).

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). The parts that come from Aurora and SteamInRust were published under the
[MIT license](LICENSE-MIT), and its notice stays with them.

Altess is not affiliated with Valve. Steam is a trademark of Valve Corporation.
