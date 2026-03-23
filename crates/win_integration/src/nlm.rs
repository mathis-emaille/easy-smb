use crate::WinError;
use model::network_context::{NetworkContext, NetworkInterface};
use std::collections::HashSet;
use std::process::Command;
use std::time::Duration;
use tracing::{warn, debug};

pub struct NetworkMonitor;

impl NetworkMonitor {
    pub fn new() -> Self {
        Self
    }

    pub fn get_current_context(&self) -> Result<NetworkContext, WinError> {
        let mut context = NetworkContext {
            active_interfaces: vec![],
            active_gateway_macs: HashSet::new(),
            connect_dns_suffixes: HashSet::new(),
            active_network_names: HashSet::new(),
            public_ip: None,
        };

        if let Some(interfaces) = parse_ipconfig() {
            for iface in interfaces {
                if let Some(ref dns) = iface.dns_suffix {
                    if !dns.is_empty() {
                        context.connect_dns_suffixes.insert(dns.clone());
                    }
                }
                context.active_network_names.insert(iface.name.clone());
                context.active_interfaces.push(iface);
            }
        }

        if let Some(ssid) = get_wifi_ssid() {
            for iface in &mut context.active_interfaces {
                if iface.interface_type == "WiFi" {
                    iface.ssid = Some(ssid.clone());
                }
            }
        }

        context.public_ip = fetch_public_ip();

        debug!(
            "NetworkMonitor: {} interfaces, public_ip={:?}",
            context.active_interfaces.len(),
            context.public_ip
        );
        Ok(context)
    }
}

/// Runs a provided command with a specified timeout and returns none if the execution fails or exceeds the time limit
fn run_with_timeout(cmd: &str, args: &[&str], timeout: Duration) -> Option<String> {
    let mut child = Command::new(cmd)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .creation_flags(0x08000000) // CREATE_NO_WINDOW - suppress console flash
        .spawn()
        .ok()?;

    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    let output = child.wait_with_output().ok()?;
                    return Some(String::from_utf8_lossy(&output.stdout).to_string());
                } else {
                    return None;
                }
            }
            Ok(None) => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    warn!("Command '{}' timed out after {:?}", cmd, timeout);
                    return None;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => return None,
        }
    }
}

fn parse_ipconfig() -> Option<Vec<NetworkInterface>> {
    let stdout = run_with_timeout("ipconfig", &["/all"], Duration::from_secs(5))?;

    let mut interfaces = Vec::new();
    let mut current_name = String::new();
    let mut current_desc = String::new();
    let mut current_type = String::from("Other");
    let mut current_ip: Option<String> = None;
    let mut current_gateway: Option<String> = None;
    let mut current_dns_suffix: Option<String> = None;
    let mut current_subnet_mask: Option<String> = None;
    let mut in_adapter = false;

    for line in stdout.lines() {
        let trimmed = line.trim();

        if !line.starts_with(' ') && !line.starts_with('\t') && line.ends_with(':') && !trimmed.is_empty() {
            if in_adapter && current_ip.is_some() {
                let subnet = compute_cidr(&current_ip, &current_subnet_mask);
                interfaces.push(NetworkInterface {
                    name: current_name.clone(),
                    description: current_desc.clone(),
                    interface_type: current_type.clone(),
                    ssid: None,
                    dns_suffix: current_dns_suffix.clone(),
                    gateway_ip: current_gateway.clone(),
                    subnet,
                    network_id: None,
                    ip_address: current_ip.clone(),
                });
            }

            current_name = trimmed.trim_end_matches(':').to_string();
            let lower = current_name.to_lowercase();
            if lower.contains("wi-fi") || lower.contains("wifi") || lower.contains("wireless") || lower.contains("wlan") {
                current_type = "WiFi".to_string();
            } else if lower.contains("ethernet") || lower.contains("local area") {
                current_type = "Ethernet".to_string();
            } else {
                current_type = "Other".to_string();
            }

            current_desc = String::new();
            current_ip = None;
            current_gateway = None;
            current_dns_suffix = None;
            current_subnet_mask = None;
            in_adapter = true;
            continue;
        }

        if !in_adapter { continue; }

        if let Some((key, value)) = split_ipconfig_line(trimmed) {
            let key_lower = key.to_lowercase();

            if key_lower.contains("description") {
                current_desc = value.to_string();
                let desc_lower = value.to_lowercase();
                if desc_lower.contains("wi-fi") || desc_lower.contains("wireless") || desc_lower.contains("802.11") || desc_lower.contains("wlan") {
                    current_type = "WiFi".to_string();
                } else if desc_lower.contains("ethernet") || desc_lower.contains("gigabit") || desc_lower.contains("realtek") {
                    current_type = "Ethernet".to_string();
                }
            } else if key_lower.contains("ipv4 address") || (key_lower.contains("ip address") && !key_lower.contains("ipv6")) {
                let clean = value.replace("(Preferred)", "").replace("(Duplicate)", "").trim().to_string();
                if !clean.is_empty() {
                    current_ip = Some(clean);
                }
            } else if key_lower.contains("subnet mask") {
                current_subnet_mask = Some(value.to_string());
            } else if key_lower.contains("default gateway") {
                let gw = value.trim().to_string();
                if !gw.is_empty() && !gw.contains(':') {
                    current_gateway = Some(gw);
                }
            } else if key_lower.contains("dns suffix") && key_lower.contains("connection") {
                let dns = value.trim().to_string();
                if !dns.is_empty() {
                    current_dns_suffix = Some(dns);
                }
            }
        }
    }

    if in_adapter && current_ip.is_some() {
        let subnet = compute_cidr(&current_ip, &current_subnet_mask);
        interfaces.push(NetworkInterface {
            name: current_name,
            description: current_desc,
            interface_type: current_type,
            ssid: None,
            dns_suffix: current_dns_suffix,
            gateway_ip: current_gateway,
            subnet,
            network_id: None,
            ip_address: current_ip,
        });
    }

    let filtered: Vec<NetworkInterface> = interfaces
        .into_iter()
        .filter(|iface| iface.interface_type == "WiFi" || iface.interface_type == "Ethernet")
        .collect();

    Some(filtered)
}

