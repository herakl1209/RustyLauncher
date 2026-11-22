![Website](https://img.shields.io/website?url=https%3A%2F%2Frustylauncher.codeberg.page&style=for-the-badge&labelColor=black&color=white)
![Made with iced](https://img.shields.io/badge/0.15-white?style=for-the-badge&logo=iced&logoColor=black)
![License](https://img.shields.io/badge/GPLv3-white?style=for-the-badge&label=License&labelColor=black)

# RustyLauncher - Minecraft Launcher
<div align-y="center">

![RustyLauncher](./assets/animation.gif)

</div>

RustyLauncher is an **Ely.by**-based **Minecraft launcher** focused on being convenient and fast.

## Core features
- Profiles
  <small>Every profile has it's own Minecraft folder, so two profiles never conflict</small>
- Built-in modloader support
  <small>Fabric, NeoForge, Quilt and Forge are supported out of the box, and can easily be installed</small>
- Integration with Modrinth
  <small>Download mods & packs from Modrinth directly in the launcher, including a built-in updater</small>
- Theming
  <small>Make custom themes, switch monospace fonts</small>
- Official Ely.by patches
  <small>Official Ely.by patches allow you to see Ely.by skins everywhere</small>
- Hardware acceleration
  <small>Hardware accelerated GUI with a software rendering fallback, so the launcher works on a potato</small>

## Installation
No prebuilt binaries yet! Compile using the latest stable Rust toolchain (get it from [rustup](https://rustup.rs)) and install:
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
