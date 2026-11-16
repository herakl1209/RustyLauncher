pub mod accounts;
pub mod modrinth;
pub mod profile_settings;
pub mod profiles;
pub mod settings;

pub use accounts::Accounts;
pub use modrinth::Modrinth;
pub use profile_settings::ProfileSettings;
pub use settings::Settings;

pub enum Screen {
    Profiles,
    Settings(Settings),
    Accounts(Accounts),
    ProfileSettings(ProfileSettings),
    Modrinth(Modrinth),
}
