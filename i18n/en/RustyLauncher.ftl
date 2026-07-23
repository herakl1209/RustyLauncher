refresh = Refresh
create = Create
cancel = Cancel
loading = Loading...
close = Close
clear = Clear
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
sort-by = sort by
per-page = per page
yes = Yes
no = No
error = Error
please-wait = Please wait...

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
watermelon = Watermelon.

navbar-instances = { -profile(case: "plural") }
navbar-settings = Settings
navbar-accounts = Accounts

inst-add = Add { -profile }
inst-folder = Open { -profile } folder
inst-zero = It looks like you don't have any { -profile(case: "plural", form: "lowercase") } yet!
inst-loading = Loading { -profile(case: "plural", form: "lowercase") }...

inst-settings-title = { -profile(form: "uppercase") } settings for { $name } - { $version }
inst-settings-back-title = { -profile(form: "uppercase") } settings

inst-settings-open-mc-folder = Open Minecraft folder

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

inst-creation-toast-success = Successfully created { -profile }!
inst-creation-toast-manifest = Failed to fetch versions, error: { $error }
inst-creation-toast-creation = Failed to create { -profile }, error: { $error }

version-type-release = Release
    .description = Stable releases of Minecraft. Recommended.
version-type-snapshot = Snapshot
    .description = Unstable releases of Minecraft used to test the upcoming releases.
version-type-beta = Beta
    .description = Beta versions of Minecraft (pre-1.0).
version-type-alpha = Alpha
    .description = The earliest versions of Minecraft.

modloader-desc-vanilla = The default Minecraft.
modloader-desc-fabric = The most popular option for modern versions. Lightweight, used by many optimization { -mod(case: "plural") }.
modloader-desc-quilt = Fork of Fabric with additional features.
modloader-desc-neoforge = The modern alternative to Forge. Aims to be backwards-compatible with Forge but not guaranteed.
modloader-desc-forge = The oldest modloader with the largest version coverage and { -mod } catalog.

