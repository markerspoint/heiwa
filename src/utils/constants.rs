/// Application constants used throughout the application
/// This file centralizes all application naming and branding constants

/// The display name of the application (with proper casing)
pub const APP_NAME: &str = "Heiwa";

/// The display name with spaces for better readability
pub const APP_NAME_DISPLAY: &str = "Heiwa";

/// The lowercase version for file names, URLs, etc.
pub const APP_NAME_LOWERCASE: &str = "heiwa";

/// The identifier for the application (used in protocol registration, etc.)
pub const APP_IDENTIFIER: &str = "com.hainguyents13.heiwa";

/// The protocol scheme for deep linking
pub const APP_PROTOCOL: &str = "heiwa";

/// The protocol URL prefix
pub const APP_PROTOCOL_URL: &str = "heiwa://";

/// Short description of the application
pub const APP_DESCRIPTION_SHORT: &str = "Heiwa";

/// Long description of the application
pub const APP_DESCRIPTION_LONG: &str = "Heiwa is a modern, cross-platform soundboard for mechanical keyboards. It supports a wide range of keyboard sounds and is designed to be user-friendly and customizable.";

/// Version of the application (should match Cargo.toml)
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// CSS ID prefix for custom styles
pub const CSS_ID_PREFIX: &str = "heiwa";

/// Primary display author/owner name for branding.
pub const APP_AUTHOR_DISPLAY: &str = "Mark Ian D. Dela Cruz";

/// Normalize legacy author labels to the current display author.
pub fn display_author_name(author: Option<&str>) -> String {
    let value = author.unwrap_or("").trim();
    if value.is_empty()
        || value.eq_ignore_ascii_case("mechvibes")
        || value.eq_ignore_ascii_case("mechvibesdx")
        || value.eq_ignore_ascii_case("heiwa")
    {
        APP_AUTHOR_DISPLAY.to_string()
    } else {
        value.to_string()
    }
}
