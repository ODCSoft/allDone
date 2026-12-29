# Changelog

Fixes raise the last number (1.0.1), new features the middle one (1.1.0), and changes that break things the first one (2.0.0).

## Unreleased

### Fixed
- Dates follow your local time: an achievement unlocked just after midnight no longer shows the day before.

## 1.3.0 - 2026-12-29

### Added
- The Windows XP theme can show an address bar at the bottom: tick "Address bar" in Settings.
- There is something new to find.
- Completion cards: when a game reaches 100%, you get a picture in the colours of your theme, to save or to paste in Discord. **More → Completion card...** opens it again.
- Tags for achievements: missable, online and impossible, with the "⋯" button. Impossible ones are greyed out and don't count towards the total. For true completion, turn off "Leave out impossible achievements" in Settings.
- JSON files can hold tags, both imported and exported.

### Changed
- Rarity is shown as a category instead of a percentage: Common, Uncommon, Rare, Epic, Legendary or Mythic. JSON files accept both.
- The 10 rarest achievements on the Stats page are now a showcase of your favorites. Click the heart of an unlocked achievement to add it.
- The search inside a game also looks at descriptions and tags.
- SECRET has a cover of its own, and its achievements have matching icons.

### Fixed
- The More menu of a game no longer stays open after choosing something in it.

## 1.2.1 - 2026-12-28

### Fixed
- Each profile has its own theme and its own secrets.

## 1.2.0 - 2026-12-27

### Added
- Write the rarity of each achievement in a JSON file, with `"rarity": 4.5`. Importing the file again updates them.
- Export the achievements of a game as a JSON file, icons and rarities included, to share them. Your progress is not in it.
- The numbers on the Stats page can be clicked: games and completed open the library, unlocked and to go open a list you can search.
- Choose a year in "Unlocked per month".
- The game you are playing shimmers in the sidebar.
- Secrets are hidden somewhere in the app.

### Changed
- Themes are in a list you can scroll in Settings.
- Completed covers are now a negative in the colours of the theme: blue in Brutalist and Windows XP, a pastel rainbow in Glass.
- The shine on games in progress follows the theme too: orange in Brutalist, red in Windows XP, white in Glass.
- "Add games" is at the bottom of the sidebar.
- The Guide button searches the web when the achievements of a game are not Steam's own.

## 1.1.0 - 2026-12-26

### Added
- Sort a game's achievements by name or rarity. The app remembers your choice.
- Choose a theme in Settings: Brutalist (the original look), Windows XP or Glass, a see-through theme that blurs your desktop behind the app. Rounded corners inside other rounded corners follow the same curve.
- allDone has its own typeface, with capitals, small letters, numbers and accents. The name and all the big titles use it, in every theme.
- New icon: the ticked "o" of the name. The icon of the window and taskbar takes the colours of the theme.
- In the Windows XP and Glass themes, a line and a soft shadow show where the page ends above the status bar.

## 1.0.0 - 2026-12-25

The first full release.

### Added
- Import by platform: search Steam or 2,647 Xbox 360 and Xbox One games, paste a TrueTrophies or Steam link, or use a JSON file.
- Rarity percentages from Steam or TrueTrophies, when they are available.
- Stats: unlocks per month, your 10 rarest achievements and the game you are playing now.
- Delete all the imported achievements of a game at once.
- Smooth transitions, which you can turn off in Settings.

### Changed
- New square, brutalist look.
- Games inside a franchise are indented in the sidebar.

### Fixed
- Each page keeps its own scroll position.

## 0.1 - 2026-12-23

Proof of concept, tagged `alpha`.
