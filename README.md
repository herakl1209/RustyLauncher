**RustyLauncher** - a launcher made in Rust using the Iced toolkit, designed to be easy to use for regular users while still exposing more advanced features to power users. The launcher currently supports *ely.by* and *offline* accounts.

**Compilation**  
To compile the launcher yourself, you need to create a *.env* file in the root folder. Then you must put these variables in yourself:
*  **ELYBY_CLIENT_ID** - the client ID you get once registering a new application on ely.by
*  **ELYBY_CLIENT_SECRET** - the client secret you get once registering a new application on ely.by
*  **ELYBY_REDIRECT_URI** - the redirect URI you put when registring the ely.by application
*  **TINYHTTP_URI** - the URI tiny_http will spin up the local server on for the OAuth.
*  **ENCRYPTION_KEY** - the encryption key for the accounts.dat file  

For more info on applications and ely.by itself, visit their docs: **https://docs.ely.by/**  
Currently, to register a new application, go on **https://account.ely.by/dev/applications/**. Choose a *web* type application.  

You can also see debug info by using `RUST_LOG=RustyLauncher=debug cargo run`