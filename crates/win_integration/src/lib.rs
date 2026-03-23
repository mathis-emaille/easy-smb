#[cfg(windows)]
pub mod smb;
#[cfg(windows)]
pub mod nlm;


#[derive(thiserror::Error, Debug)]
pub enum WinError {
    #[error("Windows API Error: {0}")]
    OsError(String),
}
