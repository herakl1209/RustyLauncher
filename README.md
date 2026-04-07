[![Made with Iced](https://img.shields.io/badge/0.14-blue?style=for-the-badge&logo=iced)](https://github.com/iced-rs/iced)

# RustyLauncher
A **lightweight Minecraft launcher**, built with *Rust* using the *Iced* toolkit. Simple for light users and flexible enough for power users. Supports Microsoft, Ely.by and offline accounts, with full theming support and cross platform rendering via *wgpu*.
> also supports all modloaders :)

# Installation
Nothing here yet...

# Theming
RustyLauncher supports theming via **.ron** files. To create a custom theme, make a .ron file and write the following fields with your own values.

```ron
ThemeFile(
    name: "My theme",
    background: (0.1, 0.1, 0.1, 1.0),
    text: (1.0, 1.0, 1.0, 1.0),
    primary: (0.3, 0.5, 0.9, 1.0),
    success: (0.2, 0.8, 0.3, 1.0),
    warning: (0.9, 0.7, 0.1, 1.0),
    danger: (0.9, 0.2, 0.2, 1.0),
)
```

All colors follow R, G, B, A format, ranging from 0.0-1.0.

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

# License [![License: MIT](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)](LICENSE)
RustyLauncher is licensed under the [MIT License](LICENSE).
