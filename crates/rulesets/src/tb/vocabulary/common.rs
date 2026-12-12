//! Types every character of the script uses.

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// A player at the table, as the setup names them.
pub use clocktower_domain::PlayerId;

/// A character, by its id in the script tool's data (`script-tool-roles`),
/// such as `investigator`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CharacterId(pub String);
