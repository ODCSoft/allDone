# allDone

**Your achievements, your way.**

allDone is an achievement tracker written in Rust, built for people who want their record of accomplishments to mean something.

## Why I made this

I wanted to make sure I had my achievements *my way*.

The breaking point was Ubisoft games on Steam. I'd launch one, it would sync with my Ubisoft account, and every achievement I had already earned would unlock on Steam all at once. The story of when and how I earned them was flattened into a single burst of notifications.

So I built allDone: a place where my progress is mine to keep, and isn't rewritten because a launcher decided to sync.

## Features

- **Personal achievement tracking**, separate from any store or launcher.
- **JSON import** for Steam games that don't have achievements: bring your own list and track it like any other game.
- **Profiles**, each with its own progress.
- **Borderless interface** with a clean, modern look.
- **Native Rust app.**

## Roadmap

- [ ] Import games without Steam achievements and automatically get their achievements from Xbox or PlayStation.
- [ ] Import games from Xbox, PlayStation and Nintendo.

## Getting started

You'll need the [Rust toolchain](https://rustup.rs/).

```bash
git clone <repository-url>
cd <repository-folder>
cargo run --release
```
