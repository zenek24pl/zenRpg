# zenRpg

A terminal-based RPG where healthy real-life habits grant XP, levels, streaks, and quest rewards.

## Features

- **Encourages consistency** with daily streak bonuses
- **Rewards healthy behavior** with XP values per habit type
- **Feels fun, not punishing** (missing days resets streak, but never removes XP)
- **Extensible design** with typed habits and a `Custom` habit option
- **Works offline** (no network usage)
- **Stores progression locally** in `.zenrpg_save.txt`

## Run

```bash
cargo run
```

## Quick commands

```bash
cargo run -- log walk
cargo run -- stats
cargo run -- quests
```
