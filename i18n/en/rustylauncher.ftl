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
something-went-wrong = Something went wrong...
no-search-results = Nothing here yet.
sort-by = sort by
per-page = per page
yes = Yes
no = No
error = Error
please-wait = Please wait...
nothing = Nothing
unknown = Unknown
always = Always
never = Never
scroll-to-start = Scroll to top
scroll-to-bottom = Scroll to bottom
change = Change
add = Add
preview = Preview
kill = Kill
path = Path
name = Name
checking = Checking...
update = Update
left = Left
right = Right
select-all = Select all
deselect-all = Deselect all
website = Website
version = Version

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

# compared to Russian, here we also need uppercase nominative, since it goes like Profile settings and not Settings for Profile
-profile = { $case ->
   *[nominative] { $form ->
        [uppercase] Profile
       *[lowercase] profile
    }
    [plural] { $form ->
       *[uppercase] Profiles
        [lowercase] profiles
    }
}

-skin-system = Ely.by
-content-store = Modrinth

search = Search...
watermelon = Watermelon.

navbar-profiles = { -profile(case: "plural") }
navbar-settings = Settings
navbar-accounts = Accounts

inst-add = Add { -profile }
inst-folder = Open { -profile } folder
inst-loading = Loading { -profile(case: "plural", form: "lowercase") }...
inst-add-profiles = Add { -profile(case: "plural", form: "lowercase") }

inst-settings-title = { -profile(form: "uppercase") } settings for { $name } - { $version }
inst-settings-back-title = { -profile(form: "uppercase") } settings

inst-settings-minecraft-version = Minecraft version: { $version }
inst-settings-change-profile-name = Change { -profile } name
inst-settings-use-ely-patch = Download and apply { -skin-system } patch
    .info = The patch is needed for replacing Mojang skins with { -skin-system } skins.
inst-settings-use-ely-patch-with-ely-account = With { -skin-system } account

inst-settings-open-mc-folder = Open Minecraft folder

inst-settings-mem-title = Memory settings
inst-settings-mem-min = Min
inst-settings-mem-max = Max

inst-settings-jvm-defaults = Load optimized defaults
    .tooltip = When enabled, the launcher picks the best Java settings for performance.
inst-settings-jvm-title = Java picker
inst-settings-jvm-args-title = Custom Java arguments
inst-settings-jvm-args-presets = Java argument presets...

inst-settings-savefail = Failed to save { -profile } settings, error: { $error }
inst-cache-update-fail = Failed to update { -profile } { $name }, error: { $error }

inst-settings-jvm-dialog-btn = Java picker...
inst-settings-jvm-dialog-input-placeholder = Search by version...
inst-settings-jvm-dialog-title = Java picker
inst-settings-jvm-dialog-no-java-downloads-available = No Mojang Java downloads found for your platform!

inst-settings-add-mods = Add { -mod(case: "plural") }...
inst-settings-add-resourcepacks = Add { -resourcepack(case: "plural") }...
inst-settings-add-shaderpacks = Add { -shaderpack(case: "plural") }...
inst-settings-check-for-updates = Check for updates 

inst-settings-mods-unavailable = Mods aren't available in Vanilla.

inst-settings-sandbox = Sandbox
inst-settings-sandbox-enable = Enable sandbox
    .info = Sandboxing helps keep your computer safer from malicious mods by restricting access to what the game can access.
inst-settings-sandbox-allow-network = Allow network
inst-settings-sandbox-read-only-paths = Read-only paths
    .info = Additional paths that you allow the game to read while sandboxed.
inst-settings-sandbox-read-write-paths = Read-write paths
    .info = Additional paths that you allow the game to read & write to while sandboxed.

inst-settings-launch-options-title = Launch options
inst-settings-launch-options-wrapper-args-title = Custom wrapper arguments
inst-settings-launch-options-wrapper-args-presets = Wrapper argument presets...
inst-settings-launch-options-game-args-title = Custom game arguments
inst-settings-launch-options-game-args-presets = Game argument presets...
inst-settings-launch-options-real-time-logging = Real-time logging

inst-move-to-trash-title = Move { -profile } to trash
inst-move-to-trash-warning = This will move the { -profile } to trash (worlds & their achievements, saved servers and other data). Are you sure?

inst-moved-to-trash = Successfully moved { -profile } to trash!

inst-creation-title = { -profile(form: "uppercase") } creation
inst-creation-manager = { -profile(form: "uppercase") } manager
inst-creation-name = { -profile(form: "uppercase") } name
inst-creation-name-input = { -profile(form: "uppercase") } name ({ $version })
inst-creation-name-input-fallback = { -profile(form: "uppercase") } name
inst-creation-pick-modloader-version = Pick modloader version...
inst-creation-modloader-unsupported = There are no available { $modloader } versions for { $version }.
inst-creation-version-not-selected = Select a game version to create!
inst-creation-modloader-version-not-selected = Select a modloader version or switch to Vanilla to create!
inst-creation-modloader-version = Modloader version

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
modloader-desc-neoforge = The modern alternative to Forge. Aims to be backwards-compatible with Forge, but this is not guaranteed.
modloader-desc-forge = The oldest modloader with the largest version coverage and { -mod } catalog.
modloader-desc-ornithe = A port of Fabric for versions below 1.14.4.

