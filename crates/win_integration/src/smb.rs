use std::ffi::OsStr;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use windows::Win32::NetworkManagement::WNet::{
    WNetCancelConnection2W, WNetGetConnectionW,
    CONNECT_UPDATE_PROFILE,
};
use windows::Win32::Storage::FileSystem::GetLogicalDrives;
use windows::core::PCWSTR;
use windows::core::PWSTR;
use crate::WinError;
use tracing::{info, warn};

fn to_pcwstr(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

/// Maps a network drive using the net use command
/// This operates as the most reliable approach because it handles Windows credential prompts
/// and functions consistently across all Windows versions without complex Win32 pointer issues
pub fn map_drive(unc_path: &str, drive_letter: Option<char>, user: Option<&str>, pass: Option<&str>) -> Result<(), WinError> {
    let mut args = vec!["use".to_string()];
    
    if let Some(dl) = drive_letter {
        args.push(format!("{}:", dl));
    } else {
        args.push("*".to_string()); // Auto-assign
    }
    
    args.push(unc_path.to_string());
    
    if let Some(password) = pass {
        args.push(password.to_string());
    }
    if let Some(username) = user {
        args.push(format!("/user:{}", username));
    }
    
    args.push("/persistent:no".to_string());
    
    info!("Mapping drive: net use {} {} ...", 
        drive_letter.map(|c| format!("{}:", c)).unwrap_or("*".to_string()),
        unc_path
    );
    
    use std::os::windows::process::CommandExt;
    let output = std::process::Command::new("net")
        .args(&args)
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .output()
        .map_err(|e| WinError::OsError(format!("Failed to execute net use: {}", e)))?;
    
    if output.status.success() {
        info!("Successfully mapped {} to {}", unc_path, drive_letter.map(|c| format!("{}:", c)).unwrap_or("auto".to_string()));
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let error_msg = if !stderr.is_empty() {
            stderr.trim().to_string()
        } else {
            stdout.trim().to_string()
        };
        warn!("net use failed: {}", error_msg);
        Err(WinError::OsError(format!("net use failed: {}", error_msg)))
    }
}

/// Checks whether a drive letter is currently mapped to a network share
pub fn is_drive_mapped(drive_letter: char) -> bool {
    let local_name = format!("{}:", drive_letter);
    let local_name_w = to_pcwstr(&local_name);
    
    unsafe {
        let mut buffer: [u16; 1024] = [0; 1024];
        let mut len = buffer.len() as u32;
        let res = WNetGetConnectionW(
            PCWSTR(local_name_w.as_ptr()),
            PWSTR::from_raw(buffer.as_mut_ptr()),
            &mut len,
        );
        res == windows::Win32::Foundation::NO_ERROR
    }
}

pub fn unmap_drive(drive_letter: char, force: bool) -> Result<(), WinError> {
    let s = format!("{}:", drive_letter);
    let name_w = to_pcwstr(&s);
    unsafe {
        let res = WNetCancelConnection2W(PCWSTR(name_w.as_ptr()), CONNECT_UPDATE_PROFILE, force);
        if res.is_err() {
            return Err(WinError::OsError(format!("Failed to unmap drive {}:", drive_letter)));
        }
    }
    info!("Unmapped drive {}", drive_letter);
    Ok(())
}

pub fn get_mapped_drives() -> Result<Vec<(char, String)>, WinError> {
    let mut results = Vec::new();
    unsafe {
        let drives_mask = GetLogicalDrives();
        for i in 0..26 {
            if (drives_mask & (1 << i)) != 0 {
                let letter = (b'A' + i as u8) as char;
                let local_name = format!("{}:", letter);
                let local_name_w = to_pcwstr(&local_name);
                
                let mut buffer: [u16; 1024] = [0; 1024];
                let mut len = buffer.len() as u32;
                
                let res = WNetGetConnectionW(
                    PCWSTR(local_name_w.as_ptr()),
                    PWSTR::from_raw(buffer.as_mut_ptr()),
                    &mut len
                );

                if res == windows::Win32::Foundation::NO_ERROR {
                    let null_idx = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
                    let unc = std::ffi::OsString::from_wide(&buffer[..null_idx]);
                    if let Ok(unc_str) = unc.into_string() {
                        results.push((letter, unc_str));
                    }
                }
            }
        }
    }
    Ok(results)
}

/// Checks whether an SMB share host is reachable by attempting a TCP connection to port 445
/// This process is fast with approximately a two second timeout and requires no credentials or elevated privileges
pub fn check_reachable(unc_path: &str) -> bool {
    let cleaned = unc_path.trim_start_matches('\\');
    let host = match cleaned.split(['\\', '/']).next() {
        Some(h) if !h.is_empty() => h,
        _ => return false,
    };

    info!("Checking reachability of host '{}' (from {})", host, unc_path);

    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::Duration;

    let addr = format!("{}:445", host);
    match addr.to_socket_addrs() {
        Ok(mut addrs) => {
            if let Some(socket_addr) = addrs.next() {
                match TcpStream::connect_timeout(&socket_addr, Duration::from_millis(750)) {
                    Ok(_) => {
                        info!("Host '{}' is reachable on port 445", host);
                        true
                    }
                    Err(e) => {
                        info!("Host '{}' is NOT reachable: {}", host, e);
                        false
                    }
                }
            } else {
                warn!("Could not resolve host '{}'", host);
                false
            }
        }
        Err(e) => {
            warn!("DNS resolution failed for '{}': {}", host, e);
            false
        }
    }
}
