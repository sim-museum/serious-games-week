// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::net::{Ipv4Addr, UdpSocket};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH,
};
use windows_sys::Win32::Networking::WinSock::{
    AF_INET, INVALID_SOCKET, IPPROTO_UDP, SO_REUSEADDR, SOCK_DGRAM, SOCKADDR, SOCKADDR_IN, SOL_SOCKET, bind, closesocket,
    setsockopt, socket,
};

pub fn shared_bind(port: u16) -> std::io::Result<UdpSocket> {
    use std::os::windows::io::FromRawSocket;
    drop(UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)));
    unsafe {
        let s = socket(AF_INET as i32, SOCK_DGRAM, IPPROTO_UDP);
        if s == INVALID_SOCKET {
            return Err(std::io::Error::last_os_error());
        }
        let one: i32 = 1;
        if setsockopt(s, SOL_SOCKET, SO_REUSEADDR, &one as *const i32 as *const u8, 4) != 0 {
            let e = std::io::Error::last_os_error();
            closesocket(s);
            return Err(e);
        }
        let mut addr: SOCKADDR_IN = std::mem::zeroed();
        addr.sin_family = AF_INET;
        addr.sin_port = port.to_be();
        addr.sin_addr.S_un.S_addr = 0;
        if bind(s, &addr as *const SOCKADDR_IN as *const SOCKADDR, std::mem::size_of::<SOCKADDR_IN>() as i32) != 0 {
            let e = std::io::Error::last_os_error();
            closesocket(s);
            return Err(e);
        }
        Ok(UdpSocket::from_raw_socket(s as u64))
    }
}

pub fn local_ipv4() -> Vec<(Ipv4Addr, u8)> {
    local_ipv4_named().into_iter().map(|(_, ip, p)| (ip, p)).collect()
}

pub fn local_ipv4_named() -> Vec<(String, Ipv4Addr, u8)> {
    const LOOPBACK: u32 = 24;
    const UP: i32 = 1;
    let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut size: u32 = 16 * 1024;
    let mut buf: Vec<u64> = Vec::new();
    for _ in 0..4 {
        buf = vec![0u64; (size as usize).div_ceil(8)];
        let r = unsafe { GetAdaptersAddresses(AF_INET as u32, flags, std::ptr::null(), buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH, &mut size) };
        match r {
            0 => break,
            111 => continue,
            _ => return vec![],
        }
    }
    let mut out = vec![];
    let mut a = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
    unsafe {
        while !a.is_null() {
            let ad = &*a;
            if ad.IfType != LOOPBACK && ad.OperStatus == UP {
                let name = if ad.FriendlyName.is_null() {
                    String::new()
                } else {
                    let mut n = 0;
                    while *ad.FriendlyName.add(n) != 0 {
                        n += 1;
                    }
                    String::from_utf16_lossy(std::slice::from_raw_parts(ad.FriendlyName, n))
                };
                let desc = if ad.Description.is_null() {
                    String::new()
                } else {
                    let mut n = 0;
                    while *ad.Description.add(n) != 0 {
                        n += 1;
                    }
                    String::from_utf16_lossy(std::slice::from_raw_parts(ad.Description, n))
                };
                let name = if iq_lobby::addr::is_virtual_adapter(&desc) || iq_lobby::addr::is_virtual_adapter(&name) { format!("virtual-{name}") } else { name };
                let mut u = ad.FirstUnicastAddress;
                while !u.is_null() {
                    let ua = &*u;
                    let sa = ua.Address.lpSockaddr;
                    if !sa.is_null() && (*sa).sa_family == AF_INET {
                        let sin = &*(sa as *const SOCKADDR_IN);
                        let ip = Ipv4Addr::from(u32::from_be(sin.sin_addr.S_un.S_addr));
                        out.push((name.clone(), ip, ua.OnLinkPrefixLength));
                    }
                    u = ua.Next;
                }
            }
            a = ad.Next;
        }
    }
    out
}

pub fn ip_addr_lines() -> String {
    local_ipv4_named()
        .into_iter()
        .enumerate()
        .map(|(i, (name, ip, p))| format!("{}: {} inet {ip}/{p}\n", i + 2, name.to_lowercase().replace(char::is_whitespace, "-")))
        .collect()
}

pub fn broadcast_of(ip: Ipv4Addr, prefix: u8) -> Option<Ipv4Addr> {
    if prefix == 0 || prefix >= 31 || ip.is_link_local() || ip.is_loopback() {
        return None;
    }
    let mask = u32::MAX << (32 - prefix as u32);
    Some(Ipv4Addr::from(u32::from(ip) | !mask))
}

pub fn local_broadcasts() -> Vec<String> {
    let mut v: Vec<String> = local_ipv4().into_iter().filter_map(|(ip, p)| broadcast_of(ip, p)).map(|b| b.to_string()).collect();
    v.dedup();
    v
}