inst-launch-toast-noacc = No account selected!
inst-launch-toast-noselectedacc = Select an account to use!
inst-launch-toast-nojvm = No Java compatible with this version found :(
inst-launch-toast-nover = Failed to load version details, error: { $error }.
inst-launch-toast-autoselecting = Autoselecting Java { $major }...
inst-launch-toast-internalerr = Failed to launch { -profile }. Internal error: { $error }.

modrinth-category-title = Categories
modrinth-unsupported-mod = Unsupported { -mod(case: "plural") }
modrinth-unsupported-resourcepack = Unsupported { -resourcepack(case: "plural") }
modrinth-unsupported-shader = Unsupported { -shaderpack(case: "plural") }
modrinth-unsupported-other = Unsupported { $other }
modrinth-no-ai = No AI
modrinth-select-category-placeholder = Category to add

modrinth-pick-version = Pick version

modrinth-version-add = Select for download
modrinth-version-remove = Deselect from downloads

modrinth-in-queue = [selected for download]
modrinth-installed = [installed]
modrinth-items-in-queue = { $number } selected for download

modrinth-dont-ask-again = Don't ask again

modrinth-select-mod = Select { -mod }
modrinth-select-resourcepack = Select { -resourcepack }
modrinth-select-shader = Select { -shaderpack }
modrinth-select-other = Select { $other }

modrinth-no-description-provided = No description provided

# use raw keys here. attributes don't quite fit because of showing expressions right into the macro
modrinth-show-unsupported-mod-tooltip = Show { -mod(case: "plural") } that are incompatible with your Minecraft version. This may cause the mod to break or crash the game.
modrinth-show-unsupported-resource-tooltip = Show { -resourcepack(case: "plural") } that are incompatible with your Minecraft version. This may cause the game textures to glitch.
modrinth-show-unsupported-shader-tooltip = Show { -shaderpack(case: "plural") } that are incompatible with your Minecraft version. This usually has little to no effect.

modrinth-index-downloads = Downloads
modrinth-index-relevance = Relevance
modrinth-index-newest = Newest
modrinth-index-updated = Updated
modrinth-index-follows = Follows

modrinth-icon-error-toast = Failed to grab { -content-store } icon. Error: { $error }.

http-cache-clearing = Clearing on-disk cache...
http-cache-cleared = Successfully cleared on-disk cache!

offline-acc-title = Offline account creation
offline-acc-user-input = Username
offline-acc-allow-non-latin-characters = Allow non-Latin characters

offline-acc-toast-success = Successfully created offline account!

offline-acc-empty = Enter a username!
offline-acc-short = Username can't be shorter than { $min } characters!
offline-acc-non-latin-characters = Username can't contain non-Latin characters!

change-profile-name-title = Change { -profile } name
change-profile-name-input = New name
change-profile-name-toast = Successfully changed { -profile } name!

settings-general = General
settings-appearance = Appearance
settings-about = About

settings-themes = Themes
settings-custom-themes = Custom themes

settings-sidebar-placement = Sidebar placement

settings-scale-factor = Scale factor
    .info = This determines the scale factor for all of the app windows.

settings-mascot = Mascot
    .info = This is the icon that will be displayed at the bottom of the sidebar.
    .placeholder = Choose your favourite icon...

settings-language = Language

settings-hardware-acceleration = Hardware acceleration
    .info = Use the GPU for a smoother launcher experience. Requires a restart!

settings-automatic-java-download = Automatically download Java

settings-automatic-java-download-missing = Required Java is missing

settings-link-dialog = Ask before opening external links
    .info = This applies only to the { -content-store } browser.

settings-unstable-update-releases = Allow updating to unstable releases
    .info = This enables Alpha and Beta versions for the update checker.

settings-monospace-font = Monospace font
    .info = This font will be used for displaying logs and launcher errors.
settings-monospace-font-picker = Pick a monospace font...

settings-clear-cache = Clear disk cache
    .info = This will clear the on-disk launcher cache. May free up some disk space.

settings-danger = Danger zone
settings-reset = Reset settings to defaults
    .info = This will reset all launcher settings to their defaults (except language).

settings-about-version = Version { $version }
settings-about-made-by = Made by { $authors }
settings-about-open-logs-folder = Open logs folder

acc-add-offline = Add offline account
offline = Offline
acc-add = Add { $provider } account

acc-add-accounts = Add accounts

acc-make-primary = Make primary
acc-change-skin = Change skin
acc-view-skin = View skin

auth-toast-success = Successfully signed in as { $user }!
auth-toast-already-exists = Account { $user } is already added!
auth-toast-cancel = Sign-in cancelled.

dialog-error-settings-title = Failed to load settings
dialog-error-themes-title = Failed to load theme
dialog-error-account-store-title = Failed to load/save account data
dialog-error-cache-title = Failed to load disk cache
dialog-error-inst-settings-title = Failed to save { -profile } settings
dialog-error-inst-metadata-title = Failed to save { -profile } metadata
dialog-error-rinth-download-task-title = Failed to save { -profile } { -content-store } metadata
dialog-error-inst-creation-title = Failed to create { -profile }
dialog-error-account-title = Failed to log in
dialog-error-download-entries-title = Failed to prepare download
dialog-error-launching-profile-title = Failed to launch { -profile }
dialog-error-move-to-trash-title = Failed to move to trash

try-save-settings = Failed to save settings, error: { $error }.
try-save-account-data = Failed to save account data, error: { $error }.

downloading-minecraft = Downloading Minecraft...
downloading-ely-patch = Downloading { -skin-system } patches...
downloading-authlib-injector = Downloading authlib-injector...
downloading-java = Downloading Java...
downloading-mod-modrinth = Downloading { -mod(case: "plural") }...
downloading-resourcepack-modrinth = Downloading { -resourcepack(case: "plural") }...
downloading-shaderpack-modrinth = Downloading { -shaderpack(case: "plural") }...

download-files-left = { $files_downloaded } / { $files_total } files downloaded

download-toast-success = Downloads finished!

download-errors = { $number ->
    [one] Failed to download { $number } file.
   *[other] Failed to download { $number } files.
}
download-errors-title = Some files failed to download :(

download-cancel = Download cancelled.

preparing-for-download-minecraft = Preparing to download Minecraft...
preparing-for-download-java = Preparing to download Java...
preparing-for-download-ely-patch = Preparing to download { -skin-system } patches...
preparing-for-download-authlib-injector = Preparing to download authlib-injector...
preparing-for-download-modrinth = Preparing to download from { -content-store }...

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

reqwest-error-generic = An unknown network error has occurred: { $error }.
reqwest-error-status = Network error: the server returned an error status ({ $status }). Try again later.
reqwest-error-timeout = Network error: request timed out. Check your internet connection.
reqwest-error-connection = Network error: connection error. Check your internet connection. Error: { $error }.
reqwest-error-body = Network error: failure while reading the response body. Check your internet connection. Error: { $error }.
reqwest-error-decode = Network error: failure while decoding the response. Error: { $error }.

io-error-generic = An unknown I/O error has occurred: { $error }.
io-error-not-found = Error: file not found.
io-error-already-exists = Error: file already exists.
io-error-not-dir = Error: file is not a directory.
io-error-storage-full = Error: your device is out of storage space. Free up some disk space.
io-error-invalid-filename = Error: invalid filename. Try using a different name.
io-error-unexpected-eof = Error: I/O operation got an unexpected EOF.
io-error-oom = Error: out of memory.

# these errors are mostly for technical users, so why bother much with giving them their 50 variants?
json-error = Error while parsing JSON: { $error }.
toml-de-error = Error while parsing TOML: { $error }.
toml-ser-error = Error while serializing TOML: { $error }.

zip-error-generic = An unknown zip error has occurred: { $error }.
zip-error-invalid-archive = Error while working with zip: invalid archive. Additional info: { $info }.
zip-error-unsupported-archive = Error while working with zip: unsupported archive. Additional info: { $info }.

join-paths-error = Error while joining paths. This is a really rare error and shouldn't happen. Try reinstalling the { -profile }. Error: { $error }.
image-operation-error = Image operation error: { $error }.
http-date-error = HTTP date parser error: { $error }.
system-time-error = System time error: { $error }.
move-to-trash-error = Error while moving to trash: { $error }.
tokio-join-error = Tokio join error: { $error }.

no-file-picked-error = No file picked!

title-instance-settings = { -profile(form: "uppercase") } settings

title-modrinth-mods = { -content-store } { -mod(case: "plural") }
title-modrinth-resourcepacks = { -content-store } { -resourcepack(case: "plural") }
title-modrinth-shaderpacks = { -content-store } { -shaderpack(case: "plural") }
title-modrinth = { -content-store }

title-logs = { $name } logs
title-logs-exited = { $name } (Exited)

minecraft-logs-uploaded = Minecraft logs uploaded
minecraft-logs-uploaded-link = Click here to go to the mclo.gs link
minecraft-logs-upload = Upload to mclo.gs

account-sign-in = Account sign-in

argument-presets-title-wrapper = Wrapper argument presets
argument-presets-title-game = Game argument presets
argument-presets-title-java = Java argument presets
no-argument-presets = No argument presets found!

skin-viewer = Skin viewer

kill-profile = Kill { -profile }
kill-profile-text = This will kill the { -profile } and may CORRUPT DATA, such as world saves. Only use this if the { -profile } is FROZEN!

update-checker = Update checker
update-checker-select-for-update = Select new versions for download

moved-to-trash = Successfully moved to trash!
