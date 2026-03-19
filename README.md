[![Made with Iced](https://iced.rs/badge.svg)](https://iced.rs)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)

# RustyLauncher

An extremely *lightweight* Minecraft launcher made in **Rust** using the **Iced** toolkit, designed to be easy to use for *regular users* while still being friendly to *power users*.

## Accounts  
Authorization is made with either Microsoft, Ely.by or using an offline account.

## Theming  
To make a custom theme, you need to make a TOML file with the following:  
**name** = `STRING`  
**background** = `HEX`  
**text** = `HEX`  
**primary** = `HEX`  
**success** = `HEX`  
**warning** = `HEX`  
**danger** = `HEX`  

## Compilation  
To compile the launcher yourself, you must pass the following env variables:  
**ELYBY_ENABLED** = `TRUE` or `FALSE`  
**ELYBY_CLIENT_ID** = `YOUR_ELYBY_CLIENT_ID_HERE`  
**MSA_ENABLED** = `TRUE` or `FALSE`
**MSA_CLIENT_ID** = `YOUR_MSA_CLIENT_ID_HERE`

ELYBY_CLIENT_ID can be an empty string if ELYBY_ENABLED is set to false. But if it is missing, the app won't compile. Same applies for MSA_CLIENT_ID and MSA_ENABLED.

## Debug
To see logs:    
*Linux* - `~/.local/share/RustyLauncher/rusty_logs/rustylauncher.log`  
*Windows* - `C:\Users\<User>\AppData\Roaming\RustyLauncher\rusty_logs\rustylauncher.log`  
*MacOS* - `~/Library/Application Support/RustyLauncher/rusty_logs/rustylauncher.log`  
To see logs at runtime:  
`RUST_LOG=RustyLauncher=debug your_executable_path_here`  

## Rendering and info  
The app weighs *~20 MB* and uses *~40 MB* of RAM idle, so it should run on even the most potato computers.  
This app uses **wgpu** which is compatible with **DirectX 12, Vulkan, OpenGL ES and Metal**. If your PC does not support any of these renderers, the app will automatically use **software rendering**.  

## Ely.by   
For more info on applications and ely.by itself, visit their docs: **https://docs.ely.by/**  
Currently, to register a new application, go on **https://account.ely.by/dev/applications/**. Choose a *web* type application.  