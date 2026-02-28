**RustyLauncher** - a launcher made in Rust using the Iced toolkit, designed to be easy to use for regular users while still exposing more advanced features to power users. The launcher currently supports *ely.by* and *offline* accounts.

**Compilation**  
To compile the launcher yourself, you must pass the following env variables:
**ELYBY_ENABLED** = `TRUE` or `FALSE`
**ELYBY_CLIENT_ID** = `YOUR_ELYBY_CLIENT_ID_HERE`

ELYBY_CLIENT_ID can be an empty string if ELYBY_ENABLED is set to false. But if it is missing, the app won't compile.

**Ely.by**
For more info on applications and ely.by itself, visit their docs: **https://docs.ely.by/**  
Currently, to register a new application, go on **https://account.ely.by/dev/applications/**. Choose a *web* type application.  

**Debug and technical info**  
You can see debug info by using `RUST_LOG=RustyLauncher=debug cargo run`  
The app weighs and uses *~40 MB* of RAM idle, so it should run on even the most potato computers.  
If your GPU does not support Vulkan, OpenGL ES, Metal or DirectX 12, then Iced can fallback to software rendering, although Iced is planning to make a community maintained OpenGL renderer, which makes the launcher work on basically everything.