inst-launch-toast-noacc = No account selected!
inst-launch-toast-noselectedacc = Select an account to use!
inst-launch-toast-nojvm = No Java compatible with this version found :(
inst-launch-toast-nover = Failed to load version detail, error: { $error }.
inst-launch-toast-autoselecting = Autoselecting Java { $major }...
inst-launch-toast-internalerr = Failed to launch { -profile }. Internal error: { $error }.

modrinth-search-type-title = Searching for...
modrinth-category-title = Categories
modrinth-show-unsupported = Show unsupported

modrinth-search-hit-title = { $title } by { $author }

# raw key value instead of variable, because for different languages variables may just not be enough
modrinth-version-pick-mod = Pick { -mod } version here...
modrinth-version-pick-resourcepack = Pick { -resourcepack } version here...
modrinth-version-pick-shader = Pick { -shaderpack } version here...

modrinth-version-add = Select for download
modrinth-version-remove = Deselect from downloads

modrinth-in-queue = [selected for download]
modrinth-installed = [installed]
modrinth-items-in-queue = { $number } items for download
# an exclamation mark. exicitng!111!
modrinth-download = Download!

modrinth-dont-ask-again = Don't ask again

# use raw keys here. attributes don't quite fit because of showing expressions right into the macro
modrinth-show-unsupported-mod-tooltip = Show mods that are incompatible with your Minecraft version. This may cause the mod to break or crash the game.
modrinth-show-unsupported-resource-tooltip = Show resourcepacks that are incompatible with your Minecraft version. This may cause the game textures to glitch.
modrinth-show-unsupported-shader-tooltip = Show shaderpacks that are incompatible with your Minecraft version. This usually has little to no effect.

modrinth-index-downloads = Downloads
modrinth-index-relevance = Relevance
modrinth-index-newest = Newest
modrinth-index-updated = Updated
modrinth-index-follows = Follows

modrinth-icon-error-toast = Failed to grab Modrinth icon. Error: { $error }.

modrinth-cache-clear-dialog-text = Clearing Modrinth icon cache. This shouldn't take too long.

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

settings-language = Language

settings-link-dialog = Ask before opening external links
    .info = This applies only to the Modrinth browser.

settings-logging = Logging font
settings-logging-picker = Pick your favourite font for logging...

settings-clear-modrinth-cache = Clear Modrinth icon cache
    .info = This will clear the Modrinth icon cache. Useful for freeing up a tiny bit of space on your disk.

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

dialogs-setting-reset-confirm = This will reset all settings to their defaults. Are you sure?
dialogs-account-reset-confirm = This will delete all account data. Are you sure?
dialogs-modrinth-cache-clear-confirm = This will clear the Modrinth icon cache. Are you sure?
dialogs-inst-kill-confirm = This will KILL the Profile, and may corrupt it. Only use this if the Profile is FROZEN.

dialogs-setting-reset = Successfully reset all settings to their defaults.
dialogs-account-reset = Successfully deleted all account data.
dialogs-modrinth-cache-clear = Successfully cleared Modrinth cache.

auth-toast-success = Successfully signed in with { $user }!
auth-toast-already-exists = Account { $user } is already added!
auth-toast-cancel = Sign in cancelled.

dialog-error-settings-title = Failed to load settings
dialog-error-themes-title = Failed to load theme
dialog-error-account-store-title = Failed to load account data
dialog-error-modrinth-icon-cache-title = Failed to load Modrinth disk cache
dialog-error-inst-settings-title = Failed to save { -profile } settings
dialog-error-inst-creation-title = Failed to create { -profile }
dialog-error-account-title = Failed to login
dialog-error-modrinth-icon-cache-clear-title = Failed to clear Modrinth icon cache

try-save-settings = Failed to save settings, error: { $error }.
try-save-account-data = Failed to save account data, error: { $error }.

downloading-minecraft = Downloading Minecraft...
downloading-skin-system = Downloading skin system...
downloading-mod-modrinth = Downloading { -mod(case: "plural") } from Modrinth...
downloading-resourcepack-modrinth = Downloading { -resourcepack(case: "plural") } from Modrinth...
downloading-shaderpack-modrinth = Downloading { -shaderpack(case: "plural") } from Modrinth...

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

mc-mod = { $number ->
    [one] { -mod }
   *[other] { -mod(case: "plural", form: "uppercase") } 
}
mc-resourcepack = { $number ->
    [one] { -resourcepack }
   *[other] { -resourcepack(case: "plural", form: "uppercase") } 
}
mc-shader = { $number ->
    [one] { -shaderpack }
   *[other] { -shaderpack(case: "plural", form: "uppercase") } 
}

open-link = Opened link, check your browser!
clipboard-copied = Copied to clipboard!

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

reqwest-error-generic = An unknown network error has occured: { $error }.
reqwest-error-status = Network error: server has returned error status ({ $status }). Try again later.
reqwest-error-timeout = Network error: request timed out. Check your internet connection.
reqwest-error-connection = Network error: connection error. Check your internet connection. Error: { $error }.
reqwest-error-body = Network error: failure while reading request body. Check your internet connection. Error: { $error }.
reqwest-error-decode = Network error: failure while decoding request. Error: { $error }.

io-error-generic = An unknown I/O error has occured: { $error }.
io-error-not-found = Error: file not found.
io-error-already-exists = Error: file already exists.
io-error-not-dir = Error: file is not a directory.
io-error-storage-full = Error: your device is out of storage space. Free some disk space.
io-error-invalid-filename = Error: invalid filename. Try using a different name.
io-error-unexpected-eof = Error: I/O operation got unexpected EOF.
io-error-oom = Error: out of memory.

# these errors are mostly for technical users, so why bother much with giving them their 50 variants?
json-error = Error while parsing JSON: { $error }.
toml-de-error = Error while parsing TOML: { $error }.
toml-ser-error = Error while serializing TOML: { $error }.

zip-error-generic = An unknown zip error has occured: { $error }.
zip-error-invalid-archive = Error while working with zip: invalid archive. Additional info: { $info }.
zip-error-unsupported-archive = Error while working with zip: unsupported archive. Additional info: { $info }.

join-paths-error = Error while joining paths. This is a really rare error and shouldn't happen. Try reinstalling the profile. Error: { $error }.

no-file-picked-error = No file picked!

dynamic-title-instance-settings = { -profile(form: "uppercase") } settings

dynamic-title-modrinth-mods = Modrinth { -mod } browser
dynamic-title-modrinth-resourcepacks = Modrinth { -resourcepack } browser
dynamic-title-modrinth-shaderpacks = Modrinth { -shaderpack } browser
dynamic-title-modrinth = Modrinth browser # fallback
