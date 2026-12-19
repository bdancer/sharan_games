<div align="center">

<img src="install/raze.png" width="112" alt="The app's icon">

# Raze Launcher

### Your Build engine games, on a shelf.

A game launcher for Raze on Sailfish OS.<br>
It shares its drawing code with [Sharan](https://github.com/bdancer/sharan) and works without it.

</div>

## What It Does

- **One game:** tapping Raze starts it at once.
- **More games:** their posters stand on a shelf, sideways like the games. Tap a poster to choose the game, an add-on chip to choose an add-on, and Play. When the game ends, the shelf comes back.
- **No game yet:** the launcher says which files each game needs and where they go.
- **Always Start the Last Game**, under the gear, skips the shelf the next time; the shelf comes back after the game.

It turns with the phone to either side, never stands upright, and keeps clear of the camera's cutout. It uses the colors of your Sharan theme, and Tokyo Night without Sharan.

## Your Games

Each game goes into a folder of its own in `Documents/Games`, which a computer sees when the phone is plugged in over USB, or in `Games` on a memory card. `~/games`, where Raze 0.1.1 looked, still works. The launcher knows a game by its main file, in any case:

| Game | Main file |
|---|---|
| Duke Nukem 3D | `DUKE3D.GRP` (its add-ons `DUKEDC.GRP`, `NWINTER.GRP`, `VACATION.GRP` beside it) |
| Blood | `BLOOD.RFF` with `SOUNDS.RFF` |
| Shadow Warrior | `SW.GRP` |
| Redneck Rampage | `REDNECK.GRP` |
| Exhumed | `STUFF.DAT` |

An add-on in a folder of its own goes into `addons` in the game's folder, as in Blood: Fresh Supply (`addons/Cryptic Passage`); Raze starts it by its script, `-ini CRYPTIC.INI`.

A picture named `poster.jpg` in the game's folder becomes its poster. Without one, the launcher makes a poster of the game's name. No game files and no posters come with the launcher.

What it remembers (the last game, when each was played, the setting) is in `~/.local/share/sharan-games/state`.

## Build

You need [Rust](https://rustup.rs) with the phone's target, and [uv](https://docs.astral.sh/uv/). The folder of [Sharan](https://github.com/bdancer/sharan) must lie beside this one, as `../sharan`: the window, the drawing and the picture decoder are shared.

    rustup target add aarch64-unknown-linux-gnu
    uv run ../sharan/shared/check.py build --release

It comes to the phone in the package `raze`, with Raze built for Sailfish OS (its source: https://github.com/bdancer/raze_rtx, branch `raze_sailfish`):

| Where | What |
|---|---|
| `/usr/bin/raze` | this launcher (`target/aarch64-unknown-linux-gnu/release/sharan-games`) |
| `/usr/libexec/raze/` | Raze; the launcher starts it as `run.sh <main file> [Raze's arguments]` there does |
| `/usr/share/applications/raze.desktop` | the icon on the home screen, from `install/raze.desktop` |
| `/etc/sailjail/permissions/raze.profile` | the folders it keeps in its sandbox, from `install/raze.profile` |

It runs in the sandbox of Sailfish OS, with the permissions Audio, Documents, RemovableMedia and Sensors. Raze keeps its settings and saved games in `~/.config/raze`. What it prints goes to `~/.cache/raze/last-run.log`. `sharan-games --help` does not exist; the options for tests are at the top of `src/main.rs` (`--run` starts another Raze). `uv run tools/icon.py` draws the icon again.

It is an independent project, not made or supported by the maker of Sailfish OS.

The Raze Launcher is under the [MIT License](LICENSE). The font is Inter, under the [SIL Open Font License](https://github.com/bdancer/sharan/blob/main/shared/ui/assets/LICENSE-Inter.txt). The icons are from Tabler, under the [MIT License](https://github.com/bdancer/sharan/blob/main/shared/ui/assets/LICENSE-Tabler.txt).
