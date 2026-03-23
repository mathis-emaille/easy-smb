pub mod network_context;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Share {
    pub id: Uuid,
    pub name: String,
    pub unc_path: String,
    pub drive_letter: Option<char>,
    pub enabled: bool,
    pub notes: String,
    pub require_credentials: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ShareState {
    Disabled,
    Idle,
    PendingBackoff,
    Authenticating,
    Mapped,
    HostUnreachable,
    Conflict,
    Error(String),
}
