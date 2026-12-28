# Changelog

## [1.0.0-rc9](https://github.com/Project-Colony/Altess/compare/v1.0.0-rc8...v1.0.0-rc9) (2026-12-28)

This is the first release of Altess, a Steam client written in Rust for Linux and Windows. It starts from Aurora 1.0.0-rc8 by mollie2999, which is why the numbers go on from there. Since then 905 changes went in, and the tests went from 851 to 2,627.

![Steam and Altess starting side by side. The page of the store is complete after 19.8 seconds in Steam and after 3.8 seconds in Altess.](https://raw.githubusercontent.com/Project-Colony/Altess/v1.0.0-rc9/docs/media/compared-with-steam.webp)

| | Steam | Altess |
|---|---:|---:|
| Page of the store complete, in the film | 19.8 s | 3.8 s |
| Window ready | 17.2 s | 1.4 s |
| Memory | 1,636 MB | 235 MB |
| Processes | 28 | 1 |
| Processor, when nobody touches the computer | 29.6 % of a core | 1.3 % of a core |

Measured on 28 December 2026 on Arch Linux with a Ryzen 7 5800X3D and an RTX 5080. The [README](https://github.com/Project-Colony/Altess/blob/v1.0.0-rc9/README.md#next-to-valves-client) says how.

### The Steam Desktop theme

New installs start with a theme that is laid out like Valve's client. It has Steam's menus and tabs, the address bar and the bottom bar, and its own pages for the library, the store, the community, profiles, friends, downloads, storage and settings. If you come from Aurora, you keep your theme and find this one under Settings › Appearance. Aurora's themes are still there. In the lists below, ◆ needs the Steam Desktop theme.

### Library and games

- The library home has shelves that you add, drag, fold and sort. The game list filters by tag, language, accessibility feature or the games of a friend. ◆
- Steam's dynamic collections show in the library.
- A game's page shows its news, achievements, notes, DLC, Workshop items and trading cards, your screenshots, and the friends who play it. ◆
- On Linux, Altess installs and updates Proton, the Steam Linux Runtimes and the redistributables that games need.
- Games with anti-cheat start through Valve's client. Altess starts it without a window and closes it afterwards. On Linux with systemd and swap, it also puts the client's unused memory away during the game.
- On Linux, soundtracks play in Altess. Steam's game recordings play too, and you can cut clips from them and export them to MP4. This needs FFmpeg. ◆
- Workshop items can be turned off and put in order. ◆
- The library shows what another signed-in computer of your account has installed, and you can install, update or remove games there. ◆

### Downloads and saves

- An interrupted download goes on in the middle of a file.
- Downloads go through a LanCache server when there is one on your network.
- The Storage page shows what fills each drive, moves games, restores backups and repairs library folders. Backups are made from the menu of a game. ◆
- Before a game starts, Altess asks what to do if the newest save is still on another computer or Steam Cloud can't be reached. When you exit, it waits up to 60 seconds for saves that are still on their way.

### Store and community

- Store search filters by price, language, tag, type, players, features, accessibility, Steam Deck, VR and system, and lists every match. ◆
- Steam's charts have a page, and the page of a game sells its bundles, add-ons and other editions. ◆
- The Points Shop, wishlists of friends, Steam groups and discussions open in Altess.
- The Community Market has a page with search, filters, price charts and your listings. ◆
- On Linux, the cart is paid in a window of Altess, and pages that only Steam's website has open signed in. This needs WebKitGTK 4.1.

### Friends and chat

- Chats have emoticons, animated stickers, reactions, pictures, spoilers, code, room effects and Steam's slash commands. Links to games show a card.
- Friends stand in groups by game and in your own categories. Chats share one window with tabs. ◆
- Group chats have settings for roles, channels, notifications and invitations. ◆
- Altess signs in with the status you used last. Aurora showed you as Online at every start, even if you had chosen Invisible.

### Families, controllers and Big Picture

- Family View applies everywhere in Altess, also without a connection. While Altess is open, the playtime limits of a child count the minutes from other computers too, and close the game when the time is over.
- An editor changes controller layouts, with long and double presses, chords, turbo, mode shifts, action sets, layers, and menus over the game. ◆
- Big Picture can suspend, turn off or restart the computer on Linux.

### On the Linux desktop

- `steam://` links can open in Altess, and it can start with your session. The Flatpak can't do either.
- Messages and downloads are announced through the notifications of your desktop while the window is hidden.
- The tray menu starts the five games you played last.

### Repaired since Aurora rc8

- An update could delete a file that had moved to another part of the game, or take a game from its beta to the public version.
- Saves of games with Steam DRM on the windowless Steam host, and of some native Linux games, never went to Steam Cloud. Some games had each save there twice, which used up their places.
- A game that moved to another library on Linux left its Proton prefix behind, with the saves in it.
- Exiting did not wait for saves that were still on their way.
- Automatic updates ignored the hours you had chosen, and could replace the files of a running game.
- Games with symbolic links were installed without them on Linux.
- "Mark as private" did nothing.
- The library could stay empty when one answer from Steam got lost.
- After a lost connection, friends kept their old status.
- Removing a soundtrack could delete the game with the same folder name.
- "Show prices" took more than ten minutes for an inventory of 200 items. Now it takes seconds, or minutes for trading cards of many games.
- The libraries for archives, cookies and keys had known security faults, two of them critical.
- On Hyprland, the window switched between maximized and tiled for two seconds at each start.

### Every change, by area

◆ needs the Steam Desktop theme. ○ has only been tried with made-up data, not with a real account, game or device.

<details>
<summary>Library (50)</summary>

- A game's page has news by day, achievements, notes, DLC, Workshop items and your review, with a Play bar that stays while you scroll. ◆
- Altess lists games, soundtracks, software, videos and tools in one column, grouped into favorites, collections and the rest, with a width you can change. ◆
- The library home has shelves you can add, drag, fold and sort in ten orders, for collections, favorites, recent games or family games. ◆
- Steam's dynamic collections appear in the library of every theme, filled by their filters.
- A game's page shows friends who played it and their hours, and its DLC with prices in your currency. The last answers stay visible without a connection.
- Ctrl and Shift pick several games at once to install, uninstall, hide, mark as private or drag into a collection together. ◆
- A game's page shows which friends play, played or want it, what they did there, your trading cards and your screenshots. ◆
- A soundtrack has a page with its cover and tracks, and Altess plays it on Linux with FFmpeg installed. ◆
- You can also filter the library by tag, language, accessibility feature, or the games that a friend owns. ◆
- Altess can make a dynamic collection from filters, change its filters later, and turn it into a normal collection. ◆
- Altess opens a game's properties in their own window, and choosing another version, DLC or language of an installed game starts the download at once. ◆
- Altess shows the license agreement of a game before its first install, and again when it has changed; agreements accepted in the official client count.
- If a crash or a power cut stops the move of a game, the next start of Altess finishes or undoes it and tells you.
- A game's page shows your newest recordings and screenshots, also for non-Steam games that you added in Steam. ◆
- A right click on the picture of a game's page changes its background or logo, and lets you move or resize the logo. ◆
- An arrow beside a game's main button installs, updates, pauses or uninstalls it on another signed-in computer. ◆○
- Collections, hidden games and soundtracks have pages of their own that group games by playtime, size, release date, review score and more. ◆
- Pointing at a cover shows your playtime of the last two weeks and in total, and the last played game has a Play button. ◆
- You can remove a post from What's New, ask for more or less news of its game, and undo both in the shelf's settings. ◆
- On Linux, Altess lists the programs of your desktop's menu when you add a non-Steam game, with a search and a tick for each. ◆
- The Play Next shelf shows games you own that Steam suggests and you haven't played for two weeks, and you can dismiss suggestions. ◆
- The game list shows which games are running, queued, downloading (percentage and speed), waiting for an update or failing to sync with Steam Cloud. ◆
- Games that came for free or with a subscription can be removed from your account, after a question. Bought games can't. ◆
- The dialogs to move, back up or restore a game stay open while they work and show the progress and the result. ◆
- Soundtracks are installed in steamapps/music, where Steam keeps them, so Altess and the official client find each other's albums.
- The install dialog lists your library folders with their free space and leads to the Storage page when none has room. ◆
- A game can be sorted under another name, set in its Properties under Customization. It goes on showing its own name.
- On Linux, a button in the title bar controls the soundtrack that plays, and a setting pauses the music when a game starts. ◆
- "Find Games to Play Together" in a friend's menu opens the library with the games you both have. ◆
- Manage › CD keys shows a game's product keys, and a game that asks for one shows it before it starts. ◆○
- A picture from a recording can be kept as a screenshot of its game. ◆
- The arrow keys and typed letters move through the game list, Enter starts a game, and Alt with an arrow moves a shelf. ◆
- The library list shows which games are installed, downloading or running on another computer of your account. ◆
- On Linux, Proton and the Steam Linux Runtimes can be moved to another library folder, under Settings > Storage. ◆
- A non-Steam game can have its own start folder and icon. ◆
- Each DLC of a game can be marked as private on its own in the game's properties. ◆
- A game's page lists the soundtracks you own for it. ◆
- Altess remembers the width and filters of the game list, your shelves and the news settings of the library's home page. ◆

Repaired:

- If an answer from Steam gets lost while the library loads, Altess asks again. Before, the library stayed empty until the next sign-in.
- The library no longer lists the demos and free programs that every Steam account has, such as Spacewar, until you install them.
- Achievements no longer all look locked when Steam is busy or the connection drops. The list from before stays and is asked for again.
- Games with symbolic links, as many native Linux games have, can be moved, backed up and restored. One link used to stop the whole job.
- Icons and achievement pictures of new games such as Path of Exile 2 appear; the old address had none for them.
- Removing a soundtrack no longer deletes the game that has the same folder name.
- The newest games show their covers, which Steam now stores under another name.
- "Play" on an installed soundtrack no longer tries to start it as a game: the Steam Desktop theme plays it, the other themes open its folder.
- A game whose automatic update waits for its hours can be moved, backed up or restored, and the update goes on where the game is.
- Names with accents sort beside their plain letter: "Épopée" stands under E and no longer after Z.
- Picking the steamapps folder as a library now adds the library around it. rc8 created a second steamapps folder inside.
- In the themes from Aurora, news without a picture uses the full width of its card, and a long preview ends after a whole word.

</details>

<details>
<summary>Starting games (21)</summary>

- On Linux, Altess installs, updates and removes Proton, the Steam Linux Runtimes and the common redistributables, and asks before a game's first start when one is missing.
- Games with anti-cheat start through the official Steam client by default. You can choose the windowless host for a single game, after a warning.
- Each game has its own launch route in the Manage menu: automatic, the windowless Steam host or the official Steam client.
- Stopping a running game asks first, because unsaved progress may be lost. ◆
- If a game has several ways to start, you choose one in its properties. The Steam Desktop theme also asks at each start until you tick "Always use this option".
- "Record with Steam" in a game's properties starts the game through Valve's client, because only that client can record it. ◆
- On Linux, Altess checks that its windowless host fits the installed version of Steam. If it doesn't, games start without the host and their page says so.
- The small window of a starting game shows its cover and the current step, such as Steam Cloud sync or shader compilation, with its progress. ◆
- "Join game" now reaches a game that already runs, if it uses Altess's own Steamworks implementation. ○
- If you close Altess during a game that needs the official Steam client, that client is still closed once the game has ended.
- Games on Altess's own Steam support can see which lobby or server a friend is in. ○
- With SteamVR installed, the View menu and the title bar start and close it. ◆○

Repaired:

- Older native Linux games start with the libraries of Steam's scout runtime, as in Steam, when that runtime is installed.
- The official Steam client that Altess opened for a game stays until 15 seconds after the last game ends, so a game that restarts itself keeps it.
- A game that needs the official client no longer opens it beside a running windowless host. Altess asks you to close the other game first.
- Cancel in the launch window now also stops a start while Steam Cloud is being checked. Before, the game started all the same.
- Games on Altess's own Steam support get an answer when they check their files. Source games could wait for it forever. ○
- If a game started from the friends window has a question about its saves, Altess opens its window. In the tray, that question waited where nobody saw it.
- With Altess's own Steam support, a launcher that stays open beside its game no longer takes multiplayer connections meant for the game.
- Cancelling the Steam DRM notice of a game started from the tray or a link also closes the small "Starting game" window, which stayed up to 45 seconds.
- The server browser inside a game applies all the filters the game sends, for games that use Altess's own Steam support.

</details>

<details>
<summary>Downloads and storage (33)</summary>

- An interrupted download goes on inside half-finished files and fetches only the missing pieces. Before, every unfinished file started again from zero.
- Altess finds a LanCache server on the home network, downloads games and Workshop items through it and says so on the Downloads page. ○
- The Downloads page has Steam's layout, with the picture of the game behind the speed graph and the peak speed beside it. ◆
- The Storage page shows what fills a drive, from games to shaders, and can repair, rename or remove library folders. ◆
- Any queued download can be started at once. The one that was running goes back into the queue and keeps its files.
- Automatic updates wait for the day that Steam has planned for them. The Steam Desktop theme shows that day and the size.
- A download's menu can start the game when it is done, suspend the speed limit, or open the patch notes of the update. ◆
- The downloads page can manage the downloads of another computer signed in to your account. ◆○
- The Downloads page separates queued, scheduled, unscheduled and finished downloads, and an update can be dragged between the queue and the unscheduled ones. ◆
- You choose the library folder for new games on the Storage page. The choice counts in every theme. ◆
- The install window finds the library that still has files of the game and picks it, so files that are still right are not downloaded again.
- The lossless files of a soundtrack are no longer downloaded unless you turn them on in Settings > Music. ◆
- An install can be handed to the official Steam client, which can copy the game from another PC on your network. ◆
- The downloads page can pause everything at once and clear finished downloads from the list. ◆
- On Linux, Proton and the runtimes update by themselves like games. The Steam Desktop theme lists these updates with their size and day.
- The file lists that Altess leaves in Steam's folder for each installed game now hold everything Steam's own lists have, such as checksums and file flags.

Repaired:

- On Linux, games whose files include symbolic links are installed whole. These links used to be left out.
- A download waits up to three minutes for a lost connection and keeps what has arrived. Before, it could fail after about four seconds.
- A game that Steam put on a beta stays on it when it updates or gets a DLC. Before, it went back to the public version.
- An automatic update no longer replaces the files of a game that is running, and it waits while a game runs that allows no downloads beside it.
- An update no longer deletes a file that has moved to another depot of the same game.
- The hours chosen for automatic updates now count: updates start in them, stop when they end and go on the next time. Before, the setting did nothing.
- A game's own choice about downloads while it runs now counts, and high priority games update even with automatic updates off.
- Altess asks before the public version replaces a private one that was unlocked with a code in Steam, and never updates such a game by itself.
- Choosing another language for an installed game replaces the old language files, in its DLC too. Before, both languages stayed on the disk.
- Choosing another version or a second DLC while a game waits or downloads now takes effect, and what is already fetched and still needed stays. Before, a queued game kept its first choice.
- Downloads use the server you pick under Download region. If it fails, others take over and it is tried again every 30 seconds.
- Giving up a download deletes only the files it brought. Your own files and other games in the same folder stay.
- On Linux, games with names that Windows forbids, such as aux.lua or a folder ending in a dot, can be installed and appear in the library.
- A new install that is given up after a restart, or taken out of the queue, no longer leaves its files on the disk.
- An update by Altess keeps what Steam noted about the game: when it was last played, its automatic update choice, and whether downloads may run while you play.
- Cancelling a download stops it within 200 ms, also without a network, and it no longer ends as a failed one with its files left behind.
- If Steam has no files of a version for your account, the install ends with an explanation. Before, an empty game showed as installed and didn't start.

</details>

<details>
<summary>Saves (16)</summary>

- Before a game starts, Altess asks what to do if the newest save is still on another computer or Steam Cloud can't be reached.
- Before it exits, Altess names every running game whose saves would not be sent when it closes, and offers to go on in the tray.
- On Linux, if an earlier move or uninstall left a game's Proton saves in another library, Play asks whether to bring them over first.
- When Steam Cloud is full for a game, Altess names saves that are only on this PC, and sends them once you have deleted others.
- On Linux, the dialog that moves a game says whether its Proton saves and settings move too, and which ones count if the new library already has some.

Repaired:

- When you exit, Altess waits up to 60 seconds until the saves of closed games are in Steam Cloud. Before, it closed at once and they could stay behind.
- After a save conflict nothing moves until you answer, and the answer covers all saves of the game. The cloud save you give up is backed up first.
- Games with Steam DRM that start through the windowless Steam host now sync their saves with Steam Cloud. Before, nothing fetched or sent them.
- On Linux, a game that moves to another library takes its Proton prefix along. Before, saves outside Steam Cloud stayed behind and looked lost.
- Some games had every save in Steam Cloud twice, once under a wrong name, which filled their places. The extra copies are now removed, with a local backup.
- Steam Cloud now syncs native Linux games whose save folders are described the Windows way. Their saves were neither sent nor fetched before.
- If Altess is closed while a game runs, the game's saves go to Steam Cloud at the next sign-in, once the game has closed.
- "Restart and update" on Windows waits up to 60 seconds for saves on their way to Steam Cloud. Before, the program closed at once.
- Moving, backing up and restoring a game keeps the dates of its files, so Steam Cloud no longer takes an old save for the newest one.
- Steam Cloud and a move of the same game no longer run at once, which could put the newer save into the old library.
- Steam Cloud saves and Workshop files that Steam names with a plain HTTP address are now fetched over HTTPS. rc8 refused them.

</details>

<details>
<summary>Store and cart (37)</summary>

- The store has Steam's bar with five menus and search suggestions, and Steam's layout for the front page, game pages and cart. ◆
- A game's store page shows subtitles by language, accessibility features, Valve's Steam Deck test results, age rating and awards. ◆
- On Linux with WebKitGTK 4.1, the cart is paid and funds are added in a window of Altess, PayPal and banks included. ○
- Steam's charts are pages of Altess: top sellers now or by week and country, and the games played most, also on Steam Deck. ◆
- Store search lists every match, 50 at a time as you scroll; rc8 stopped at ten games. ◆
- A game's page sells its other editions and bundles, and estimates the price of a bundle when you own part of it. ◆
- You can buy Points Shop items and bundles with your points, take the free daily sticker of a sale, and use an item at once. ◆
- Store search has Steam's filters: price, languages, tags with counts, type, players, features, controllers, accessibility, Steam Deck, VR and system. ◆
- The front page has tabs for new releases, top sellers, upcoming and free games, with a preview of the game you point at. ◆
- A store page says when a game is not sold in your region. ◆
- A friend's wishlist opens in Altess, and its games can go into your cart as gifts; rc8 opened the browser.
- A game with a demo has a button on its store page that adds the demo to your library and opens the install window. ◆
- A game's page shows the reviews of the last 30 days and which friends recommend the game. ◆
- A game's store page has the early access answers, press quotes, similar games, other games by the same makers and curator reviews. ◆
- A game's store page lists its add-ons with their prices, and one button puts all that you lack in the cart. ◆
- A game's store page warns about third-party DRM, required accounts, license agreements and kernel-level anti-cheat. ◆
- The Points Shop follows Steam's layout, with a row for each kind of item, such as backgrounds, avatar frames, stickers and startup movies. ◆
- On Linux, the cart has a link to pay in your browser, with your saved passwords, beside the payment window of Altess.
- System requirements have tabs for Windows, macOS and Linux, and start with the system you are on; rc8 only showed Windows. ◆
- The review window also shows what your friends wrote, and you can vote Yes, No or Funny on other people's reviews.
- The wishlist has filters for price, special offers and system beside the list, and marks games that have a demo. ◆
- Short films in game descriptions play inside the text, without sound. On Linux this needs FFmpeg. ◆
- A game's page shows its first four Points Shop items and leads to the rest. ◆
- During a Steam sale, the front page shows the artwork of the sale. ◆
- In countries where Steam hides the sale percentage, such as France, the store shows the earlier price and the lowest price of 30 days. ◆
- A game's store page names the friends who own it or want it, and puts the languages of your Steam account first. ◆
- Store search can leave out a tag, and it remembers whether to hide ignored, owned and wishlisted games. ◆
- The store page of an unreleased game says when it unlocks, and editions on sale already are marked as pre-purchases. ◆

Repaired:

- On Linux with FFmpeg, pictures that Steam only has as AVIF now show, for example in game descriptions and the Points Shop. They were missing before.
- The store follows the country of your wallet, also behind a VPN; rc8 gave every euro wallet the German store. ○
- An edition or upgrade of a game you own can be bought for yourself; rc8 counted it as owned and only let you give it away.
- Bundles in the cart have their name and picture; rc8 showed them without either.
- On Linux, a trailer in full screen fills the whole screen. On Hyprland it opened in a window of 800 x 600, and clicks missed it until the mouse moved.
- Games rated "Mostly Positive" count as positive; rc8 marked them like mixed ones and left them out of the filter "Mostly positive and up".
- Release dates in lists and on the wishlist follow Steam's store day; in rc8, 21 of 110 games checked were a day off.
- Games in early access have the Early Access tag, also when players did not give it.
- Search results show the same discount as Steam; rc8 could be one percent too high.

</details>

<details>
<summary>Community and Market (20)</summary>

- A game's hub has Steam's layout and two more tabs, for broadcasts and for reviews. ◆
- Screenshots can be uploaded to your Steam profile with a caption and a visibility. The Steam Desktop theme can also delete them there. ○
- Steam groups open in Altess, also from Big Picture, with their announcements, discussions, events by month, members and comments.
- The community home has Steam's layout, with a wall of cards, your recent games and a search for a game's hub. ◆
- Altess has a Community Market page with search, filters, best sellers and your own listings and buy orders; buying happens on Steam's page. ◆
- You can answer discussions, quote a post and start new discussions; rc8 sent you to the website. ○
- A Market item shows its price chart, buy orders and offers, and weapon skins have a tab for each state. ◆
- A game's community hub shows who plays now, the game's price, guides by category, and the awards on posts. ◆
- Guides, collections, Workshop items and shared pictures have pages laid out like Steam's, with their ratings, awards and comments. ◆
- Links to groups, wishlists, store lists, the Points Shop and parts of your profile open Altess's page; rc8 sent them to the browser.
- Altess has a front page for the discussions with Steam's own forums, those of games and those for tools; searching topics opens Steam's website. ◆
- Altess has a window for screenshots: by game or by day, with several at once to share, copy, save or send to a chat. ◆
- You can join or leave a Steam group, answer an invitation to one, comment on it and enter its chat. ○
- Emoticons show as pictures in guides, discussions, comments and Workshop texts; rc8 wrote their names.
- Links to the Market, Workshop lists, discussions, reviews and broadcasts open Altess's own pages. ◆
- Screenshots taken in Altess are entered in Steam's own list, as soon as Steam's client is closed.

Repaired:

- In guides, discussions and announcements, two links side by side each open their own address.
- The Screenshots page of the themes from Aurora puts name, date and buttons under each picture instead of beside it, and loads only the pictures in sight.
- Forum names with accents are shown correctly, and the counts of helpful votes on a review no longer appear only when Steam answers in English.
- In some announcements, guides and news, the dot of a list entry no longer stands alone on the line above its text.

</details>

<details>
<summary>Profile and inventory (11)</summary>

- A badge's page leads to each missing trading card in the Market and crafts a complete set; rc8 sent you to Steam's website. ◆
- Profiles and inventories follow Steam's layout, with comments in numbered pages. ◆
- Profile backgrounds that are videos now move, without sound, and stop when out of sight; on Linux this needs ffmpeg.
- Profiles with an item showcase ask Steam for the inventory once; rc8 asked every five seconds, and Steam soon refuses that.
- Changes made on Steam's own profile page inside Altess (Linux) are taken over by Altess's profile editor, so saving there no longer brings back old values.

Repaired:

- In the classic profile layout, badges and friends keep their place when a line is too long; rc8 pushed them out of the window.
- After you write on a friends-only profile, its comments stay readable; rc8 then said they were private. ○
- The field for a comment appears only on profiles where Steam lets you write, also in Big Picture; rc8 refused the comment after you had written it.
- The profile editor shows the pictures of newer backgrounds, avatars and frames. The old address of these pictures lacks most of the recent ones.
- A full screen profile background keeps its size in windows narrower than 1920 points, without black below it.
- On profiles with few recent games, the links to wishlist and reviews stand right under them and no longer push the comments out of sight.

</details>

<details>
<summary>Friends and chat (50)</summary>

- Chats in every theme draw emoticons, animated stickers, spoilers, quotes and code. A picker beside the field has the ones your account owns, with a search.
- The friends window groups friends by the game they play and shows unread messages, favorites, your own categories, requests and group chats. ◆
- The settings of a group chat have a window that adds its picture, roles and rights, channel order and invited people. ◆○
- Voice chat buttons, for group channels in every theme and for friends in the Steam Desktop theme, open Steam's web chat in Chrome, Chromium or Edge. Altess has no voice connection yet.
- You can also add a friend by name or Quick Invite link now, and you see who it is before you invite. ○
- A link in a chat opens in Altess where Altess has that page. Links to games show a card with picture, maker, date, price and screenshots.
- Altess signs in with the status you used last, or with one you fix in the settings. Before, every start showed you as Online, even if you had chosen Invisible.
- Chats share one window with a tab for each friend or group, and Ctrl+Tab and Ctrl+W switch and close tabs. ◆
- Private chats have reactions now, and groups take any emoticon or sticker you own instead of six fixed characters. In a group, pointing at a reaction names who gave it.
- You can paste a picture with Ctrl+V or drop a file on a chat, look at it, tag it as a spoiler if you want, and then send it.
- On Linux, "Watch Game" on a friend opens a player in Altess, which waits for their permission if needed; before, it opened the broadcast page on Steam's website.
- The friends list has your categories from Steam. You can add, rename and delete them, and drag friends into them or a group chat. ◆
- You can make a Quick Invite link that one person can use within 30 days to become your friend. ○
- A game invitation in a chat is a card with the game's picture, which ends after six hours or when your friend stops playing. ◆
- Each group chat and each of its channels can notify you of every message, of mentions only, or of nothing. ◆
- Invitations to Steam groups show beside your friend requests, and you can accept or decline them there. Until now they did not show at all.
- Room effects such as snow, confetti, fireworks and balloons fly over a chat and can be played again. A setting turns them off.
- Altess can turn a chat with a friend into a group chat and invite several friends to a group in one step. ◆
- Typing / in a chat lists Steam's nine commands, such as /me, /giphy, /random and /flip. With /store and a name you pick a game and send its link.
- You can report a chat message to Steam's moderators from its menu, with a reason and your own words. Nothing is sent before the last step.
- Altess asks before it deletes a message or a channel of a group chat. ◆
- Notifications, the tray and steam:// links open the friends and chat windows. ◆
- On Linux, the settings choose a microphone and speakers and have a microphone test. Steam's web chat, where voice chats open for now, doesn't use them. ◆
- Resting the pointer on a friend's picture shows a card with their profile background, game, featured badge and Steam level. ◆
- The status Offline signs you out of Friends & Chat while Altess stays connected; rc8 had no such status. ◆
- A member's menu gives or takes roles, and a kick can last an hour, a day or a week. ◆○
- A message from somebody who isn't your friend shows Steam's warning, with buttons to block or allow the person. ◆
- The friends list shows which friends are in the voice channels of your group chats. ◆
- Altess has a Do Not Disturb choice in the friends window that holds back notices about messages and friends. ◆
- "Share your trade offer URL" writes the address into the message field, and you send it yourself.
- The notification for a game invitation names the game.

Repaired:

- After a lost connection, the friends list shows the present status and game of everybody again. Friends kept what they had before the break.
- Friends see what you do in a game, such as "In a match". rc8 left out what Steam needs to pass it on. Two games running at once are both reported.
- Pop-ups for group chats follow the level you set in Steam, for the group and for each channel. Before, most named groups only announced mentions.
- "Join game" now also works for Arma and DayZ, with the port and password of the server.
- "Join game" now appears for a friend whose game only gives Steam a lobby, for example Satisfactory.
- An invitation to Remote Play Together connects to your friend through Steam or the Steam Link app. Before, its button started your own copy of the game.
- Emoji in chats are drawn in color. Before, an emoji left an empty place in the message.
- What people you blocked write in a group chat no longer brings a pop-up or counts as unread.
- When the same words are sent twice within five seconds in a private chat, both messages show. The second one was dropped.
- Words that you type in square brackets, such as [test], stay in the message. They vanished before, in group chats for the other people too.
- A chat with somebody who isn't on your friends list shows their name. Before, it had none.
- Altess tells you when you are kicked or banned from a group chat; before, the chat closed without a word.
- An open message menu stays with its message while older ones load. It could move to another message, so a reaction or a deletion hit the wrong one.
- Kicking somebody from a group chat now lasts: Steam gets a real end date. Before, it got one in 1970, so the kick was over at once.
- Notifications about gifts, family invitations and purchase requests name the person. Before, they said "Someone".
- Text you typed in one channel of a group chat now stays in that channel, in every theme; it used to follow you into the next one.
- The notification of a game invitation in a group chat says what it is, and Big Picture's chats show invitations as text instead of an empty bubble.
- When Steam refuses a friend invitation, Altess says so and you can try again. Before, the button stayed grey without a word.
- Typing the at sign and then characters of some scripts, such as Chinese, in a group chat no longer crashes the program.

</details>

<details>
<summary>Workshop (9)</summary>

- A game's properties can turn Workshop items off and set their load order, also for offline starts. ◆○
- A game's Workshop can leave out tags and lists the items you subscribed to and your favorites. ◆
- A whole collection can join or replace your Workshop subscriptions in one step, which asks first. ◆○
- The Workshop opens on the Workshops of all games, which you can search and sort, beside Steam's Workshop news. ◆
- "Find Best Load Order" puts each Workshop item after those it needs, and the list can show items with missing dependencies. ◆
- What someone shared now has a tab for their Workshop collections. In the Steam Desktop theme, the properties of a game open your collections for it.

Repaired:

- Old Workshop items, such as mods of Oxygen Not Included or Left 4 Dead 2, can be downloaded, also when they are large or arrive slowly. Before, they failed.
- Games that start without a connection through Altess's own Steamworks support now find their installed Workshop items, in your load order. Before, they were told there were none.
- Unsubscribing from several Workshop items goes through one after the other, and their files are deleted only once Steam has agreed.

</details>

<details>
<summary>Controllers (7)</summary>

- Controller layouts now run long and double presses, turbo, chords, mode shifts, action sets, layers, and most trackpad and gyro modes. ○
- A game's controller layout is chosen in a window of its own, which also has templates beside the developer's, your own and community layouts. ◆
- A layout editor sets button presses, mode shifts, action sets and layers, in a copy of its own. ◆○
- On Linux, layouts now also run for games on the windowless Steam host. Their keys and mouse need X11, XWayland or Hyprland.
- The radial and touch menus of a controller layout show over the game, where Altess's overlay runs inside it.
- Titles, descriptions and command names of controller layouts show in your language when the file has them. They were always in English.

Repaired:

- With a layout chosen, an Xbox controller no longer counts twice in games that use SDL. A wired Xbox 360 controller still can.

</details>

<details>
<summary>Overlay (5)</summary>

- You can choose the keys that open the overlay and take a screenshot; the choice counts at once in a running game, and unusable keys are refused with the reason.
- A game's page and the overlay show the same note now. If you had written two different ones, Altess keeps both texts in it.
- When you delete a screenshot in the overlay, Altess tells you that its copy on your Steam profile is still there.

Repaired:

- On Linux, the Vulkan layer that counts frames for the overlay loads now, so the frame rate can show. ○
- "View Steam profile" inside a game opens the player's page in your browser when the overlay is turned off; it did nothing before.

</details>

<details>
<summary>Big Picture (4)</summary>

- On Linux, Big Picture's power menu can suspend, turn off or restart the computer. Before turning off, it closes a running game and sends its saves.
- A game's page in Big Picture shows the friends who play it now, played it, own it or have it on their wishlist, with their hours.

Repaired:

- In Big Picture, up and down stop at the next row instead of passing over short ones, and the selected row stays in view.
- Holding Enter or Space in Big Picture selects once. A key held too long could also answer the question that it had just opened.

</details>

<details>
<summary>Steam's own pages (8)</summary>

- On Linux with WebKitGTK 4.1, pages that only Steam's website has, such as trade offers, open signed in: in the main window with the Steam Desktop theme, in a second one with the others.
- The address row leads from Altess's page to the same page on Steam's website and, on Linux, back again. ◆
- On Linux, Altess lets you choose Altess's pages first, Steam's store, community and profiles instead, a second window, or your browser. ◆
- On Linux, Steam's web pages play trailers, go full screen, have a Ctrl+F search, and stay as you left them for up to ten minutes. ◆
- On Linux, after you leave Steam's web pages or close the payment window, Altess reads your cart, wallet, wishlist, followed games and profile again.
- The menus lead to Steam's pages for your personal calendar, store news, Steam Replay, wallet codes and pending gifts. ◆
- An open page of Steam's website slows down while nothing on it changes: the store's front page then takes about 5 % of a processor core (Linux).
- The button before the address reloads Altess's store and profile pages. ◆

</details>

<details>
<summary>Steam Families and Family View (11)</summary>

- A child's playtime limits count minutes with those of other computers, warn in the last five minutes and close running games when time is over, non-Steam games included.
- Family View is respected: closed games leave the library, closed parts of Steam don't open, and the PIN ends it until Altess closes. ○
- Altess asks before you join a Steam Family, which rules out others for a year, and takes the emailed code. ○
- The family page lists your family's requests of the last 30 days and each member's playtime; answers are given on Steam's website. ◆
- When family members already play all copies of a shared game, Altess says who and asks before starting it. ○
- Family View and playtime limits also apply without a connection, because the last known rules are kept on the computer.
- A game's page leaves out friends, achievements, screenshots, the Workshop and other boxes that Family View has closed. ◆
- Kinds of content that a Steam Family closes for a child stay out of the store, with no button to open them. ○
- When a part of Steam is closed or the time is over, a child can ask an adult of the family for access or more playtime from Altess.
- The page of a shared game names the family member who is playing it. ◆
- The Family page shows which game each member is playing, next to their role. ◆

</details>

<details>
<summary>Signing in (5)</summary>

- The sign-in window has Steam's layout, and asks only for the password when a saved sign-in has expired. ◆
- Sign Out asks first and forgets the account on this computer unless you clear a box, and Change Account shows your other saved accounts. ◆

Repaired:

- After a wrong password, you can type the next one at once. Before, the field had lost the keyboard.
- After another account signs in, Back and Forward no longer lead to pages of the account before it.
- An open product key dialog now closes when you are signed out, where it used to stay for the next account.

</details>

<details>
<summary>Privacy and security (10)</summary>

- Settings › Security lists the devices signed in to your account and can sign one out. Steam may refuse. ◆○
- Emoji come from a color font on your computer. rc8 loaded those in profiles and comments from a web server; Altess still does that when there is no such font.
- A chat link whose text names another site shows the real site beside it. Addresses that Steam's filter removed stand in red and can't be clicked.
- Steam's pages in Altess run in WebKit's sandbox, keep the session in memory only, and are refused when the certificate is not valid (Linux).
- During a payment the window names the site of PayPal or the bank in another color, says which address it refused, and stays open when Altess closes (Linux).
- A chat link to any other site first opens Steam's own page that says you are leaving Steam. ◆
- When a page of Steam's website wants to start an installed game, Altess names the game and asks first (Linux).

Repaired:

- "Mark as private" now asks Steam to hide the game and its DLC from others. Before, the switch did nothing. ○
- Ctrl+Z in the sign-in window no longer brings back a password that was already sent, for example after somebody signed out.
- The libraries zip, cookie, rsa, glib and rand are updated for known security and memory faults; the one for archives had two critical advisories.

</details>

<details>
<summary>Linux desktop (9)</summary>

- On Linux, chat messages and Steam notifications reach you through the desktop's own notifications while Altess is in the tray. A click opens the chat.
- On Linux, steam:// links can open in Altess, with a switch in the settings that also gives them back. The Flatpak does not have it.
- A switch in Settings > Interface starts Altess with your desktop session, and a second one keeps it in the tray; the Flatpak does not have them.
- On Linux, the menu of the tray icon lists up to five installed games you played last and starts them. Hidden and private games stay out.
- On Linux, with the window hidden, Altess can also tell you that a friend starts a game or comes online, or that a download has finished.
- On Linux, Altess draws text in plain grey like Valve's client, without the color fringes of the other themes. ◆

Repaired:

- On Hyprland, the window no longer switches between maximized and tiled for two seconds at each start.
- Starting Altess while it already runs brings its window to the front, also on Wayland and right after an earlier copy was closed.
- On Linux, times from the other half of the year are no longer an hour off because of summer time.

</details>

<details>
<summary>Windows (1)</summary>

Repaired:

- On Windows, Altess sets the volume of trailers itself. On some sound outputs they played at full volume, even when muted.

</details>

<details>
<summary>Speed and memory (4)</summary>

- A window that shows a missing picture no longer redraws itself about 30 times a second for as long as it is open.
- On Linux with systemd and swap, Altess puts the unused memory of Valve's client away while a game needs that client.
- The list of licenses in the settings lays out only the lines in sight; with 2,000 licenses it used to take 14 ms per frame.
- With more than 24 animated avatars or pictures on screen, they are no longer thrown away and decoded again in every frame.

</details>

<details>
<summary>Languages (6)</summary>

- 3,880 more texts are translated into French, Spanish, Russian and Simplified Chinese. No native speaker has checked the last three languages.
- Links to Steam's help pages no longer force English; Steam shows them in the language of your session.

Repaired:

- Errors of downloads, library folders, moves and game starts now appear in your language, also when they contain a number or a path.
- Sizes, speeds and playtimes use a decimal comma in French, Spanish and Russian.
- "To be announced" in the store is translated, and a review that one person liked no longer says "1 people".
- In Spanish and Russian, games grouped by month now stand under the full name of May.

</details>

<details>
<summary>Settings (12)</summary>

- The first start copies the settings and sign-ins of Aurora, which stays as it was. Its games and Proton prefixes are used where they are.
- The settings open in a window of their own with Steam's list of pages, and the main window keeps its page. ◆
- If you come from Aurora, you keep your theme; Steam Desktop can be chosen under Settings › Appearance.
- Settings › Notifications chooses email, pop-up, mobile app or feed for each kind of Steam notification. ◆○
- After a crash Altess tells you at the next sign-in, and can show a report to copy with names, tokens and addresses removed; nothing is sent.
- The Help menu opens system information, a system report, Steam's legal pages and the log folder. ◆
- A Remote Play page in the settings starts Valve's Steam Link app, or opens its download page when it is not installed. ◆
- On Linux, the Compatibility page lists the Proton versions and Steam runtimes to install or remove, with older ones behind a switch. ◆
- The bell and the pop-ups follow the choices that your Steam account has for each kind of notification.
- Environment variables that began with STEAMINRUST_ begin with ALTESS_ now, for example ALTESS_NO_INGAME_OVERLAY.

Repaired:

- Settings survive when the program is killed while it saves them, for example when the computer turns off.
- Long help texts in Settings > Interface wrap beside their switch instead of running under it, as they did in French.

</details>

<details>
<summary>Interface and the rest (28)</summary>

- A new theme, Steam Desktop, follows the layout of Valve's client with its menus, tabs, address bar and bottom bar, and new installations start with it.
- "Show prices" in an inventory reads the Market a hundred items at a time, usually within seconds; rc8 needed over ten minutes for 200 items.
- You can cut clips from recordings and export them to MP4, with a size limit or your own settings; exporting needs FFmpeg. ◆
- Altess lists and plays what Steam recorded of your games, with the game's marks on the time line. ◆○
- Pop-ups slide in at the lower right of the window with a picture of the friend or game, and a click opens the subject. ◆
- The back and forward arrows also go through the games and collections you opened, and each tab returns to its last page. ◆
- Altess installs beside Aurora under its own name, altess, and still opens themes and game backups made with Aurora.
- Altess is published under GPL-3.0-or-later. The parts that come from Aurora and SteamInRust keep their MIT notice.
- Altess has its own icon, a tower with a lit door, with a simpler drawing for the tray and taskbars.
- Altess looks for new versions in its own repository, Project-Colony/Altess, and no longer in Aurora's.
- Steam Support shows your requests and the games you played last, with a search; writing to Support still opens Steam's website. ◆
- Small Mode keeps the menus, the search and the groups of the library, in a window as small as 230 x 100. ◆
- A banner at the bottom of the window announces a new version of Altess, with a link to its patch notes. ◆
- The bell shows the kind, picture and age of each notification, and swings for a minute after a new one. ◆
- The demo (altess --demo) shows far more without an account: a full profile, chats, recordings, two other computers, and Family View limits with --family-view=pin.
- Store, community and profile pages show their address on Steam's website, and a click copies it. ◆
- Authors of themes can ask for the Steam controls with widget_style = "steam" and can add light and medium fonts.
- If Altess already runs but does not answer for 20 seconds, a second start opens a small window that says so.

Repaired:

- The first click after moving or resizing the window is no longer lost.
- A steam:// link that Altess cannot follow says so; in rc8 some started a second copy of the program on the same settings.
- An inventory that fails or breaks off keeps the items it has, says how many are missing, and has a Retry button; so do your Market listings.
- Other people's public inventories are read from Steam's website; rc8 could show them as private. ○
- Pictures and trailers load through a proxy on your own computer, given as an address or as localhost in HTTPS_PROXY.
- Two starts close together no longer leave two copies of the program with two tray icons, and a start during an exit waits and takes over.
- Your Market listings and buy orders load from the address Steam uses now; rc8 showed an error. ○
- A steam://validate link asks before it checks a game; rc8 started at once, which could undo your mods.
- The first press of the Tab key goes to something you can see, no longer to the invisible drag area of the window.
- Two people signed in to one computer can each use steam:// links in their own copy; in rc8 the second one's links were lost.

</details>

### Coming from Aurora

The first start copies your settings and sign-ins, and Aurora stays as it was. Games and Proton prefixes in Aurora's own folder are used where they are, so keep that folder (`~/.local/share/steaminrust` on Linux). The Flatpak can't read Aurora's settings and starts fresh.

### Before you install

- These have only been tried with made-up data: the payment, trades, invitations, Family View, the settings of group chats, joining Steam groups and posting in them, controller layouts, the order of Workshop items, Steam's recordings, LanCache, a second computer and "Mark as private".
- Putting the memory of Valve's client away, and closing that client when Altess was closed first, have only been tried with a made-up game.
- Voice chat is not connected. Its buttons open Steam's web chat in Chrome, Chromium or Edge.
- The Windows version is built and tested in CI, and nobody has used it on a PC yet. Its files are not signed, so Windows warns about an unknown publisher.
- Nobody whose first language is Russian, Spanish or Chinese has read the new translations.
- On Linux, keep Steam installed: Altess uses its files for Proton, for Steam's DRM and for games with anti-cheat.

Altess is licensed under GPL-3.0-or-later. The parts from Aurora and SteamInRust keep their MIT notice.

### Credits

Altess builds on the work of mollie2999 and everybody who wrote Aurora, and of madonchik123, who wrote SteamInRust. Parts of this release come from open pull requests of Aurora and from SteamInRust while it was under MIT. They were written by Alexandr-Sol, Chaitany Saini, Cieran Holmes, EpicSkydex, g, Johan Snitt, lucas francisco, madonchik123, matthew, molxruu and zswxp59.

## [1.0.0-rc8](https://github.com/mollie2999/Aurora/compare/v1.0.0-rc7...v1.0.0-rc8) (2026-12-24)

### New

* **Simplified Chinese:** 简体中文 can be picked in Settings, at first launch, in Big Picture and in the Windows setup. Store pages, news and achievements are requested from Steam in Chinese too. ([#224](https://github.com/mollie2999/Aurora/pull/224))
* **Non-Steam games:** they now appear in Big Picture and start from there. On the desktop they have a right-click menu with Properties (name, launch options, artwork), their own Proton version on Linux, and shortcuts to their files and prefix. ([#229](https://github.com/mollie2999/Aurora/pull/229), [#230](https://github.com/mollie2999/Aurora/pull/230))
* **Library sorting and grouping:** a clock button sorts the sidebar by recent activity, including newly added games. **Sidebar grouping** in Settings > Library also offers a flat alphabetical list, and themes can use `group_by = "none"`. ([#171](https://github.com/mollie2999/Aurora/pull/171), [#180](https://github.com/mollie2999/Aurora/pull/180))
* **Game updates:** while you're signed in, Aurora looks for new game versions every hour. **Download all** starts every waiting update at once. ([#170](https://github.com/mollie2999/Aurora/pull/170))
* **AI-generated content filter:** two options in Settings > Store hide games that disclose generative AI, or that the AI Check curators flag for not disclosing it. Both are off by default. ([#210](https://github.com/mollie2999/Aurora/pull/210))
* **Compatibility tab on Linux:** choose the native version or a Proton version from a game's Properties, and open its Proton prefix folder. ([#182](https://github.com/mollie2999/Aurora/pull/182))
* **System title bar:** an option in Settings > Interface uses your system's title bar and borders instead of Aurora's own. ([#238](https://github.com/mollie2999/Aurora/pull/238))
* **Plugin guide:** [docs/plugins.md](https://github.com/mollie2999/Aurora/blob/main/docs/plugins.md) explains how to write a plugin, with an example. ([#223](https://github.com/mollie2999/Aurora/pull/223))

### Fixes

* **.deb package renamed:** Ubuntu has an unrelated package called `aurora`, which `apt upgrade` installed over the Steam client. Ours is now `aurora-steam-client`. If you use the .deb, install the new one by hand once; it removes the old package. ([#241](https://github.com/mollie2999/Aurora/pull/241))
* **Window not appearing at launch:** Aurora could start with no visible window on Windows and Linux X11. ([#160](https://github.com/mollie2999/Aurora/pull/160), [#164](https://github.com/mollie2999/Aurora/pull/164))
* **Store prices and lists:** prices show in your own currency everywhere, Top Sellers, Specials, New Releases and Coming Soon show Steam's full lists, and price limits in Browse work. ([#225](https://github.com/mollie2999/Aurora/pull/225))
* **Store search:** the search field stays visible and no longer runs into Wishlist. ([#185](https://github.com/mollie2999/Aurora/pull/185))
* **Game downloads:** files meant only for Steam China are no longer downloaded. ([#161](https://github.com/mollie2999/Aurora/pull/161))
* **Workshop items missing in games:** Aurora's library folders are now also written to Steam's own list, so games installed there find their Workshop items. ([#157](https://github.com/mollie2999/Aurora/pull/157))
* **Launching:** tModLoader and other games started by a script launch again, and `steam://rungameid` links and desktop shortcuts use the game's launch options. ([#163](https://github.com/mollie2999/Aurora/pull/163), [#232](https://github.com/mollie2999/Aurora/pull/232))
* **Library artwork:** covers without a vertical picture are no longer cropped, and custom artwork shows. ([#188](https://github.com/mollie2999/Aurora/pull/188))
* **Overlay input:** the overlay on Linux recognises the focused window in more Proton games. ([#158](https://github.com/mollie2999/Aurora/pull/158))
* **Sign-in:** the message after a wrong password stays on screen. ([#155](https://github.com/mollie2999/Aurora/pull/155))
* **Themes:** they load when `/home` is a link, as on Bazzite and Fedora Atomic. Panels follow the rounded window corners, the avatar halo is even, and the launch spinner has room. ([#187](https://github.com/mollie2999/Aurora/pull/187), [#235](https://github.com/mollie2999/Aurora/pull/235), [#236](https://github.com/mollie2999/Aurora/pull/236), [#237](https://github.com/mollie2999/Aurora/pull/237))

### Credits

* Thanks to **[@aaronflorey](https://github.com/aaronflorey)** for the hourly update check, Download all and sorting by recent activity ([#170](https://github.com/mollie2999/Aurora/pull/170), [#171](https://github.com/mollie2999/Aurora/pull/171)).
* Thanks to **[@ludoleprolo](https://github.com/ludoleprolo)** for the sidebar grouping options and the Compatibility tab ([#180](https://github.com/mollie2999/Aurora/pull/180), [#182](https://github.com/mollie2999/Aurora/pull/182)).
* Thanks to **[@superresistant](https://github.com/superresistant)** for the AI-generated content filter ([#210](https://github.com/mollie2999/Aurora/pull/210)).

## [1.0.0-rc7](https://github.com/mollie2999/Aurora/compare/v1.0.0-rc6...v1.0.0-rc7) (2026-11-29)

### New

* **Chat image attachments, animated GIFs & windowless game overlay:** added an attachment menu in chat (images, latest screenshot, and trade offer links) with animated GIF playback, inline screenshot previews, overlay chat attachment support, and overlay support for windowless Steam games, along with stale overlay viewport, tray-exit window flash, and translation fixes. ([#132](https://github.com/mollie2999/Aurora/pull/132))
* **Linux Steam Proton prefix reuse & launch options import:** reused Steam's `compatdata/<app_id>` Proton prefixes for imported non-Steam shortcuts, added **Import from Steam** for per-app launch options from `localconfig.vdf` (with case-insensitive `%command%` matching), and added **Show Proton prefix folder** actions with translations. ([#145](https://github.com/mollie2999/Aurora/pull/145))
* **Aurora Square theme:** added the **Aurora Square** theme and respected `radius = 0` for window and widget corners. ([#143](https://github.com/mollie2999/Aurora/pull/143))

### Fixes

* **Headless `ISteamHTMLSurface` & interactive webview helper:** fixed per-version `ISteamClient` vtable slots (`SteamClient020`) in `html_shim` and added the on-demand `aurora-html-helper` interactive webview helper for games requiring interactive in-game HTML flows. ([#153](https://github.com/mollie2999/Aurora/pull/153))
* **Headless host `LoggedInElsewhere` & in-game presence:** stopped sending duplicate CM `GamesPlayed` updates during `HeadlessHost` launches to prevent `LoggedInElsewhere` kicks, and updated `steamhost` (`-nofriendsui`, persona syncing, and clean logoff on exit) so friends reliably see your in-game status while respecting Invisible mode. ([#146](https://github.com/mollie2999/Aurora/pull/146), [#149](https://github.com/mollie2999/Aurora/pull/149))
* **Depot & Workshop downloads:** fixed CDN server probing and stall timeouts, passed download concurrency through to Workshop downloads, and marked unflagged ELF, shebang, and Mach-O binaries executable on Unix. ([#147](https://github.com/mollie2999/Aurora/pull/147), [#148](https://github.com/mollie2999/Aurora/pull/148))
* **FFmpeg video playback:** broke an FFmpeg audio pipe deadlock and batched AAC decoding for smoother playback. ([#142](https://github.com/mollie2999/Aurora/pull/142))
* **Window resize handles:** kept resize handle hit areas constrained to the window edge strips. ([#144](https://github.com/mollie2999/Aurora/pull/144))

### Credits

* Thanks to **[@liathy](https://github.com/liathy)** for contributing windowless Steam game overlay support, chat image/GIF attachments and inline screenshot previews, and the headless host in-game presence fix ([#132](https://github.com/mollie2999/Aurora/pull/132), [#149](https://github.com/mollie2999/Aurora/pull/149)).

## [1.0.0-rc6](https://github.com/mollie2999/Aurora/compare/v1.0.0-rc5...v1.0.0-rc6) (2026-11-28)

### New

* **View menu, Game Servers browser, Screenshots manager & Small Mode:** added a Steam-style **View** menu with **Small Mode**, a native **Game Servers** browser with filter controls, and a **Screenshots** manager, with translations. ([#111](https://github.com/mollie2999/Aurora/pull/111))
* **Chat copy, clickable links & media previews:** chat messages are now selectable and copyable, URLs are clickable, and shared media renders inline previews with a lightbox viewer. ([#110](https://github.com/mollie2999/Aurora/pull/110))
* **Metro theme & Steam Family preferred copy:** added the **Metro** theme (with Steam-style supernav spacing, readable links, and download control spacing) and a **Change Preferred Copy** option showing each Steam Family copy's DLC. ([#109](https://github.com/mollie2999/Aurora/pull/109), [#133](https://github.com/mollie2999/Aurora/pull/133))
* **Opt-in Steam-style profile layout & file filters:** added an opt-in Steam-style profile page with showcases and common connections, plus game, type, and sort filters on profile screenshots and shared files. ([#117](https://github.com/mollie2999/Aurora/pull/117), [#123](https://github.com/mollie2999/Aurora/pull/123))
* **Browse Proton prefix:** added a **Browse Proton prefix** option to the per-game Manage menu with translations. ([#137](https://github.com/mollie2999/Aurora/pull/137))
* **Desktop navigation & QoL:** added **Copy page URL** on Store, Wishlist, and Profile pages, browser-style **middle-click autoscroll** (automatically stopped when entering Big Picture), a **Smooth scrolling** setting, and an optional **60 fps cap** for the main window. ([#118](https://github.com/mollie2999/Aurora/pull/118), [#119](https://github.com/mollie2999/Aurora/pull/119), [#120](https://github.com/mollie2999/Aurora/pull/120), [#121](https://github.com/mollie2999/Aurora/pull/121))

### Fixes

* **Steam Deck, Big Picture OSK & unified SDL3 controllers:** unified host controller input on bundled SDL3 (removing `gilrs`, adding virtual Xbox pads, and fixing Windows XInput touchpad init), added the Big Picture on-screen keyboard with touchpad haptics, long-press, Tab cycling, and IME suppression, improved Steam Deck detection, DPI scaling, Quick Access navigation, and controller hints, and eliminated KWallet prompt spam. ([#87](https://github.com/mollie2999/Aurora/pull/87))
* **Hyprland fallback overlay:** added Hyprland workspace/Lua IPC support so the fallback overlay raises above fullscreen and floating games while preserving fullscreen state, and prevented a Wayland `BadSurface` crash on close. ([#108](https://github.com/mollie2999/Aurora/pull/108))
* **In-game presence & Invisible mode:** preserved your own in-game status while playing, announced in-game status over CM for HeadlessHost launches, and hid your current game while Invisible. ([#113](https://github.com/mollie2999/Aurora/pull/113), [#122](https://github.com/mollie2999/Aurora/pull/122), [#138](https://github.com/mollie2999/Aurora/pull/138))
* **Trusted Steam CDN over TUN / fake-IP proxies:** allowed trusted HTTPS Steam CDN hosts to load over TUN/fake-IP proxies while hardening SSRF checks. ([#136](https://github.com/mollie2999/Aurora/pull/136))
* **Library recent activity sort:** fixed the library clock button so it sorts by recent activity. ([#116](https://github.com/mollie2999/Aurora/pull/116))

### Credits

* Thanks to **[@liathy](https://github.com/liathy)** for contributing the Metro theme, Steam Family preferred copy selector, Steam-style profile layout, screenshots/shared files filters, middle-click autoscroll, smooth scrolling setting, 60 fps cap toggle, Copy page URL, recent-activity sort fix, and in-game/invisible status fixes ([#109](https://github.com/mollie2999/Aurora/pull/109), [#113](https://github.com/mollie2999/Aurora/pull/113), [#116](https://github.com/mollie2999/Aurora/pull/116), [#117](https://github.com/mollie2999/Aurora/pull/117), [#118](https://github.com/mollie2999/Aurora/pull/118), [#119](https://github.com/mollie2999/Aurora/pull/119), [#120](https://github.com/mollie2999/Aurora/pull/120), [#121](https://github.com/mollie2999/Aurora/pull/121), [#122](https://github.com/mollie2999/Aurora/pull/122), [#123](https://github.com/mollie2999/Aurora/pull/123)).

## [1.0.0-rc5](https://github.com/mollie2999/Aurora/compare/v1.0.0-rc4...v1.0.0-rc5) (2026-11-25)

### New

* **Official Linux AppImage:** added a portable x86-64 `.AppImage` release asset with embedded Gear Lever / AppImageUpdate `.zsync` update metadata for SteamOS, Bazzite, and immutable distros. ([#92](https://github.com/mollie2999/Aurora/pull/92))
* **Library collections:** added collapsible sidebar collections and a Steam-style collections manager for organizing your library. ([#98](https://github.com/mollie2999/Aurora/pull/98))
* **Bundled default themes:** bundled the **Adwaita** and **Aurora Desktop** themes directly with Aurora. ([#99](https://github.com/mollie2999/Aurora/pull/99))
* **Hide "What's new" shelf:** added a **Show What's new** toggle in Library settings (desktop and Big Picture) plus a shelf **Hide** action that hides the news shelf across default, custom-themed, and Big Picture views and stops fetching it. ([#97](https://github.com/mollie2999/Aurora/pull/97))

### Fixes

* **Headless `ISteamHTMLSurface` compatibility:** added `libaurora_htmlsurface.so` (`html_shim`) and `steamclient` support so `ISteamHTMLSurface::CreateBrowser` completes cleanly under the headless Steam host, fixing startup hangs in games like Microsoft Flight Simulator (2020). ([#104](https://github.com/mollie2999/Aurora/pull/104))
* **Play/Stop button state lag:** eliminated lag updating the Play/Stop button state when launching and exiting games. ([#94](https://github.com/mollie2999/Aurora/pull/94))
* **Flatpak packaging:** bundled `steamhost`, `libVkLayer_aurora_overlay.so`, and `libaurora_htmlsurface.so` with Flatpak releases and switched X11 access to `--socket=fallback-x11`. ([#91](https://github.com/mollie2999/Aurora/pull/91), [#103](https://github.com/mollie2999/Aurora/pull/103))

### Security, reliability & performance

* Hardened installscript handling, IPC (including Windows pipe spawning), launch paths, CDN/PICS, plugins, and auth; improved backup safety, depot key handling, Steam Cloud sync, installer replacement, and theme loading. ([#100](https://github.com/mollie2999/Aurora/pull/100), [#101](https://github.com/mollie2999/Aurora/pull/101))
* Hardened GNS/P2P, overlay queues/focus/GL cache, `steamclient` IPC, `steamhost`, video ranges/HLS/ffdec, image and store caches, updater, Flatpak sandbox permissions, and CI workflow permissions. ([#102](https://github.com/mollie2999/Aurora/pull/102), [#103](https://github.com/mollie2999/Aurora/pull/103))

## [1.0.0-rc4](https://github.com/mollie2999/Aurora/compare/v1.0.0-rc3...v1.0.0-rc4) (2026-11-24)

### New

* **Steam Deck Game Mode & Big Picture overhaul:**
  * Added an opt-in Steam Deck preview (`--steam-deck` / `--steam-deck=window`, `F2` for Quick Access, `F11` for fullscreen/windowed) alongside Gamescope and session diagnostics. ([#84](https://github.com/mollie2999/Aurora/pull/84))
  * Added a four-tab slide-over **Quick Access** drawer (**System**, **Performance**, **Notifications**, **Friends**) accessible via `Guide + A`, `[` / `]`, or `F2`, plus an upgraded **Main Menu** with account/clock/battery header, running-game controls, and Power submenu. ([#85](https://github.com/mollie2999/Aurora/pull/85))
  * Added native controller-first **Profile** and **Edit Profile** pages (backgrounds, animated avatars and frames, badges, card collections, games, reviews, groups, comments, and privacy/theme settings). ([#85](https://github.com/mollie2999/Aurora/pull/85))
  * Added a shared **On-Screen Keyboard** (English/Cyrillic), a comprehensive per-game **Manage** screen (Steam Cloud sync and conflict resolution, Betas, DLC, integrity verification, move, and uninstall), **Storage** and **System** settings with Linux battery/backlight/audio controls, Downloads queue reordering and history, and updated French, Spanish, and Russian translations. ([#85](https://github.com/mollie2999/Aurora/pull/85))
* **Controller Guide button:** pressing the Xbox, PlayStation, or other controller Guide button opens or restores fullscreen Big Picture while Aurora is signed in (including from the tray), while staying inactive when an Aurora-launched game is running and Aurora is unfocused. ([#83](https://github.com/mollie2999/Aurora/pull/83))
* **Headless Steam host default:** installed Steam games now use the windowless Steam host by default when available, with a per-game warning before the first headless launch of an anti-cheat game replacing the experimental Library toggle. ([#82](https://github.com/mollie2999/Aurora/pull/82))

### Performance

* Replaced Big Picture's unconditional 33 ms idle repaint loop with event-driven repaint scheduling, relaxed idle `gilrs` polling to 250 ms, cached host telemetry and Library/Chat layouts, and added an auto-hiding top bar. ([#85](https://github.com/mollie2999/Aurora/pull/85))

## [1.0.0-rc3](https://github.com/mollie2999/Aurora/compare/v1.0.0-rc2...v1.0.0-rc3) (2026-11-23)

### New

* **Big Picture mode:** browse your library and the Store, watch trailers, install and launch games, manage downloads, and use Friends, chat, and settings in a fullscreen interface designed for controllers. Open it from the toolbar, the app menu, the Guide button while Aurora is focused, or `aurora --bigpicture`. ([Aurora port](https://github.com/mollie2999/Aurora/commit/8dd8a67), [focus and navigation](https://github.com/mollie2999/Aurora/commit/7a069b2), [artwork and trailers](https://github.com/mollie2999/Aurora/commit/78d433e))
* **Steam Input layouts:** choose a per-game template, browse Steam Community Layouts, and edit bindings in a visual editor. The in-game overlay adds a controller panel, and supported games can read active bindings through Steam Input. ([Layout editor and game integration](https://github.com/mollie2999/Aurora/commit/8364e9e), [community layout search](https://github.com/mollie2999/Aurora/commit/5b40a17))
* **Wayland tray support:** Hide to Tray now removes the window from the compositor. Restoring it uses a Wayland activation token when available, and hiding releases UI resources. ([Tray changes](https://github.com/mollie2999/Aurora/commit/ad93260))
* **Experimental Linux Flatpak:** Aurora now ships a standalone x86-64 bundle. For host Steam, Proton, and in-game overlay integration, use one of the native packages. ([Flatpak packaging](https://github.com/mollie2999/Aurora/commit/e381b26))

### Fixes

* **Controllers on Windows:** improved XInput and Steam Input initialization, including controller handoff for games launched through the headless Steam host. ([Controller initialization](https://github.com/mollie2999/Aurora/commit/aaefa8c), [headless Steam Input routing](https://github.com/mollie2999/Aurora/commit/60a0ed9))
* **Linux Vulkan overlay:** improved mouse and keyboard capture under X11 and made input release safer when the overlay closes or loses focus. The renderer now keeps cleared textures alive until pending GPU work has finished. ([Input capture](https://github.com/mollie2999/Aurora/commit/917cdcf), [texture lifetime](https://github.com/mollie2999/Aurora/commit/11048c0))

### Performance

* Reduced work in the Vulkan and D3D12 overlays with bounded queues, less Vulkan lock contention, and a faster D3D12 command-queue path. Moved screenshot processing off the UI thread and reduced work in theme rendering and large file copies. ([Overlay changes](https://github.com/mollie2999/Aurora/commit/5616b66), [UI and storage changes](https://github.com/mollie2999/Aurora/commit/76b362f))

### Security and hardening

* Hardened overlay memory handling, installer and backup paths, Steam Input data, Workshop content, theme packages, social images and custom artwork, and game-server queries. ([Overlay](https://github.com/mollie2999/Aurora/pull/69), [client and installer](https://github.com/mollie2999/Aurora/pull/70), [themes, social, and game servers](https://github.com/mollie2999/Aurora/pull/72))

### Credits

* Thanks to **[@madonchik123](https://github.com/madonchik123)** for the SteamInRust work ported into this release. That includes [Big Picture mode](https://github.com/madonchik123/SteamInRust/commit/b1077e4), [friend pages](https://github.com/madonchik123/SteamInRust/commit/a6e9336), [Store trailers and reviews, the install screen, and library filters](https://github.com/madonchik123/SteamInRust/commit/64f2913), [chat and screenshot navigation](https://github.com/madonchik123/SteamInRust/commit/2bf61d4), the [Backspace fix](https://github.com/madonchik123/SteamInRust/commit/49d9ec6), and Big Picture changes adapted from the [chat and settings update](https://github.com/madonchik123/SteamInRust/commit/98c0c70) and [screenshot manager update](https://github.com/madonchik123/SteamInRust/commit/d7bcba4).

## [1.0.0-rc2](https://github.com/mollie2999/Aurora/compare/v1.0.0-rc1...v1.0.0-rc2) (2026-11-22)

### Faster

* Ranked download servers in parallel and moved depot decompression, verification, and file writes off the async workers, with SIMD `zlib-rs`, `lzma-rust2`, `ruzstd 0.9`, and `fast_image_resize` ([#67](https://github.com/mollie2999/Aurora/pull/67)).
* Reduced per-frame CPU/GPU work across the Library, Store, Wishlist, Points Shop, Hub, Friends, Themes, and In-Game Overlay; added bounded LRU caches, a 96 MiB offscreen texture budget, cached Linux font discovery, and image/heap purging when minimizing or hiding to tray ([#67](https://github.com/mollie2999/Aurora/pull/67)).

### Security & Hardening

* Hardened live broadcast FFmpeg URL validation & protocol whitelisting, theme install size/symlink limits, `0600` log file permissions, Discovery Queue follow handling, and Linux `evdev` debounce ([#66](https://github.com/mollie2999/Aurora/pull/66)).

### Fixes

* **Windows installer & auto-updater:** replaced fragile PowerShell shortcut creation with native Win32 COM (`IShellLinkW` / `IPersistFile`), `SHGetKnownFolderPath`, `SHChangeNotify`, and `App Paths` registration so the Start Menu shortcut is always created and repaired on update; fixed the auto-updater launching two instances of Aurora after an update ([#67](https://github.com/mollie2999/Aurora/pull/67)).
* **Live Steam Broadcasts:** switched to a single FFmpeg process with decoupled audio playback, 30 fps frame pacing, and a loopback HLS auth manifest rewriter for Akamai `cdn_auth_url_parameters` ([#67](https://github.com/mollie2999/Aurora/pull/67)).
* **Window chrome & Linux overlay:** added 12 px rounded corners for floating windows, removed the cramped top-bar back/forward arrows, added X11 focus-loss auto-ungrab to the Vulkan overlay, and fixed fail-closed Proton anti-cheat launch-option detection ([#67](https://github.com/mollie2999/Aurora/pull/67)).
* **Packaging & icons:** restored the Arch package (`.pkg.tar.zst`), added a Fedora `.rpm`, added a release-notes download table, dropped the duplicate `SteamInRust-Setup` installer asset, and updated Linux and Windows icons to the Aurora logo ([#67](https://github.com/mollie2999/Aurora/pull/67)).

## [1.0.0-rc1](https://github.com/mollie2999/Aurora/compare/v0.9.2...v1.0.0-rc1) (2026-11-22)

> **Release Candidate / Test Version:** Aurora `1.0.0-rc1` is a pre-1.0 test release to validate all new features across Linux and Windows before tagging `1.0.0`. The updater now supports SemVer prerelease ordering, so anyone on `1.0.0-rc1` will automatically be offered `1.0.0` when it ships. Please report any bugs with your `aurora.log` file from your settings folder!

### Highlights & New Features

* **Declarative Theme Engine, Native Adwaita & Steam Desktop Replica:** build and install custom `.aurora-theme` packages with box-model layouts, custom fonts/weight presets, and Rhai hooks — includes built-in **Native Adwaita** and **Steam Desktop Replica** themes, plus full authoring docs in `docs/THEMING.md` ([#56](https://github.com/mollie2999/Aurora/pull/56)).
* **Community Tab, Friends Activity Feed & Live Steam Broadcasts:** added the **Community** tab next to Library with **Friends activity** (status posting & filters), **Explore**, **Developers** news, and **Discussions** — plus native Linux **Steam Broadcasts** playback via `ffmpeg` + PulseAudio/PipeWire with audio, play/pause, mute/volume, `-10s`/`+10s` rewind, and a 30-second in-memory A/V DVR scrubber ([#62](https://github.com/mollie2999/Aurora/pull/62)).
* **Complete Store, Search Bar, Discovery Queue & Points Shop:** restored the live Store search bar with autocomplete suggestions, merged the Store sub-bar into game pages, added the interactive **Discovery Queue** walkthrough, **Points Shop** with live Steam Points balance, Browse & Review filters, and fixed Wishlist drag-to-reorder ([#63](https://github.com/mollie2999/Aurora/pull/63)).
* **In-Game Overlay Overhaul (Vulkan / Fullscreen + Features):** fixed the Linux Vulkan implicit layer for fullscreen DXVK/VKD3D games (including Helldivers 2) with swapchain texture replay, non-freezing X11 input shield, software cursor, and always-on Shift+Tab/Esc polling — plus **FPS counter HUD**, **F12 screenshots**, **persistent per-game notes**, and **in-game toasts** ([#57](https://github.com/mollie2999/Aurora/pull/57)).
* **Complete Steam Input & Controller Settings:** added the full Controller settings menu with live USB/Bluetooth hotplug & Refresh, Xbox/`evdev` rumble testing, deadzone/trigger calibration, live button/stick tester, and per-game Steam Input overrides ([#58](https://github.com/mollie2999/Aurora/pull/58)).
* **Move, Backup & Restore Games:** move installed games between Steam library folders and back up or restore game installations directly in Library Properties and Settings → Storage ([#60](https://github.com/mollie2999/Aurora/pull/60)).
* **Native Profile Editing:** edit your Steam display name, real name, summary, custom URL, location, avatar, frame, background, favorite badge, theme, and privacy settings natively in-app ([#61](https://github.com/mollie2999/Aurora/pull/61)).
* **Linux Polish (Dock Progress, CJK/Emoji Fonts & Native Notifications):** added Linux dock download progress (Unity/GNOME `LauncherEntry` D-Bus), system CJK & emoji fallback font discovery so non-Latin reviews/titles render cleanly, Steam Family desktop notification routing, and fixed the Library Stop button icon ([#59](https://github.com/mollie2999/Aurora/pull/59)).
* **Persistent App Logs (`aurora.log`):** mirrors app logs to `aurora.log` (and `aurora.old.log`) in the settings folder on both Windows and Linux for easier bug reports ([#65](https://github.com/mollie2999/Aurora/pull/65)).

### Fixes

* **Updater SemVer prereleases:** prerelease versions like `1.0.0-rc1` now sort strictly below `1.0.0`, enabling seamless `0.9.2 → 1.0.0-rc1 → 1.0.0` updates ([#64](https://github.com/mollie2999/Aurora/pull/64)).

### Credits

* Huge thanks to **[@madonchik123](https://github.com/madonchik123)** (`madonchik123/SteamInRust`) for the upstream **Community / Friends Activity Feed**, **Discovery Queue**, and **Points Shop** work ported and adapted in this release.

## [0.9.2](https://github.com/mollie2999/Aurora/compare/v0.9.1...v0.9.2) (2026-11-19)

### New

* **In-game overlay renderers:** added in-process overlay support for D3D12, D3D9, OpenGL, and Vulkan on Windows, plus a Linux Vulkan implicit layer for anti-cheat Proton games ([#55](https://github.com/mollie2999/Aurora/pull/55)) ([41b96e9](https://github.com/mollie2999/Aurora/commit/41b96e9)).
* **Steam group chats:** added Steam group chat support across Community, the Friends window, and the in-game overlay ([#51](https://github.com/mollie2999/Aurora/pull/51)) ([7c66fcc](https://github.com/mollie2999/Aurora/commit/7c66fcc)).
* **Steam Family & taskbar progress:** added native Steam Family management and Windows taskbar download progress ([#53](https://github.com/mollie2999/Aurora/pull/53)) ([c426636](https://github.com/mollie2999/Aurora/commit/c426636)).
* **In-game Steam APIs & SDL3 motion:** added `ISteamInventory` definitions, `ISteamUGC` publishing, `ISteamGameServer`, and SDL3 gyro/accelerometer motion support ([#54](https://github.com/mollie2999/Aurora/pull/54)) ([b776af5](https://github.com/mollie2999/Aurora/commit/b776af5)).
* **Bundled SDL3 (`3.4.18`):** `cargo xtask package` now bundles the official `SDL3.dll` (with `SDL3-LICENSE.txt` under the zlib license) by default so DualSense, Switch, and other non-Xbox controllers work out of the box ([3c050f3](https://github.com/mollie2999/Aurora/commit/3c050f3)).

### Security & hardening

* **Keyring & offline playtime:** added `0600` file-permission fallback/migration for keyring storage and hardened offline playtime tracking ([#52](https://github.com/mollie2999/Aurora/pull/52)) ([adcbb76](https://github.com/mollie2999/Aurora/commit/adcbb76)).

### Fixes

* **Aurora logo:** restored the `egui_extras` SVG loader for the Aurora logo ([#50](https://github.com/mollie2999/Aurora/pull/50)) ([2bd9422](https://github.com/mollie2999/Aurora/commit/2bd9422)).
* **Overlay & packaging:** fixed Linux Vulkan `BadWindow` handling on game exit, fullscreen fallback overlay on Linux, and enabled `Win32_Security` in `steamclient` for 32-bit Windows builds ([1eafa22](https://github.com/mollie2999/Aurora/commit/1eafa22)).

## [0.9.1](https://github.com/mollie2999/Aurora/compare/v0.9.0...v0.9.1) (2026-11-18)

**Aurora 0.9.1 is a critical security update.** It hardens game launches, downloads, networking, Steam Cloud, plugins, web links, local storage and IPC across Aurora and `steamhost`. Everyone should update as soon as possible.

### Security fixes

* **Remote game invites:** friend invites and join-game requests (`+connect` / Rich Presence) are kept separate from local Launch Options and validated strictly, so a remote invite cannot inject `VAR=val` environment variables or `%command%` wrappers ([#34](https://github.com/mollie2999/Aurora/pull/34)) ([d74b3b4](https://github.com/mollie2999/Aurora/commit/d74b3b47f9949e38c585e1de75f7d4933963fc28)).
* **Depot downloads and installs:** relative depot paths are checked to stay inside the target install or Workshop directory (blocking traversal and symlinks), CDN selection requires HTTPS, and downloaded depot chunks require valid SHA-1 checksums ([#35](https://github.com/mollie2999/Aurora/pull/35)) ([c9a8cd0](https://github.com/mollie2999/Aurora/commit/c9a8cd085a69758bb3648ae26203b1b046b5eb29)).
* **Legacy networking (`PseudoTcp`):** fixed wrap-around sequence comparisons using modular 32-bit arithmetic and added segment and buffer bounds checks against malformed peer packets ([#36](https://github.com/mollie2999/Aurora/pull/36)) ([2c93441](https://github.com/mollie2999/Aurora/commit/2c93441a01d36be1a97b81ca5146712ac3ccef51)).
* **Game Networking Sockets (`GNS`):** hardened unreliable fragment reassembly in SNP against out-of-bounds reads/writes, duplicate or overlapping fragments and integer overflow ([#37](https://github.com/mollie2999/Aurora/pull/37)) ([d18928b](https://github.com/mollie2999/Aurora/commit/d18928b2c3d936c3ce2d2ee675d3eeebd17177b8)).
* **Steam Cloud saves:** downloaded cloud files must match an OS-appropriate `SaveRule` (or stay confined inside `remote`), OS path roots (`%Win*`, `%Mac*`, `%Linux*`) only resolve on matching platforms, and symlinks along save paths are rejected ([#38](https://github.com/mollie2999/Aurora/pull/38)) ([5c3bfb4](https://github.com/mollie2999/Aurora/commit/5c3bfb4ec287c0e27ebbc4b660fefb86bf1a6bd8)).
* **Uninstall and download cleanup:** validates game folder names, rejects `..` traversal, confirms target directories resolve canonically inside the library's `common` folder, and unlinks symlinks or junctions directly without recursing into their targets ([#39](https://github.com/mollie2999/Aurora/pull/39)) ([7b51e60](https://github.com/mollie2999/Aurora/commit/7b51e60369b877bb050ccde1d084524afb2c5588)).
* **Plugin sandbox and permissions:** Rhai plugin scripts now run with module loading disabled (`no_module`) and widget nesting caps (`MAX_ROW_DEPTH`), and plugins requesting permissions (or adding new permissions on reload) require explicit approval before running ([#40](https://github.com/mollie2999/Aurora/pull/40)) ([9dd6320](https://github.com/mollie2999/Aurora/commit/9dd63207e9eeea257c4b5596ad0294d17e7a214a)).
* **Web links and file loader removal:** removed `egui_extras`'s local `FileLoader` so UI images cannot read arbitrary local files, typed clickable rich-text actions (`rich::Click`), and restricted external links and thumbnails to validated `http`/`https` URLs and YouTube IDs across hub, store, profile, support, overlay and updater screens ([#41](https://github.com/mollie2999/Aurora/pull/41)) ([ca2becf](https://github.com/mollie2999/Aurora/commit/ca2becfa0485360e8be86b0aef9dff536580a29e)).
* **Parsers, video playback and P2P memory bounds:** capped text and binary VDF recursion (`MAX_DEPTH = 64`), CM multi-unzip payloads (`64 MiB`), depot chunks (`32 MiB`) and manifests (`256 MiB`), MP4 dimensions (`4096`), sample tables, HLS playlists and video downloads (`256 MiB`), and per-peer P2P channels (`64`) and early packet queues (`512`) ([#42](https://github.com/mollie2999/Aurora/pull/42)) ([09d0e78](https://github.com/mollie2999/Aurora/commit/09d0e7895ec7134f2172078afcc23b3b08949d5d)).
* **DRM host (`steamhost`) and server list FFI:** `steamhost` validates `steamclient` object pointers and vtable memory (`VirtualQuery` on Windows, `/proc/self/maps` on Linux), bounds RTTI class name scanning, and zeroizes login tokens immediately on drop; `steamclient` server lists bound C rule/player string reads and avoid callbacks after release or cancellation ([#43](https://github.com/mollie2999/Aurora/pull/43)) ([c3a3a92](https://github.com/mollie2999/Aurora/commit/c3a3a921f14749164a2d4a0116102b11218afd4f)).
* **Local IPC and self-updater:** localhost link forwarding (`steam://` only) requires a CSPRNG token stored in private `0700`/`0600` storage with constant-time checks, timeouts and bounded reads; overlay/game IPC handshakes (`512` B / `64 KiB`) and HTTP/IPC bodies (`64 MiB`) are capped; and staged updates require a valid SHA-256 digest and safe setup filename ([#44](https://github.com/mollie2999/Aurora/pull/44)) ([b6cb922](https://github.com/mollie2999/Aurora/commit/b6cb922f3b4c47fcc486efac71c82e7265187f35)).
* **Web cookies and image cache SSRF protection:** the desktop image cache validates URLs and resolved DNS addresses to block loopback, private and link-local networks (including HTTP redirects) and caps image responses at `16 MiB`; Steam web cookies stay scoped to Steam web hosts with a CSPRNG `sessionid` and hardened URL/path validation for account, hub and support links ([#45](https://github.com/mollie2999/Aurora/pull/45)) ([bd02abd](https://github.com/mollie2999/Aurora/commit/bd02abd87701e9e96f5f9b17e8eaca98957a060c)).
* **HTTPS and integrity enforcement:** Steam Cloud uploads and downloads (with a `256 MiB` uncompressed limit), PICS info fetches (`32 MiB` / `64 MiB` caps) and legacy Workshop downloads (`512 MiB` cap) enforce HTTPS (including redirects) and mandatory SHA-1 verification ([#46](https://github.com/mollie2999/Aurora/pull/46)) ([12bc36b](https://github.com/mollie2999/Aurora/commit/12bc36bc88fef926995d269196570876df9f0dc5)).
* **Secret redaction and local file permissions:** auth tokens, passwords, Steam Guard blobs, trade tokens and activation keys are redacted (`[REDACTED]`) in debug output, and local account, offline, Cloud and `steam_settings` writes use private `0700`/`0600` permissions on Unix and exclusive unique temp files ([#47](https://github.com/mollie2999/Aurora/pull/47)) ([fc58a70](https://github.com/mollie2999/Aurora/commit/fc58a7023c78b7e87c6af251ce59eec5833e7993)).
* **Windows W^X trampolines and controller shared memory:** x86 vtable trampolines switch memory protection from writable to non-writable executable (`VirtualProtect` + `FlushInstructionCache`) instead of staying RWX, and controller shared memory uses random `Local\sir-pads-<pid>-<128-bit>` CSPRNG names validated on open ([#48](https://github.com/mollie2999/Aurora/pull/48)) ([529f402](https://github.com/mollie2999/Aurora/commit/529f402caeb5f76bef47384552fcbf755c4ed942)).
* **CPU loop and inline image decode limits:** capped GNS ACK blocks (`64`) and receive tracking (`4096`), fixed hanging on truncated HTML topic tags in the community hub, replaced backtracking Cloud glob matching with linear matching, and capped decoded inline images at `8192×8192` and `64 MiB` ([#49](https://github.com/mollie2999/Aurora/pull/49)) ([6b1ab15](https://github.com/mollie2999/Aurora/commit/6b1ab157362176bc4028bd67c8314de674c68f03)).

## [0.9.0](https://github.com/mollie2999/Aurora/compare/v0.8.1...v0.9.0)

Aurora 0.9.0 is a major release with a Linux in-game overlay, two new languages, reviews, trading and more control over your library.

### New

* **French and Spanish:** choose your language on first launch, or change it later in Settings. The language also applies to supported Steam store content and reviews ([9259a3b](https://github.com/mollie2999/Aurora/commit/9259a3bed7f624169a10fe11911252fbcbd0840b)).
* **Linux overlay:** press Shift+Tab to open the overlay inside Proton D3D11 games. Vulkan, OpenGL and native games use a separate overlay window ([db38113](https://github.com/mollie2999/Aurora/commit/db38113a78530f649c912d54d26127e57016f7be)) ([5e33767](https://github.com/mollie2999/Aurora/commit/5e33767d74cc53eeee698c293424a1b70dbbc320)).
* **Game reviews:** read player reviews from the library or store, filter by language, and write, edit or delete your own review ([6b566ac](https://github.com/mollie2999/Aurora/commit/6b566ace1c51b38b36db1dfe961cc175da9b9082)).
* **Trade offers:** offer items to a friend or someone with a Steam trade URL, or ask for theirs. Steam may ask you to confirm the offer in its mobile app. For now, an offer contains items from one game, one of each item ([ad9a8af](https://github.com/mollie2999/Aurora/commit/ad9a8afa6ea8e26068e5702d0697263e9b7ca3eb)).
* **Steam Cloud:** see a game’s cloud files, sizes and dates in Properties, and delete individual files or all of them after confirmation. Copies on this PC stay ([259e1fd](https://github.com/mollie2999/Aurora/commit/259e1fd413465f960284dfb3e2e14cdd1d6ac024)).
* **Collections:** collection buttons are back under the library filters. Collections, Favorites and Hidden sync with Steam, including changes made offline ([f266c1e](https://github.com/mollie2999/Aurora/commit/f266c1e381a4250789f8aa7849611414216f1381)).
* **Store recommendations:** see picks for you, games popular with friends, recommended specials, free and upcoming games, and picks in your favourite tags ([8cfc3b6](https://github.com/mollie2999/Aurora/commit/8cfc3b60d74486cd3d2e844a5b864849da62e6ae)).
* **Import non-Steam games:** bring shortcuts from the official Steam client into Aurora’s library. Games already added are left out ([80d4b14](https://github.com/mollie2999/Aurora/commit/80d4b147a60913cc9b8fedcd507a9f900eb5a988)).
* **Downloads:** reorder queued games by dragging, using the arrows or choosing Download next. Update now queues an update without leaving the downloads page ([4ef8132](https://github.com/mollie2999/Aurora/commit/4ef81323e92e51b2fa9cd00f9563997f06c784f4)) ([daeefa2](https://github.com/mollie2999/Aurora/commit/daeefa2808158437f3ebf3c79299c81bcfb9314b)).

### Fixes

* **Windows:** PlayStation and other non-Xbox controllers now work through Aurora’s XInput support in XNA/FNA games such as Celeste ([d415edb](https://github.com/mollie2999/Aurora/commit/d415edbc3a6eb1c366c47aef3c060c586aabf54d)).
* **Linux:** fixed an overlay helper window that could cause Aurora to close on Wayland, and improved Shift+Tab handling in games using raw keyboard input ([2eb06ae](https://github.com/mollie2999/Aurora/commit/2eb06ae6aee5545b5d0ec971bf63120ba518e609)) ([ec03d96](https://github.com/mollie2999/Aurora/commit/ec03d961080dca7ea30ec915f0669fc14eaf39ce)).

## [0.8.1](https://github.com/mollie2999/Aurora/compare/v0.8.0...v0.8.1) (2026-11-17)

### New

* Launch options work like Steam's `%command%`: `MANGOHUD=1 %command%` sets variables for the game, `gamemoderun mangohud %command% -dx11` runs it through a wrapper with arguments after it. Without `%command%`, everything stays a game argument as before ([#15](https://github.com/mollie2999/Aurora/pull/15)) ([e792e1b](https://github.com/mollie2999/Aurora/commit/e792e1b6f5a59e50af6150bd1940c4fda4c9b6bc))
* Linux: games with both a Windows and a Linux build ask which one to install (Windows with Proton stays the default); updates keep the one you have ([#17](https://github.com/mollie2999/Aurora/pull/17)) ([9a465f9](https://github.com/mollie2999/Aurora/commit/9a465f92bb2eaf5a6928e5faa963991c0d1a3ef8))
* Badges, reviews and groups open in Aurora instead of the browser: all badges with your level and XP, reviews with playtime and helpful votes, groups with their member counts ([#20](https://github.com/mollie2999/Aurora/pull/20)) ([920794b](https://github.com/mollie2999/Aurora/commit/920794ba191c70bcc5aab6cc4d2046f7f2d29049))
* Trading-card collections: a game badge opens its card set (which cards you have, how many, the badge so far, normal and foil), and a card in the inventory has a See set button ([#20](https://github.com/mollie2999/Aurora/pull/20)) ([5c2623c](https://github.com/mollie2999/Aurora/commit/5c2623c1f081984e14d10941c815d02fab3edb94)) ([f1c5bba](https://github.com/mollie2999/Aurora/commit/f1c5bbab4eec6230b354065a5cfce3d2117c3adf))

### Fixes

* Linux: a Proton game's first launch has Steam features (online, achievements). It used to get them only from the second launch; a short "Proton setup" now runs first ([#18](https://github.com/mollie2999/Aurora/pull/18)) ([6ba3137](https://github.com/mollie2999/Aurora/commit/6ba3137caaa26ff79cd834995ada1bc58796aae4))
* Linux: games with a launcher (Cities: Skylines' Paradox Launcher, War Thunder) no longer lose Steam when the launcher hands over: Aurora waits for everything the game started ([#23](https://github.com/mollie2999/Aurora/pull/23)) ([3b2ab7e](https://github.com/mollie2999/Aurora/commit/3b2ab7e9fb30afb2a185d010bd50193049c64d75))
* Linux: native games with a newer Steam SDK find Steam ("Steam is not running" before) ([#19](https://github.com/mollie2999/Aurora/pull/19)) ([f62bda6](https://github.com/mollie2999/Aurora/commit/f62bda6920cee652551245c3131dea1de3a5522c))
* Linux: games on a drive whose path has a colon (like `/mnt/usb-…-0:0-part1`) start; Unity games like Cities: Skylines quit with exit code 1 there ([#22](https://github.com/mollie2999/Aurora/pull/22)) ([53ea3cf](https://github.com/mollie2999/Aurora/commit/53ea3cff814572aa620aa98ae23d1e20faaf5f52))
* Linux: Linux builds installed by Aurora start ("Permission denied" before) ([#21](https://github.com/mollie2999/Aurora/pull/21)) ([890bfce](https://github.com/mollie2999/Aurora/commit/890bfce0587c9d89f3d0d6a05225a1cabba6dd96))
* Linux: a game with only its Windows files installed runs them with Proton by default instead of looking for the missing Linux build ("No such file or directory") ([#16](https://github.com/mollie2999/Aurora/pull/16)) ([958e3b6](https://github.com/mollie2999/Aurora/commit/958e3b6e72f70ef651c38d10b8eb0860f5d5602a))

## [0.8.0](https://github.com/mollie2999/Aurora/compare/v0.7.2...v0.8.0) (2026-11-17)

**SteamInRust is now Aurora everywhere:** the program is `aurora`, the Windows setup `Aurora-Setup`, the Linux archive `Aurora-Linux-x86_64`, the Arch package `aurora-bin` (it replaces `steamonrust-bin`). Your settings, sign-ins and caches stay where they are, and installed copies update and move over by themselves ([f87388a](https://github.com/mollie2999/Aurora/commit/f87388a5f5f79ad8a00c12bdd11a433650439e1e))

Thanks to [madonchik123](https://github.com/madonchik123) for the clipboard and font fixes below, ported from upstream SteamInRust.

### New

* Windows: PlayStation, Switch, Steam Controller and other non-Xbox controllers work in games, like with Steam. Aurora reads them (SDL3) and games see them as Xbox pads, through Steam Input and XInput; rumble works. Button prompts stay Xbox's, and there's no gyro yet ([cb79247](https://github.com/mollie2999/Aurora/commit/cb79247b22178dd21a9bc5de686d1b422fdf950a))
* Linux: a tray icon (KDE, GNOME with the AppIndicator extension, Cinnamon, XFCE…) with the desktop's own menu. Closing the window keeps Aurora running in the tray; the icon brings it back, also on Wayland ([920412e](https://github.com/mollie2999/Aurora/commit/920412ef2f0eceb86d7ae8d67479754e0e5d8226))
* Steam install scripts run on a game's first launch, like Steam's "Running install script": the registry keys and setup steps some games need to start (e.g. EasyAntiCheat). On Linux inside the game's Proton prefix ([dcb5676](https://github.com/mollie2999/Aurora/commit/dcb56760c73c282b9b4b49593d2d00ef19bacacf))
* Store pages and game news are saved on disk: a game opened before shows at once, also after a restart or offline ([57e1d4a](https://github.com/mollie2999/Aurora/commit/57e1d4a65ce560f6f25c2b1d6e448f83241e269d))
* A right-click Cut / Copy / Paste menu in text fields. By [madonchik123](https://github.com/madonchik123), from [upstream #40](https://github.com/madonchik123/SteamInRust/pull/40) ([67800bd](https://github.com/mollie2999/Aurora/commit/67800bd28541453e52576e3a0f1681ff9c2859a9))
* A new Aurora logo ([b5c3e31](https://github.com/mollie2999/Aurora/commit/b5c3e3161dc25cfcdd0639f53e341f9f71dad559))
* Debian/Ubuntu package (`aurora_<version>_amd64.deb`) next to the Arch one ([467aa30](https://github.com/mollie2999/Aurora/commit/467aa30309c6fa998948902bbf645bbffe2a9a89))

### Faster and lighter

* Clicking a game in the library no longer freezes the window for a moment: how the game launches is worked out in the background, and game and workshop manifests are no longer read every frame ([59bda3d](https://github.com/mollie2999/Aurora/commit/59bda3d2281341d734ddf9a43035841ea71cad1b))
* Pictures are decoded at the size they're shown, a few at a time: a store page's pictures take a quarter of the memory (44.6 → 11.7 MB on Hades), the library's less than half ([7ea2cd3](https://github.com/mollie2999/Aurora/commit/7ea2cd37a683e3243a673c3f0bb12dfcd2cdeccc))
* Signing in only fetches the apps that changed since last time, instead of the whole library ([1ab86fe](https://github.com/mollie2999/Aurora/commit/1ab86fe7e65658a3bf78b178a3449acaff5c1575))
* Pictures and Steam's web API load over HTTP/2, on one connection ([c094472](https://github.com/mollie2999/Aurora/commit/c094472aa41e1ce57a5dd299422100732514f007))
* Windows: the fallback fonts for Chinese, Japanese, Korean and other scripts are memory-mapped instead of read whole: about 70 MB less memory. By [madonchik123](https://github.com/madonchik123), from [upstream #57](https://github.com/madonchik123/SteamInRust/pull/57) ([c7e7c37](https://github.com/mollie2999/Aurora/commit/c7e7c37aeafd184f38e456d99595ea3d9586eefa))
* Memory no longer grows as you open game pages: about a third less after browsing the library ([57e1d4a](https://github.com/mollie2999/Aurora/commit/57e1d4a65ce560f6f25c2b1d6e448f83241e269d))

### Fixes

* Paste, copy and cut (Ctrl+V / Ctrl+C / Ctrl+X) did nothing in any text field. By [madonchik123](https://github.com/madonchik123), from [upstream #40](https://github.com/madonchik123/SteamInRust/pull/40) ([67800bd](https://github.com/mollie2999/Aurora/commit/67800bd28541453e52576e3a0f1681ff9c2859a9))
* Non-Steam games launch: on Linux, Windows programs run with Proton and others are made executable; on Windows, shortcuts, quoted paths and games that need admin rights work ([dcb5676](https://github.com/mollie2999/Aurora/commit/dcb56760c73c282b9b4b49593d2d00ef19bacacf))
* Notifications start with a capital letter: "A game from your wishlist is on sale" ([28f5aee](https://github.com/mollie2999/Aurora/commit/28f5aeec2c722c8ecb7d0d6298a7698df4c91e6a))
* Linux: the app no longer needs GTK ([920412e](https://github.com/mollie2999/Aurora/commit/920412ef2f0eceb86d7ae8d67479754e0e5d8226))

## [0.7.2](https://github.com/mollie2999/Aurora/compare/v0.7.1-1...v0.7.2) (2026-11-16)

### New

* Linux: store trailers play, with sound. Needs `ffmpeg` installed ([f3f4a0a](https://github.com/mollie2999/Aurora/commit/f3f4a0a7bf2f3641d740f67fa5f9185ee3a2eb0a))
* Linux: Manage > Compatibility picks the Proton version for one game ([19918af](https://github.com/mollie2999/Aurora/commit/19918afd0dcb9935de477cdf2eac0acac9fc3218))
* Linux: games with a Linux build get "Native" in Manage > Compatibility, selected by default. Before, the menu said these games used the default Proton, though they already ran natively ([6561add](https://github.com/mollie2999/Aurora/commit/6561add8115aa964c829654f3ed99e57bc5f8362))

### Fixes

* The game right-click menu was about 600 px wide; it now fits its items ([3a857d8](https://github.com/mollie2999/Aurora/commit/3a857d84edbb7e5a666640c9c9f264d888cfcb3f))
* Library sidebar: the filter buttons and Filters now line up with the search box ([eda24e1](https://github.com/mollie2999/Aurora/commit/eda24e15f120c750623d0cabaaf637207d4141b9))

## [0.7.1-1](https://github.com/mollie2999/Aurora/compare/v0.7.1...v0.7.1-1) (2026-11-16)

**The GitHub page is now [mollie2999/Aurora](https://github.com/mollie2999/Aurora).**

### Fixes

* Updates: the update check uses the renamed repository, and a revision release like 0.7.1-1 now counts as newer than 0.7.1. Before, installed copies never offered 0.6.3-1 to 0.6.3
* Arch package: releases with a revision (0.7.1-1) now get a package too (pkgver 0.7.1, pkgrel 2)

## [0.7.1](https://github.com/mollie2999/Aurora/compare/v0.7.0...v0.7.1) (2026-11-16)

**Linux: shaders like Steam, and much less memory for the windowless Steam host.**

### New

* Linux: games now use Steam's shader cache (`steamapps/shadercache/<game>`), like when Steam starts them. Before, shaders Steam had pre-cached for your GPU were never used ([0e06ee7](https://github.com/mollie2999/Aurora/commit/0e06ee745c093991f85c48e7345747cd29506cd2))
* Linux: shaders are compiled before a game starts, like Steam's "Processing Vulkan shaders": the Play button shows "Compiling shaders… N%" with a Skip button. It runs once per game, and again only after a driver or cache update ([0e06ee7](https://github.com/mollie2999/Aurora/commit/0e06ee745c093991f85c48e7345747cd29506cd2))
* Settings > Downloads: "Allow downloads during gameplay" (off by default), shader pre-caching, and compiling shaders before a game starts. SteamInRust puts these into Steam's own settings before every game while Steam is closed; while it compiles shaders itself, Steam's background Vulkan shader processing is turned off so the work isn't done twice ([0e06ee7](https://github.com/mollie2999/Aurora/commit/0e06ee745c093991f85c48e7345747cd29506cd2))

### Fixes

* Linux: the windowless Steam host used 350–475 MB instead of about 150 MB while a game ran: with Steam's "Allow downloads during gameplay" on, it kept starting game updates and shader downloads in the background ([0e06ee7](https://github.com/mollie2999/Aurora/commit/0e06ee745c093991f85c48e7345747cd29506cd2))

## [0.7.0](https://github.com/mollie2999/Aurora/compare/v0.6.3...v0.7.0) (2026-11-16)

**Mostly Linux fixes.** Nothing changes for Windows in this release, so updating there is optional.

### New

* Arch Linux package on the release page: `sudo pacman -U steamonrust-bin-0.7.0-1-x86_64.pkg.tar.zst` (installs to `/opt/steamonrust`, adds an Aurora menu entry and the `steamonrust` command)
* Linux, experimental: Settings > Library can start anti-cheat games (Easy Anti-Cheat, BattlEye…) on the windowless Steam host instead of the official client. Off by default, and turning it on first warns about the risks (kicks, game or VAC bans). Tried with Helldivers 2 ([cd285ef](https://github.com/mollie2999/Aurora/commit/cd285ef1fa27bd446f443718d5f8fd887e936f19))

### Fixes

* Linux (X11): the window froze ("not responding") right after it opened, on the sign-in screen, e.g. on Linux Mint Cinnamon. The Steam Guard code prompt, the nickname dialog and the collection name dialog could freeze the same way. First shipped in 0.6.3-1 ([f9cd0e2](https://github.com/mollie2999/Aurora/commit/f9cd0e23c5bfe5029939c271648a1ad056b04e21))
* Linux: a game with Proton forced in Steam but only its Linux build installed (e.g. Dead Island Riptide Definitive Edition) started through the official Steam client; it now runs its Linux build on the windowless Steam host ([e27fa2b](https://github.com/mollie2999/Aurora/commit/e27fa2b264af2fc726addb3b757c15b998054b81))

## [0.5.0](https://github.com/madonchik123/SteamInRust/compare/v0.4.1...v0.5.0) (2026-11-10)


### New

* Steam-style cart: one Add to Cart, an Added to your cart popup, gifts per copy ([#35](https://github.com/madonchik123/SteamInRust/issues/35)) ([0b010ce](https://github.com/madonchik123/SteamInRust/commit/0b010ce1d757acbed42491d17b139fb56417d4df))
* Steam-style discount price tags ([#33](https://github.com/madonchik123/SteamInRust/issues/33)) ([f748477](https://github.com/madonchik123/SteamInRust/commit/f748477237465e2a68bb2e2fd441b94b9f31c302))


### Fixes

* cancelling a download frees its disk space ([#36](https://github.com/madonchik123/SteamInRust/issues/36)) ([b147abe](https://github.com/madonchik123/SteamInRust/commit/b147abe9cc01ee0c5ff4725632b5ad334dfb89b9))
* downloads, updates and verify work like Steam ([#37](https://github.com/madonchik123/SteamInRust/issues/37)) ([7755bb9](https://github.com/madonchik123/SteamInRust/commit/7755bb9df9e67842201a59536b0cfdb717ea69dd))
* library filters fit, cart names, Back in the store, free games, tag search ([#32](https://github.com/madonchik123/SteamInRust/issues/32)) ([42e188b](https://github.com/madonchik123/SteamInRust/commit/42e188b410c131fcf1a08a0c95f455016ce5fe2c))

## [0.4.1](https://github.com/madonchik123/SteamInRust/compare/v0.4.0...v0.4.1) (2026-11-09)


### Fixes

* readable update dialog, hover states in menus, no update prompts for builds from source ([#30](https://github.com/madonchik123/SteamInRust/issues/30)) ([8a60364](https://github.com/madonchik123/SteamInRust/commit/8a60364f8b570e21c5512071e0fa0a7df77066dd))

## [0.4.0](https://github.com/madonchik123/SteamInRust/compare/v0.3.0...v0.4.0) (2026-11-08)


### New

* compact Workshop filters; items download when subscribed ([#17](https://github.com/madonchik123/SteamInRust/issues/17)) ([7562a6d](https://github.com/madonchik123/SteamInRust/commit/7562a6d30e28e0814f6cf5b2d9c45cfe01bd1056))
* ISteamNetworkingSockets / Messages on Valve's protocol (certs, rendezvous, SNP, ICE) ([#22](https://github.com/madonchik123/SteamInRust/issues/22)) ([417a283](https://github.com/madonchik123/SteamInRust/commit/417a283eae3740a51475a6c5d73cb1a9b087424b))
* live player count on game pages; easy 32-bit DLL for dev builds ([#14](https://github.com/madonchik123/SteamInRust/issues/14)) ([19cebea](https://github.com/madonchik123/SteamInRust/commit/19cebea4a5cdf19bc230e2b9650cc37bf679ed96))
* native account details, purchase history, licenses and Steam Family ([#18](https://github.com/madonchik123/SteamInRust/issues/18)) ([1a119b5](https://github.com/madonchik123/SteamInRust/commit/1a119b59390b5773733f87f997377fe090820e86))
* P2P with official-client players (ISteamNetworking over Valve's libjingle protocol) ([#21](https://github.com/madonchik123/SteamInRust/issues/21)) ([57a2f56](https://github.com/madonchik123/SteamInRust/commit/57a2f56fd64b18594f00e8ea1c283c7f655c8ba5))
* real Steam services in our steamclient (sockets, Workshop, inventory, server browser, screenshots, Steam Input) ([#20](https://github.com/madonchik123/SteamInRust/issues/20)) ([4ab1c87](https://github.com/madonchik123/SteamInRust/commit/4ab1c87a2312b247dee2475df014f085ce600514))
* Shift+Tab overlay drawn inside the game; Steam-style invites in chat ([#19](https://github.com/madonchik123/SteamInRust/issues/19)) ([62b93ea](https://github.com/madonchik123/SteamInRust/commit/62b93eaaa61de5624e2eb3e6dcfe860d5b873bd2))


### Fixes

* 32-bit games on older Steamworks SDKs crashed at start (Human Fall Flat) ([#15](https://github.com/madonchik123/SteamInRust/issues/15)) ([4b9dd49](https://github.com/madonchik123/SteamInRust/commit/4b9dd49aa9e2ce9098c9420326f6a7b80e7f2655))
* uninstalling no longer freezes or crashes the app ([#23](https://github.com/madonchik123/SteamInRust/issues/23)) ([cf676e8](https://github.com/madonchik123/SteamInRust/commit/cf676e8103fbf43371bb491114263aa7e3195121))


### Faster

* library images no longer fetch their fallback while loading ([#26](https://github.com/madonchik123/SteamInRust/issues/26)) ([eacdedd](https://github.com/madonchik123/SteamInRust/commit/eacdedd9c1c18e6f71bbab59437f4043f91772ad))
* the library shows at once instead of "Loading your games" ([#27](https://github.com/madonchik123/SteamInRust/issues/27)) ([b2d7170](https://github.com/madonchik123/SteamInRust/commit/b2d71701990a1cfa97a0499ab89df9da4223b307))

## [0.3.0](https://github.com/madonchik123/SteamInRust/compare/v0.2.0...v0.3.0) (2026-11-08)


### New

* install states, download activity, friends window and tray polish ([#10](https://github.com/madonchik123/SteamInRust/issues/10)) ([29d9fa1](https://github.com/madonchik123/SteamInRust/commit/29d9fa114ec9c2a4d1bea441aa8f0fa19f1a705f))
* online play in our steamclient (lobbies, P2P, 32-bit games, leaderboards, HTTP) ([#11](https://github.com/madonchik123/SteamInRust/issues/11)) ([e289050](https://github.com/madonchik123/SteamInRust/commit/e289050fcdf4778fa8c5f07651ba212e0d4043db))
* Steam-style Friends & Chat menu, own title bar; fix stuck downloads ([#9](https://github.com/madonchik123/SteamInRust/issues/9)) ([70f4eba](https://github.com/madonchik123/SteamInRust/commit/70f4eba0348a9dd8445e81ed88f35ee3a3ac04b2))


### Fixes

* crash from a negative progress bar width during downloads ([#7](https://github.com/madonchik123/SteamInRust/issues/7)) ([d2e3a3e](https://github.com/madonchik123/SteamInRust/commit/d2e3a3e55f9b6b4bafbb6b0ad218bdcfe7688cca))

## [0.2.0](https://github.com/madonchik123/SteamInRust/compare/v0.1.1...v0.2.0) (2026-11-08)


### New

* gifts for games you own, picture cache, store polish ([#5](https://github.com/madonchik123/SteamInRust/issues/5)) ([04f4c4c](https://github.com/madonchik123/SteamInRust/commit/04f4c4cc9c1ddddca75ca47b6d2203dfa254e3f9))

## [0.1.1](https://github.com/madonchik123/SteamInRust/compare/v0.1.0...v0.1.1) (2026-11-07)


### Fixes

* single slashes in Steam Cloud file names for Auto-Cloud folders ([af8a0ac](https://github.com/madonchik123/SteamInRust/commit/af8a0ac4656953171c046c48938dbebb24c40d03))
