refresh = Refresh
create = Create
cancel = Cancel
loading = Loading...
close = Close
show-details = Show details
delete = Delete
reset = Reset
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
per-page = per page: { $number }
sort-by = sort by: { $thing }
yes = Yes
no = No

-mod = { $case ->
   *[nominative] mod
    [plural] { $form ->
        [uppercase] Mods
       *[lowercase] mods
    }
    [screaming] MODS
}
-resourcepack = { $case ->
   *[nominative] resourcepack
    [plural] { $form ->
        [uppercase] Resourcepacks
       *[lowercase] resourcepacks
    }
    [screaming] RESOURCEPACKS
}
-shaderpack = { $case ->
   *[nominative] shader
    [plural] { $form ->
        [uppercase] Shaders
       *[lowercase] shaders
    }
    [screaming] SHADERS
}

# compared to the russian language, here we also need uppercase nominative, since it goes like Profile settings and not Settings for Profile
-profile = {$case ->
   *[nominative] { $form ->
        [uppercase] Profile
       *[lowercase] profile
    }
    [plural] { $form ->
       *[uppercase] Profiles
        [lowercase] profiles
    }
}

search = Search...
search-and-enter = Type in your search and press Enter...
watermelon = Watermelon.

navbar-instances = { -profile(case: "plural") }
navbar-settings = Settings
navbar-accounts = Accounts

inst-add = Add { -profile }
inst-folder = Open { -profile } folder
inst-zero = It looks like you don't have any { -profile(case: "plural", form: "lowercase") } yet!
inst-loading = Loading { -profile(case: "plural", form: "lowercase") }...

inst-settings-title = { -profile(form: "uppercase") } settings for { $value }
inst-settings-back-title = { -profile(form: "uppercase") } settings

inst-settings-open-mc-folder = Open .minecraft folder

inst-settings-mem-title = Memory settings
inst-settings-mem-min = Min
inst-settings-mem-max = Max

inst-settings-jvm-loading = Loading Java installation(s)...
inst-settings-jvm-zero = No Java installations found, one will be automatically installed during a { -profile } download.
inst-settings-jvm-defaults = Load optimized defaults
    .tooltip = This attempts to use Mojang's default optimized settings OR pick the most optimal GC settings for the Java version used.
inst-settings-jvm-term = Real time logging
inst-settings-jvm-term-line = Log line limit
inst-settings-jvm-title = Java installations
inst-settings-jvm-arg-title = Java arguments

inst-settings-savefail = Failed to save { -profile } settings, error: { $error }
inst-cache-update-fail = Failed to update { -profile } { $name }, error: { $error }

inst-settings-jvm-dialog-btn = Open Java picker
inst-settings-jvm-dialog-input-placeholder = Search by version...
inst-settings-jvm-dialog-title = Java picker
inst-settings-jvm-dialog-major = Major
inst-settings-jvm-dialog-vendor = Vendor
inst-settings-jvm-dialog-version = Version

inst-settings-launch-options-title = Launch options
inst-settings-launch-options-window-size = Window size
inst-settings-launch-options-mangohud = Use MangoHud
    .tooltip = Attempts to enable the MangoHud overlay. This requires MangoHud to be globally installed on your Linux system.
inst-settings-launch-options-gamemode = Use Gamemode
    .tooltip = Attempts to enable Gamemode. May reduce battery life. Requires Gamemode to be globally installed on your Linux system.
inst-settings-launch-options-arg-title = Game arguments

inst-delete-title = Delete profile
inst-delete-msg = This will permanently delete all WORLDS,  { -mod(case: "screaming") }, { -resourcepack(case: "screaming") }, { -shaderpack(case: "screaming") } and OTHER DATA. Are you sure?
inst-delete-success = Successfully deleted { -profile }!
inst-delete-btn = Delete (available in { $seconds })

inst-delete-fail = Failed to delete profile, error: { $error }

inst-creation-title = { -profile(form: "uppercase") } creation
inst-creation-manager = { -profile(form: "uppercase") } manager
inst-creation-name = { -profile(form: "uppercase") } name
inst-creation-modlnotsupported = { $version } (unsupported by your modloader!)
inst-creation-name-input = Enter your { -profile } name here...
inst-creation-pick-modloader-version = Pick modloader version here...

