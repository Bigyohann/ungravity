pub mod doctor;
pub mod error;
pub mod fs_utils;
pub mod icon;
pub mod keychain;
pub mod launcher;
pub mod metadata;
pub mod paths;
pub mod process;
pub mod profile;
pub mod shortcut;
pub mod sync;
pub mod template;

pub use error::{Result, UngravityError};
pub use metadata::{ProfileKind, ProfileMetadata};
pub use profile::{CreateProfileOptions, ProfileInfo, UpdateMetadataOptions};
