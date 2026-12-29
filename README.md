<div align="center">

<img src="docs/images/banner.gif" alt="The allDone name in its own typeface, over a progress bar filling up to 100" width="100%">

# allDone

### Your achievements, your way.

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Steam](https://img.shields.io/badge/Steam_games-1b2838?style=for-the-badge&logo=steam&logoColor=white)
![Xbox](https://img.shields.io/badge/Xbox_360_%26_One-107C10?style=for-the-badge)
![PlayStation](https://img.shields.io/badge/PlayStation-0070D1?style=for-the-badge&logo=playstation&logoColor=white)
![JSON import](https://img.shields.io/badge/JSON_import-6E5AE6?style=for-the-badge&logo=json&logoColor=white)

[![Join the Discord](https://img.shields.io/badge/Join_the_Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/Gh3BxjeuQc)

[Why](#-why-i-made-this) · [Features](#-features) · [Importing](#-importing-achievements) · [Shortcuts](#-shortcuts) · [Roadmap](#-roadmap) · [Community](#-community) · [Getting started](#-getting-started)

</div>

---

## 💡 Why I made this

I wanted to make sure I had my achievements **my way**.

> The breaking point was Ubisoft games on Steam. I'd launch one, it would sync with my Ubisoft account, and every achievement I had already earned would unlock on Steam all at once.

So I built allDone: a place where my progress is mine to keep, and isn't rewritten because a launcher decided to sync.

## ✨ Features

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/images/library.gif" alt="Ticking an achievement, adding it to the favorites, tagging another as missable, then finishing Celeste and getting its completion card" width="100%">
<h3>🏆 Achievement tracking</h3>
<p>Your own record, separate from any store or launcher. You decide what is unlocked, and nothing syncs over it.</p>
</td>
<td width="50%" valign="top">
<img src="docs/images/import.gif" alt="Searching for Portal 2 in the Xbox tab and adding it with its achievements and their rarity" width="100%">
<h3>📥 Achievement import</h3>
<p>From Steam, Xbox, PlayStation or your own list, with titles, descriptions and icons. Handy for Steam games that don't have achievements.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<img src="docs/images/profiles.gif" alt="Switching between two profiles, each with its own games and theme" width="100%">
<h3>👤 Profiles</h3>
<p>Each profile keeps its own games, progress, notes, franchises and theme.</p>
</td>
<td width="50%" valign="top">
<img src="docs/images/interface.gif" alt="Opening a franchise, then the Stats page with its monthly chart and showcase, then the settings" width="100%">
<h3>🪟 Borderless interface</h3>
<p>A native Rust app with its own typeface, smooth transitions and three themes. This is the square, brutalist one.</p>
</td>
</tr>
</table>

### 📚 Library

- See every game with its cover and progress. Orange means in progress, blue means 100%.
- Switch between all games, franchises and completed games, or search by name.
- Group a series into a **franchise folder** with its own colour, picture and overall progress.
- Drag games and franchises in the sidebar to reorder them.
- Use your own cover for any game.

### 🎮 Game page

- Tick achievements as you earn them, filter by locked or unlocked, and search names, descriptions and tags.
- Tag an achievement as **missable**, **online** or **impossible** with the **⋯** button. Impossible ones are greyed out and don't count towards the total.
- Get a **completion card** when a game reaches 100%: a picture in the colours of your theme, to save or to paste in Discord. Open it again with **More → Completion card...**.
- Sort the list by name or by rarity. Your choice is remembered.
- See how rare each achievement is, when the source says so: **Common**, **Uncommon**, **Rare**, **Epic**, **Legendary** or **Mythic**.
- Write **notes** and add **counters** for collectibles, such as 30 / 500 orbs.
- Look for an interactive map on MapGenie or an achievement guide in one click. Games without Steam achievements get a web search.
- Share the list with **More → Export as JSON...**. Icons are included, your progress is not.
- Unlock everything at once, with an undo.
- Refresh a Steam game to pick up new achievements.

### ⭐ Now playing

Pin the game you are taking to 100% and open the app straight on it. It shimmers in the sidebar, so it is easy to find.

### 📊 Stats

- Overall completion, finished games, and achievements unlocked and left to go. Click a number to see what is behind it.
- Achievements unlocked per month, over the last 12 months or any year.
- A **showcase** of your favorite achievements: click the heart of an unlocked one to add it.
- The games closest to 100%, and the progress of each franchise.

### ⚙️ Settings

Choose a **theme**: Brutalist, Windows XP or Glass. Each one has its own text font, colours, shapes and icon. The name and the big titles always use the allDone typeface. Glass is see-through: your desktop shows blurred behind the app.

<img src="docs/images/themes.gif" alt="Switching between the Brutalist, Windows XP and Glass themes" width="100%">

Switch the glow, shine and colour effects on completed games, completion cards, rarity, the moving Stats banner and the transitions on or off.

Going for true completion? Turn off **Leave out impossible achievements** and they count again.

## 📥 Importing achievements

Use **+ Add games** for a new game, or **More → Import achievements...** on a game you already have.

| Tab | Where the list comes from | Rarity |
|---|---|---|
| **Steam** | Store search for new games, or the link of a Steam page for a game you already have | Steam players |
| **Xbox** | Built-in search of 2,600+ Xbox 360 and Xbox One games, up to March 2019 | Borrowed from Steam when the same game is there with the same achievements |
| **PlayStation** | The link of a [TrueTrophies](https://www.truetrophies.com/) game page | TrueTrophies members |
| **Other** | A TrueTrophies or Steam link, a JSON file, or a list typed by hand when adding a game | Written in your JSON file, or borrowed from Steam when possible |

- Importing into a game never removes your ticks. Achievements with the same name are not duplicated.
- Something wrong with an import? **More → Delete imported...** removes it all and leaves Steam's own achievements alone.
- **More → Find rarity** looks up the rarity for games you imported earlier.
- Some Xbox lists are incomplete, usually missing DLC. The app tells you when that happens.
- Achievements look less rare on TrueTrophies than on Steam, because its members finish more of their games.
- TrueAchievements and XboxAchievements links usually don't work, because these sites block apps.

### Rarity

| Category | Unlocked by |
|---|---|
| Common | 50% of players or more |
| Uncommon | 25% to 50% |
| Rare | 10% to 25% |
| Epic | 5% to 10% |
| Legendary | 1% to 5% |
| Mythic | Less than 1% |

### Your own JSON file

Choose it in the **Other** tab, or drop it on the window. Only the name is required. See [example.json](example.json).

```json
{
  "name": "My Game",
  "achievements": [
    { "name": "First Steps", "description": "Finish the tutorial", "icon": "icons/first.png", "rarity": "common", "tags": ["missable"] },
    "Just a name works too"
  ]
}
```

- **icon**: a web link, or a file next to the JSON.
- **rarity**: a category, such as `"epic"`, or the percentage of players who have the achievement. `4.5` and `"4.5%"` both work.
- **tags**: any of `missable`, `online` and `impossible`.
- To change rarities or tags later, edit the file and import it again: they replace the ones in the game, and your ticks stay.
- Achievements without a rarity get Steam's when the same game is there.

## ⚡ Shortcuts

| Keys | Action |
|---|---|
| `Ctrl` + `N` | Add games |
| `Ctrl` + `K` | Search |
| `Esc` | Close the window or go back |

## 🔒 Your data

Everything is saved on your PC, in `%APPDATA%\TheOdisee`. There is no account, and allDone never reads or changes your Steam, Xbox or PlayStation progress. It only goes online to find games and download their lists, covers and icons.

## 🧭 Roadmap

- [ ] An allDone database, with every game that has achievements, on all platforms.
- [ ] A way to find people for co-op and multiplayer achievements.

## 💬 Community

[Join the allDone Discord](https://discord.gg/Gh3BxjeuQc) to get help, report a bug, suggest a feature, share your JSON lists or show off a game you took to 100%.

## 🙏 Credits

- Xbox achievement lists come from [prashantkhandelwal/XBoxAchievements](https://github.com/prashantkhandelwal/XBoxAchievements).
- PlayStation trophy lists come from [TrueTrophies](https://www.truetrophies.com/).
- Steam lists, covers and rarity come from [Steam](https://store.steampowered.com/).
- The Brutalist theme uses [Poppins](https://fonts.google.com/specimen/Poppins), under the SIL Open Font License.

allDone is not affiliated with Valve, Microsoft, Sony or any of these sites.

## 🚀 Getting started

allDone is made for Windows. You'll need the [Rust toolchain](https://rustup.rs/).

```bash
git clone https://github.com/ODCSoft/allDone.git
cd allDone
cargo run --release
```

Or run `build.bat`, then open `target\release\allDone.exe`.

## 📄 License

[CC0 1.0](LICENSE): public domain, do what you like with it.
