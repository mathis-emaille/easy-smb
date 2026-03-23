use std::collections::HashSet;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkContext {
    pub active_interfaces: Vec<NetworkInterface>,
    pub active_gateway_macs: HashSet<String>,
    pub connect_dns_suffixes: HashSet<String>,
    pub active_network_names: HashSet<String>,
    pub public_ip: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub name: String,
    pub description: String,
    pub interface_type: String,   // "WiFi", "Ethernet", "Other"
    pub ssid: Option<String>,
    pub dns_suffix: Option<String>,
    pub gateway_ip: Option<String>,
    pub subnet: Option<String>,   // CIDR notation e.g. "192.168.1.0/24"
    pub network_id: Option<String>,
    pub ip_address: Option<String>,
}
