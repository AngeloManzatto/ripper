//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

pub mod check;
pub mod load;
pub mod locate;
pub mod pack;
pub mod read;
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

pub use load::load;
pub use pack::{DataFile, DataLocation, Kind, Pack, PackManifest};
