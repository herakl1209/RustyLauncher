[![Made with Iced](https://img.shields.io/badge/0.14-blue?logo=iced&style=for-the-badge)](https://github.com/iced-rs/iced)

# RustyLauncher
A **lightweight Minecraft launcher**, built with *Rust* using the *Iced* toolkit. Simple for light users and flexible enough for power users. Supports Microsoft, Ely.by and offline accounts, with full theming support and cross platform rendering via *wgpu*.
> also supports all modloaders :)

# Installation
nothing here yet, as soon as I set up woodpecker CI

# Theming
Create a TOML file, fill out the values and load it in launcher settings:
```toml
name = "My theme"
background = "#ffffff"
text = "#ffffff"
primary = "#ffffff"
success = "#ffffff"
warning = "#ffffff"
danger = "#ffffff"
```

# Debugging the launcher
Log files are written automatically for each day:
| Platform | Path |
|----------|------|
| Linux    | `~/.local/share/RustyLauncher/rusty_logs/rustylauncher.<Date>.log`
| Windows  | `C:\Users\<User>\AppData\Roaming\RustyLauncher\rusty_logs\rustylauncher.<Date>.log`
| MacOS    | `~/Library/Application Support/RustyLauncher/rusty_logs/rustylauncher.<Date>.log`

To see logs right from the terminal, run with:
```bash
RUST_LOG=RustyLauncher=debug cargo run
```

# Building from source
Clone the repository and compile with Cargo, using the following environment keys:
```bash
export ELYBY_ENABLED=TRUE # or false
export ELYBY_CLIENT_ID=your_elyby_client_id # can be empty if you don't need ELYBY functionality and have ELYBY_ENABLED set to false

export MSA_ENABLED=TRUE # or false
export MSA_CLIENT_ID=your_msa_client_id # can be empty if you don't need MSA functionality and have MSA_ENABLED set to false
```
> All four variables must be present at compile time, if they are not - your build will fail.

# License [![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg?style=for-the-badge)](https://www.gnu.org/licenses/gpl-3.0)
RustyLauncher is licensed with the [GNU General Public License v3.0](LICENSE).
