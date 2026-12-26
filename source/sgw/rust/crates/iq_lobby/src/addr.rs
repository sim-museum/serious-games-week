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


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shared_lines_are_labelled() {
        let a = vec![("my-desk".to_string(), "Tailscale name".to_string()), ("100.101.102.103".into(), "Tailscale".into()), ("192.168.1.14".into(), "local network".into())];
        assert_eq!(share_lines(&a, None, ""), ["On this local network: 192.168.1.14", "Over Tailscale: 100.101.102.103 (my-desk)"]);
        assert_eq!(share_lines(&a[..1], None, ":5"), ["Over Tailscale: my-desk:5"]);
    }

    #[test]
    fn a_vpn_or_virtual_adapter_is_not_shared() {
        let o = |a: &str, w: &str| (a.to_string(), w.to_string());
        let a = vec![o("d", "Tailscale name"), o("100.101.102.103", "Tailscale"), o("192.168.1.14", "local network"), o("10.2.0.2", "other (proton0)")];
        let l = share_lines(&a, None, ":47700");
        assert_eq!(l, ["On this local network: 192.168.1.14:47700", "Over Tailscale: 100.101.102.103:47700 (d)"]);
        for v in ["wg0", "tun0", "tap1", "utun4", "ppp0", "docker0", "br-9f1e", "veth12ab", "virbr0", "vmnet8", "vboxnet0", "lo", "virtual-ethernet-2", "vethernet-(wsl)"] {
            assert!(share_lines(&[o("192.168.1.5", "local network"), o("10.9.0.1", &format!("other ({v})"))], None, "") == ["On this local network: 192.168.1.5"], "{v}");
            assert!(is_virtual(v), "{v}");
        }
        assert_eq!(share_lines(&[o("192.168.1.5", "local network"), o("81.2.3.4", "other (eth1)")], None, ""), ["On this local network: 192.168.1.5", "Another network: 81.2.3.4"]);
        let only = share_lines(&[o("10.2.0.2", "other (proton0)")], None, ":47700");
        assert_eq!(only, [format!("{VIRTUAL_WORDS}: 10.2.0.2:47700")]);
        assert!(!only[0].contains("proton"));
        for n in ["eth0", "eno1", "wlan0", "wlp3s0", "en0", "tailscale0", "wi-fi", "ethernet"] {
            assert!(!is_virtual(n), "{n}");
        }
    }

    #[test]
    fn windows_adapters_are_told_by_their_description() {
        for d in ["TAP-Windows Adapter V9", "Hyper-V Virtual Ethernet Adapter", "VirtualBox Host-Only Ethernet Adapter", "VMware Virtual Ethernet Adapter for VMnet8", "WireGuard Tunnel", "Some VPN Adapter", "Wintun Userspace Tunnel"] {
            assert!(is_virtual_adapter(d), "{d}");
        }
        for d in ["Intel(R) Ethernet Connection I219-V", "Realtek PCIe GbE Family Controller", "Intel(R) Wi-Fi 6 AX201 160MHz", "Tailscale Tunnel"] {
            assert!(!is_virtual_adapter(d), "{d}");
        }
    }

    #[test]
    fn the_kind_of_a_typed_address() {
        for (a, k) in [("192.168.1.14", AddrKind::LocalNetwork), ("10.0.0.5:47070", AddrKind::LocalNetwork), ("172.20.1.1", AddrKind::LocalNetwork), ("172.32.1.1", AddrKind::Other), ("169.254.3.4", AddrKind::LocalNetwork),
            ("100.88.10.20", AddrKind::Tailscale), ("100.128.0.1", AddrKind::Other), ("my-desk.tail1234.ts.net", AddrKind::Tailscale), ("my-desk", AddrKind::Name), ("127.0.0.3:5000", AddrKind::ThisComputer), ("localhost", AddrKind::ThisComputer), ("8.8.8.8", AddrKind::Other), ("example.org", AddrKind::Other)] {
            assert_eq!(addr_kind(a), k, "{a}");
        }
    }
}