fn split_ipconfig_line(line: &str) -> Option<(&str, &str)> {
    if let Some(colon_pos) = line.find(": ") {
        let key = line[..colon_pos].trim().trim_end_matches('.');
        let value = line[colon_pos + 2..].trim();
        Some((key.trim(), value))
    } else if line.ends_with(':') {
        let key = line.trim_end_matches(':').trim().trim_end_matches('.');
        Some((key.trim(), ""))
    } else {
        None
    }
}

fn mask_to_prefix(mask: &str) -> Option<u8> {
    let parts: Vec<u8> = mask.split('.').filter_map(|s| s.parse().ok()).collect();
    if parts.len() != 4 { return None; }
    let val: u32 = (parts[0] as u32) << 24 | (parts[1] as u32) << 16 | (parts[2] as u32) << 8 | (parts[3] as u32);
    Some(val.count_ones() as u8)
}

fn compute_cidr(ip: &Option<String>, mask: &Option<String>) -> Option<String> {
    let ip_str = ip.as_ref()?;
    let mask_str = mask.as_ref()?;
    let prefix = mask_to_prefix(mask_str)?;
    let parts: Vec<u8> = ip_str.split('.').filter_map(|s| s.parse().ok()).collect();
    if parts.len() != 4 { return None; }
    let ip_val: u32 = (parts[0] as u32) << 24 | (parts[1] as u32) << 16 | (parts[2] as u32) << 8 | (parts[3] as u32);
    let net_mask = if prefix == 0 { 0 } else { !0u32 << (32 - prefix) };
    let net = ip_val & net_mask;
    Some(format!(
        "{}.{}.{}.{}/{}",
        (net >> 24) & 0xFF, (net >> 16) & 0xFF, (net >> 8) & 0xFF, net & 0xFF, prefix
    ))
}

fn get_wifi_ssid() -> Option<String> {
    let stdout = run_with_timeout("netsh", &["wlan", "show", "interfaces"], Duration::from_secs(3))?;
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("SSID") && !trimmed.starts_with("BSSID") {
            if let Some((_key, value)) = trimmed.split_once(':') {
                let ssid = value.trim().to_string();
                if !ssid.is_empty() {
                    return Some(ssid);
                }
            }
        }
    }
    None
}

fn fetch_public_ip() -> Option<String> {
    if let Some(ip) = fetch_public_ip_dns() {
        return Some(ip);
    }
    fetch_public_ip_http()
}

fn fetch_public_ip_dns() -> Option<String> {
    let stdout = run_with_timeout(
        "nslookup",
        &["myip.opendns.com", "resolver1.opendns.com"],
        Duration::from_secs(3),
    )?;

    let mut last_address: Option<String> = None;
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Address:") || trimmed.starts_with("Address") {
            if let Some(addr) = trimmed.split(':').last() {
                let addr = addr.trim().to_string();
                if !addr.contains('#') && !addr.is_empty() {
                    last_address = Some(addr);
                }
            }
        }
    }
    last_address
}

fn fetch_public_ip_http() -> Option<String> {
    let stdout = run_with_timeout(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "(Invoke-WebRequest -Uri 'https://api.ipify.org' -TimeoutSec 2 -UseBasicParsing).Content",
        ],
        Duration::from_secs(4),
    )?;

    let ip = stdout.trim().to_string();
    if ip.is_empty() || ip.len() > 45 { None } else { Some(ip) }
}

/// Windows specific trait for adding creation flags to a Command
trait CommandExt {
    fn creation_flags(&mut self, flags: u32) -> &mut Self;
}

impl CommandExt for Command {
    fn creation_flags(&mut self, flags: u32) -> &mut Self {
        use std::os::windows::process::CommandExt as WinCommandExt;
        WinCommandExt::creation_flags(self, flags);
        self
    }
}
