[![Made with Iced](https://iced.rs/badge.svg)](https://iced.rs)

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

ELYBY_CLIENT_ID can be an empty string if ELYBY_ENABLED is set to false. But if it is missing, the app won't compile.  

## Debug
To see logs:    
*Linux* - `~/.local/share/RustyLauncher/rusty_logs/rustylauncher.log`  
*Windows* - `C:\Users\<User>\AppData\Roaming\RustyLauncher\rusty_logs\rustylauncher.log`  
*MacOS* - `~/Library/Application Support/RustyLauncher/rusty_logs/rustylauncher.log`  
To see logs at runtime:  
`RUST_LOG=RustyLauncher=debug your_executable_path_here`  

## Rendering  
The app weighs and uses *~40 MB* of RAM idle, so it should run on even the most potato computers.  
If your GPU does not support **Vulkan, OpenGL ES, Metal or DirectX 12**, then Iced can fallback to **software rendering**, although Iced is planning to make a community maintained **OpenGL** renderer, which makes the launcher work on basically everything.  

## Ely.by   
For more info on applications and ely.by itself, visit their docs: **https://docs.ely.by/**  
Currently, to register a new application, go on **https://account.ely.by/dev/applications/**. Choose a *web* type application.  