mod aiff;
mod ape;
mod dff;
mod dsf;
mod flac;
mod m4a;
mod tak;
mod tta;
mod wav;
mod wavpack;

pub use ape::{ApeInfo, ApeParseError};
pub use tak::{TakInfo, TakParseError};
pub use tta::{TtaInfo, TtaParseError};
