// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub fn share_lines(addrs: &[(String, String)], ts_name: Option<&str>, suffix: &str) -> Vec<String> {
    let name = ts_name.filter(|n| !n.is_empty()).map(str::to_string).or_else(|| addrs.iter().find(|(_, w)| w == "Tailscale name").map(|(a, _)| a.clone()));
    let mut out: Vec<String> = addrs.iter().filter(|(_, w)| w == "local network").map(|(a, _)| format!("On this local network: {a}{suffix}")).collect();
    let ts: Vec<&String> = addrs.iter().filter(|(_, w)| w == "Tailscale").map(|(a, _)| a).collect();
    match (ts.is_empty(), &name) {
        (false, Some(n)) => out.extend(ts.iter().map(|a| format!("Over Tailscale: {a}{suffix} ({n})"))),
        (false, None) => out.extend(ts.iter().map(|a| format!("Over Tailscale: {a}{suffix}"))),
        (true, Some(n)) => out.push(format!("Over Tailscale: {n}{suffix}")),
        (true, None) => {}
    }
    let others: Vec<(&String, bool)> = addrs.iter().filter(|(_, w)| w != "local network" && w != "Tailscale" && w != "Tailscale name").map(|(a, w)| (a, is_virtual(other_iface(w)))).collect();
    out.extend(others.iter().filter(|(_, v)| !v).map(|(a, _)| format!("Another network: {a}{suffix}")));
    if out.is_empty() {
        out.extend(others.iter().map(|(a, _)| format!("{VIRTUAL_WORDS}: {a}{suffix}")));
    }
    out
}

pub const VIRTUAL_WORDS: &str = "VPN or virtual adapter (other players most likely cannot reach this)";

fn other_iface(what: &str) -> &str {
    what.strip_prefix("other (").and_then(|w| w.strip_suffix(')')).unwrap_or("")
}

pub fn is_virtual(ifname: &str) -> bool {
    let n = ifname.trim().to_ascii_lowercase();
    if n.is_empty() || n.starts_with("tailscale") {
        return false;
    }
    n == "lo" || n.starts_with("lo:") || n.starts_with("loopback")
        || ["proton", "wg", "tun", "tap", "utun", "ppp", "docker", "br-", "veth", "virbr", "vmnet", "vboxnet", "virtual-", "vethernet", "nordlynx", "zt", "ipsec", "gpd", "cscotun"].iter().any(|p| n.starts_with(p))
}

pub fn is_virtual_adapter(description: &str) -> bool {
    let d = description.to_ascii_lowercase();
    if d.contains("tailscale") {
        return false;
    }
    ["vpn", "tap-", "tap ", "hyper-v", "virtualbox", "vmware", "wireguard", "wintun", "tunnel", "virtual ethernet", "virtual adapter"].iter().any(|w| d.contains(w)) || d.starts_with("tap")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddrKind {
    LocalNetwork,
    Tailscale,
    ThisComputer,
    Name,
    Other,
}

pub fn addr_kind(addr: &str) -> AddrKind {
    let a = addr.trim();
    let host = match a.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !h.contains(':') => h,
        _ => a,
    };
    let host = host.trim_matches(|c| c == '[' || c == ']').to_ascii_lowercase();
    if host == "localhost" {
        return AddrKind::ThisComputer;
    }
    if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
        let o = ip.octets();
        return if o[0] == 127 {
            AddrKind::ThisComputer
        } else if o[0] == 100 && (64..128).contains(&o[1]) {
            AddrKind::Tailscale
        } else if ip.is_private() || ip.is_link_local() {
            AddrKind::LocalNetwork
        } else {
            AddrKind::Other
        };
    }
    if host.ends_with(".ts.net") {
        return AddrKind::Tailscale;
    }
    if !host.is_empty() && !host.contains('.') && host.parse::<std::net::Ipv6Addr>().is_err() {
        return AddrKind::Name;
    }
    if host.ends_with(".local") || host.ends_with(".lan") || host.ends_with(".home") {
        return AddrKind::LocalNetwork;
    }
    AddrKind::Other
}