inst-creation-err = { $kind ->
    [empty] { -profile(case: "uppercase") } name cannot be empty!
    [long] { -profile(case: "uppercase") } name cannot be longer than 255 characters!
    [reserved] { -profile(case: "uppercase") } name is blocked by the OS!
    [nover] No { -profile } version selected!
    [taken] This { -profile } name is already in use!
   *[unknown] Unknown error
}

inst-creation-toast-success = Successfully created { -profile }!
inst-creation-toast-manifest = Failed to fetch versions, error: { $error }
inst-creation-toast-creation = Failed to create { -profile }, error: { $error }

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
    [fabric] The most popular option for modern versions. Lightweight, used by many optimization { -mod(case: "plural") }.
    [quilt] Fork of Fabric with additional features.
    [neoforge] The modern alternative to Forge. Aims to be backwards-compatible with Forge but not guaranteed.
    [forge] The oldest modloader with the largest version coverage and { -mod(case: "plural") } catalog.
}

inst-launch-toast-noacc = No account selected!
inst-launch-toast-noselectedacc = Select an account to use!
inst-launch-toast-nojvm = No Java compatible with this version found :(
inst-launch-toast-nover = Failed to load version detail, error: { $error }.
inst-launch-toast-autoselecting = Autoselecting Java { $major }...
inst-launch-toast-internalerr = Failed to launch { -profile }. Internal error: { $error }.

modrinth-search-type-title = Searching for...
modrinth-category-title = Categories
modrinth-show-unsupported = Show unsupported

# raw key value instead of variable, because for different languages variables may just not be enough
modrinth-version-pick-mod = Pick { -mod } version here...
modrinth-version-pick-resourcepack = Pick { -resourcepack } version here...
modrinth-version-pick-shader = Pick { -shaderpack } version here...

modrinth-version-add = Add to download queue
modrinth-version-remove = Remove from download queue

# use raw keys here. attributes don't quite fit because of showing expressions right into the macro
modrinth-show-unsupported-mod-tooltip = Show mods that are incompatible with your Minecraft version. This may cause the mod to break or crash the game.
modrinth-show-unsupported-resource-tooltip = Show resourcepacks that are incompatible with your Minecraft version. This may cause the game textures to glitch.
modrinth-show-unsupported-shader-tooltip = Show shaderpacks that are incompatible with your Minecraft version. This usually has little to no effect.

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
settings-appearance = Appearance
settings-about = About

settings-themes = Themes
settings-theme-import = + Import theme

settings-mascot = Mascot
    .info = This is the icon that will be displayed in the bottom of the sidebar.
settings-mascot-picker = Choose your favourite mascot here...

settings-language = Language
settings-language-picker = Pick your language here...

settings-logging = Logging font
settings-logging-picker = Pick your favourite font for logging...

settings-danger = Danger zone
settings-reset = Reset settings to defaults
    .info = This will reset all launcher settings to their defaults (except language).
settings-reset-accounts = Delete account data
    .info = This will delete all account data from the launcher.

acc-add-offline = Add offline account
offline = Offline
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
auth-toast-code-edge = Failed to sign in. Internal error while making code request: { $error }
auth-toast-polling = Failed to sign in. Failed to poll token.
auth-toast-invalid-polling = Failed to sign in. Invalid token response.
auth-toast-polling-edge = Failed to sign in. Internal error while polling token: { $error }
auth-toast-info-edge = Failed to sign in. Internal error while fetching account info: { $error }
auth-toast-cancel = Sign in cancelled.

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
        [one] { -mod }
       *[other] { -mod(case: "plural", form: "uppercase") }
    }
    [resource] { $number ->
        [one] { -resourcepack }
       *[other] { -resourcepack(case: "plural", form: "uppercase") }
    }
    [shader] { $number ->
        [one] { -shaderpack }
       *[other] { -shaderpack(case: "plural", form: "uppercase") }
    }
}

open-link = Opened link, check your browser!
link-open-warn = You are about to open the link { $link }. Are you sure?
link-open-title = Open link

generic-error = { $kind ->
    [network] Couldn't reach { $what }, please check your internet connection. Error: { $error }.
    [serialization] Received invalid data from { $what }. Error: { $error }.
   *[unknown] { $what } unknown error: { $error }.
}

download-error-io = I/O error during download at path { $path }. Error: { $error }.
download-error-network = Network error: { $error }.
download-error-checksum = Checksum mismatch: expected { $expected }, got { $got }.

dynamic-title-instance-settings = { -profile(form: "uppercase") } settings
