<p align="center">
  <img src="docs/media/banner.png" alt="Altess, a native Steam client" width="100%">
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="docs/features.md">Features</a> ·
  <a href="docs/THEMING.md">Themes</a> ·
  <a href="docs/plugins.md">Plugins</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

Altess is a Steam client for Linux and Windows, written in Rust. It draws the store, your library, downloads, friends and
chats itself, in one process, and has no Chromium in it. The Steam Desktop theme follows the layout of Valve's client.

It is unofficial and still in development. You can look around without an account: `altess --demo` opens it with invented
data.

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

## What you can do with it

Install, update, move and back up games, and start them through Proton or natively. Altess downloads Proton and the
Steam runtimes when a game needs them, and keeps saves in step with Steam Cloud.

Browse the store, the community, the Workshop and the Market. On Linux, the cart and the payment open in a window of
Altess that shows Steam's own site with WebKitGTK. Elsewhere they open in your browser.

Write with friends and groups, with emoticons, stickers and pictures. Voice chat isn't connected yet: its buttons open
Steam's web chat.

With a controller there is Big Picture (`altess --bigpicture`). In games, Shift+Tab opens an overlay.

[Features](docs/features.md) goes through all of it, with what is missing. The payment, trades and invitations have had
little use with a real account so far.

## Before you sign in

Altess talks to Valve's servers directly. Your password goes to Steam only. The sign-in stays in the keyring of your
computer, or in a file that only you can read when there is no keyring. Outside Steam, Altess asks GitHub for updates and
an exchange-rate service for prices in other regions. It has no telemetry.

Games with anti-cheat start through Valve's official client by default. Altess does not touch them.

On Linux, keep Steam installed. Altess uses its files for Proton, for games with Steam's DRM and for those with
anti-cheat, but Steam doesn't have to run.

## Install

There is no release yet, so Altess has to be built. You need [Rust](https://rustup.rs), and on Debian and Ubuntu
`libudev-dev`.

```sh
git clone https://github.com/Project-Colony/Altess.git
cd Altess
cargo build --release -p altess -p steamhost -p vk_overlay -p html_shim -p html_helper
target/release/altess
```

Windows games started through Altess's own Steam library also need `steamclient64.dll` and `steamclient32.dll` beside
the program. They are built with MinGW:

```sh
rustup target add x86_64-pc-windows-gnu i686-pc-windows-gnu
cargo build --release -p steamclient --target x86_64-pc-windows-gnu
cargo build --release -p steamclient --target i686-pc-windows-gnu
cp target/x86_64-pc-windows-gnu/release/steamclient.dll target/release/steamclient64.dll
cp target/i686-pc-windows-gnu/release/steamclient.dll target/release/steamclient32.dll
```

Trailers and recordings need `ffmpeg`, their sound `libpulse`, and Steam's own pages `webkit2gtk-4.1`.

## If you used Aurora

Altess started as a copy of Aurora. On its first start it copies Aurora's settings and sign-ins, and leaves Aurora as it
was. Games and Proton prefixes that Aurora keeps in its own folder are used where they are, so don't delete
`~/.local/share/steaminrust` while Altess needs them. If Aurora stopped in the middle of moving a game, let Aurora finish
that first.

## Credits

Altess is built on [Aurora](https://github.com/mollie2999/Aurora) by mollie2999 and its contributors, which is built on
[SteamInRust](https://github.com/madonchik123/SteamInRust) by madonchik123. Their commits are in the history of this
repository.

Fonts: [Noto Sans](https://notofonts.github.io), [Geist](https://github.com/vercel/geist-font) and
[Inter](https://rsms.me/inter/). Icons: [Phosphor](https://phosphoricons.com). Protocol definitions:
[SteamDatabase/Protobufs](https://github.com/SteamDatabase/Protobufs). Price history:
[IsThereAnyDeal](https://isthereanydeal.com).

## License

[GPL-3.0-or-later](LICENSE). The parts that come from Aurora and SteamInRust were published under the
[MIT license](LICENSE-MIT), and its notice stays with them.

Altess is not affiliated with Valve. Steam is a trademark of Valve Corporation.
