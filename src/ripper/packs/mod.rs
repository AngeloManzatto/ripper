//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod pack;
pub mod load;
pub mod locate;
pub mod error;
pub mod read;
pub mod check;
pub mod validate;

#[cfg(test)]
pub mod tests;

//-----------------------------------------------------
// Constants
//-----------------------------------------------------

pub const SUPPORTED_FORMAT_VERSION: u32 = 1;

//-----------------------------------------------------
// Exports
//-----------------------------------------------------

pub use pack::{DataFile, DataLocation, Kind, Pack, PackManifest};
pub use load::load;