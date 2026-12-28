<div align="center">

# RustyLauncher

![Made with iced](https://iced.rs/badge.svg)
[![Discord](https://img.shields.io/discord/1578719618745507960)](https://rustylauncher.codeberg.page/discord)

![RustyLauncher](./assets/animation.gif)

</div>

RustyLauncher is an **Ely.by**-based **Minecraft launcher** focused on being convenient and fast.

## Core features
- Profiles<br>
  <small>Every profile has it's own Minecraft folder, so two profiles never conflict</small>
- Built-in modloader support<br>
  <small>Fabric, NeoForge, Quilt, Forge and Ornithe are supported out of the box, and can easily be installed</small>
- Integration with Modrinth<br>
  <small>Download mods & packs from Modrinth directly in the launcher, including a built-in updater</small>
- Theming<br>
  <small>Make custom themes, switch monospace fonts</small>
- Official Ely.by patches<br>
  <small>Official Ely.by patches allow you to see Ely.by skins everywhere</small>
- Hardware acceleration<br>
  <small>Hardware accelerated GUI with a software rendering fallback, so the launcher works on a potato</small>

## Installation
- Crossplatform: Go to our [website](https://rustylauncher.codeberg.page) and click Download
- On Windows: Download and extract the zip from the [releases page](https://codeberg.org/RustyLauncher/RustyLauncher/releases)
- On Linux: Download and extract the tarball from the [releases page](https://codeberg.org/RustyLauncher/RustyLauncher/releases)

Or build from source: 
On Linux, some additional dependencies are required. To install them on Debian/Ubuntu based distros:
```bash
sudo apt install libseccomp-dev libseccomp2 openjdk-21-jdk-headless build-essential bubblewrap xdg-dbus-proxy
```

Get the latest stable Rust toolchain from [rustup](https://rustup.rs) and run:
```bash
cargo install --locked --git https://codeberg.org/RustyLauncher/RustyLauncher rustylauncher
```

## Creating custom themes
Each theme has a `name` and 6 colors: `background`, `text`, `primary`, `success`, `warning`, `danger`.
Each color has their own `r`, `g`, `b` values (0-255) and an `a` value (0.0-1.0, where 1.0 is fully opaque).
Example:
```toml
name = "my epic theme"

[background]
r = 27
g = 30
b = 32
a = 1.0

# ...and so on for text, primary, success, warning, danger
```
Then place your TOML file into the launcher's themes folder (can be found by clicking folder icon near the theme picker inside of the launcher) and place it inside. Restart the launcher and the theme will appear in the picker.

Theme not showing up? Make sure it ends with the .toml extension, and all 6 colors are present, alongside the name.
