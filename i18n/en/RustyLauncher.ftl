refresh = Refresh
create = Create
cancel = Cancel
loading = Loading...
close = Close
show-details = Show details
delete = Delete
back = Back
check = Check
or = OR
go-to-bottom = Go to bottom
go-to-top = Go to top
width = Width
height = Height
enabled = Enabled
performance = Performance
something-went-wrong = Something went wrong...
no-search-results = Nothing here yet.
per-page = per page
sort-by = sort by
yes = Yes
no = No

java = Java
search = Search...
search-and-enter = Type in your search and press Enter...
watermelon = Watermelon.

navbar-instances = Profiles
navbar-settings = Settings
navbar-accounts = Accounts

inst-add = Add profile
inst-folder = Open Profile folder
inst-zero = It looks like you don't have any Profiles yet! Click the Add profile button to get started.
inst-loading = Loading Profiles...

inst-settings-title = Profile settings for { $value }
inst-settings-back-title = Profile settings

inst-settings-open-mc-folder = Open .minecraft folder

inst-settings-mem-title = Memory settings
inst-settings-mem-min = Min
inst-settings-mem-max = Max

inst-settings-jvm-loading = Loading Java installation(s)...
inst-settings-jvm-zero = No Java installations found, one will be automatically installed during a Profile's download.
inst-settings-jvm-defaults = Load optimized defaults
inst-settings-jvm-defaults-tooltip = This attempts to use Mojang's default optimized settings OR pick the most optimal GC settings for the Java version.
inst-settings-jvm-term = Real time logging
inst-settings-jvm-term-line = Log line limit
inst-settings-jvm-title = Java installations
inst-settings-jvm-custom-path = Enter custom Java path here...
inst-settings-jvm-custom-note = If your Java installation isn't shown here, you can enter your own custom Java path.
inst-settings-jvm-arg-title = Java arguments

inst-settings-jvm-check-title = Java check results
inst-settings-jvm-check = { $kind ->
    [success] This Java works correctly!
    [pathnone] Path doesn't exist.
    [invalid] Java executable returned invalid data while testing.
   *[unknown] Unknown results :(
}

inst-settings-savefail = Failed to save Profile settings, error: { $error }

inst-settings-jvm-btn-title = Java { $major }
inst-settings-jvm-tooltip =
    Version: { $version }
    Vendor: { $vendor }
    Path: { $path }

inst-settings-launch-options-title = Launch options
inst-settings-launch-options-window-size = Window size
inst-settings-launch-options-mangohud = Use MangoHud
inst-settings-launch-options-mangohud-tooltip = Attempts to enable the MangoHud overlay. This requires MangoHud to be globally installed on your Linux system.
inst-settings-launch-options-gamemode = Use Gamemode
inst-settings-launch-options-gamemode-tooltip = Attempts to enable Gamemode. This requires Gamemode to be globally installed on your Linux system.
inst-settings-launch-options-arg-title = Game arguments

inst-delete-title = Delete profile
inst-delete-msg = This will permanently delete all WORLDS, MODS, SHADERPACKS, RESOURCEPACKS and OTHER DATA. Are you sure?
inst-delete-success = Successfully deleted Profile!
inst-delete-btn = Delete (available in { $seconds })

inst-delete-fail = Failed to delete profile, error: { $error }

inst-creation-title = Profile creation
inst-creation-manager = Profile manager
inst-creation-name = Profile name
inst-creation-modlnotsupported = { $version } (unsupported by your modloader!)
inst-creation-name-input = Enter your Profile name here...
inst-creation-pick-modloader-version = Pick modloader version here...

inst-creation-err = { $kind ->
    [empty] Profile name cannot be empty!
    [long] Profile name cannot be longer than 255 characters!
    [reserved] Profile name is blocked by the OS!
    [nover] No Profile version selected!
    [taken] This profile name is already in use!
   *[unknown] Unknown error
}

inst-creation-toast-success = Successfully created Profile!
inst-creation-toast-manifest = Failed to fetch versions, error: { $error }
inst-creation-toast-creation = Failed to create Profile, error: { $error }

version-type = { $kind ->
   *[release] Release
    [snapshot] Snapshot
    [beta] Beta
    [alpha] Alpha
}

version-type-desc = { $kind ->
   *[release] Stable releases of Minecraft. Recommended.
    [snapshot] Unstable releases of Minecraft to test the latest updates.
    [beta] Beta versions of Minecraft, before version 1.0 but after Alpha.
    [alpha] The earliest versions of Minecraft.
}

modloader-desc = { $loader ->
   *[vanilla] The default Minecraft.
    [fabric] The most popular option for modern versions. Lightweight, used by many optimization mods.
    [quilt] Fork of Fabric with additional features.
    [neoforge] The modern alternative to Forge. Aims to be backwards-compatible with Forge but not guaranteed.
    [forge] The oldest modloader with the biggest version support & mod catalog.
}

inst-launch-toast-noacc = No account selected!
inst-launch-toast-noselectedacc = Select an account to use!
inst-launch-toast-nojvm = No Java compatible with this version found :(
inst-launch-toast-nover = Failed to load version detail, error: { $error }.
inst-launch-toast-autoselecting = Autoselecting Java { $major }...
inst-launch-toast-accrefresh = Refreshing Microsoft account, please wait...
inst-launch-toast-internalerr = Failed to launch Profile. Internal error: { $error }.

modrinth-search-type-title = Searching for...
modrinth-category-title = Categories
modrinth-show-unsupported = Show unsupported
modrinth-show-unsupported-tooltip = { $kind ->
   *[mod] Shows mods that don't support your Minecraft version. This may be very buggy and even game breaking sometimes.
    [resourcepack] Shows resourcepacks that don't support your Minecraft version. Usually this doesn't affect much, or it becomes very buggy/doesn't texture everything.
    [shader] Shows shaderpacks that don't support your Minecraft version. Usually, this barely has any effect.
}
modrinth-index = { $kind ->
   *[downloads] Downloads
    [relevance] Relevance
    [newest] Newest
    [updated] Recently updated
    [follows] Followers
}
modrinth-icon-error-toast = Failed to fetch icon. Error: { $error }.

offline-acc-title = Offline account creation
offline-acc-user = Username
offline-acc-user-input = Enter your username here...

offline-acc-toast-success = Successfully created offline account!

offline-acc-err = { $kind ->
    [empty] Username cannot be empty!
    [short] Username cannot be shorter than 3 characters!
    [long] Username cannot be longer than 16 characters!
    [invalid] Username can only contain letters, numbers and underscores!
   *[unknown] Unknown error
}

settings-general = General
settings-about = About

settings-themes = Themes
settings-theme-picker = Pick your favourite theme...
settings-theme-import = + Import theme

settings-mascot = Mascot
settings-mascot-picker = Choose your favourite mascot here...

settings-language = Language
settings-language-picker = Pick your language here...

settings-logging = Logging font
settings-logging-picker = Pick your favourite font for logging...

settings-danger = Dangerous buttons below!
settings-reset = Reset settings to defaults
settings-reset-accounts = Delete account data

settings-about-logs = Open logs folder
settings-about-git = Git repository hosted on Codeberg
settings-about-iced = Iced toolkit version { $version }

acc-add-offline = Add offline account
acc-add = Add { $provider } account

acc-manager = Account manager
acc-oauth-sub = Click this, and enter the code: { $code }
acc-oauth-title = Sign in
acc-updating = Refreshing account data...

dialogs-setting-reset-confirm = This will reset all settings to their defaults. Are you sure?
dialogs-account-reset-confirm = This will delete all account data. Are you sure?
dialogs-inst-kill-confirm = This will KILL the Profile, and may corrupt it. Only use this if the Profile is FROZEN.

dialogs-setting-reset = Successfully reset all settings to their defaults.
dialogs-account-reset = Successfully deleted all account data.

auth-toast-success = Successfully signed in with { $user }!
auth-toast-code = Failed to sign in. Failed to fetch device code.
auth-toast-invalid-code = Failed to sign in. Invalid code response.
auth-toast-code-edge = Failed to sign in. Internal error while making code request: { $error }
auth-toast-polling = Failed to sign in. Failed to poll token.
auth-toast-invalid-polling = Failed to sign in. Invalid token response.
auth-toast-polling-edge = Failed to sign in. Internal error while polling token: { $error }
auth-toast-info = Failed to sign in. Failed to fetch account info.
auth-toast-invalid-info = Failed to sign in. Invalid account info.
auth-toast-info-edge = Failed to sign in. Internal error while fetching account info: { $error }
auth-toast-cancel = Sign in cancelled.

io-conversion = Failed to turn { $file } into JSON/TOML. App may work incorrectly.
io-read = Failed to read { $file }. App may work incorrectly.

io-startup-error = { $kind ->
   *[settings] Failed to load settings
   [account-store] Failed to load account data
}

try-save-settings = Failed to save settings, error: { $error }.
try-save-account-data = Failed to save account data, error: { $error }.

download-progress-title = Downloading { $name }...
download-progress-type = { $kind ->
    [lib] libraries
    [assets] assets
    [auth] skin system
    [client] client
   *[fallback] unknown
}

download-toast-success = Downloads finished!

download-errors = { $number ->
    [one] Failed to download { $number } file.
   *[other] Failed to download { $number } files.
}
download-errors-title = Some files failed to download :(

download-cancel = Download cancelled.

download-prep-title = Download preparation...
download-prep-sub = { $kind ->
   *[manifest] Launching Minecraft download...
    [skin] Launching skin system download...
    [forge] Launching { $name } download...
}
download-prep-fail = Failed to start download. Error: { $error }.

forge-title = Installing { $name }...
forge-cancel = Cancelled installation of { $name }.
forge-errors = There was a fatal error while installing { $name } :(
forge-complete = { $name } install complete :)

log-window-title = Logs for { $instance }
log-window-title-stopped = Logs for { $instance } (Exited)

mc-terms = { $term ->
   *[mods] { $number ->
        [one] Mod
       *[other] Mods
    }
    [resource] { $number ->
        [one] Resourcepack
       *[other] Resourcepacks
    }
    [shader] { $number ->
        [one] Shaderpack
       *[other] Shaderpacks
    }
}

open-link = Opened link, check your browser!
link-open-warn = You are about to open the link { $link }. Are you sure?
link-open-title = Open link