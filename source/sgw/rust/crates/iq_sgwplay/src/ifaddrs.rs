// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub fn ip_addr_lines() -> String {
    let mut out = String::new();
    unsafe {
        let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut head) != 0 {
            return out;
        }
        let mut n = 0;
        let mut p = head;
        while !p.is_null() {
            let a = &*p;
            p = a.ifa_next;
            if a.ifa_addr.is_null() || (*a.ifa_addr).sa_family as i32 != libc::AF_INET || a.ifa_flags & libc::IFF_UP as u32 == 0 {
                continue;
            }
            let v4 = |s: *const libc::sockaddr| -> Option<std::net::Ipv4Addr> {
                if s.is_null() || (*s).sa_family as i32 != libc::AF_INET {
                    return None;
                }
                let sin = &*(s as *const libc::sockaddr_in);
                Some(std::net::Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr)))
            };
            let Some(addr) = v4(a.ifa_addr) else { continue };
            let prefix = v4(a.ifa_netmask).map(|m| u32::from(m).count_ones()).unwrap_or(32);
            let name = std::ffi::CStr::from_ptr(a.ifa_name).to_string_lossy().into_owned();
            let name = if a.ifa_flags & libc::IFF_LOOPBACK as u32 != 0 { "lo".to_string() } else { name };
            n += 1;
            let brd = if a.ifa_flags & libc::IFF_BROADCAST as u32 != 0 { v4(a.ifa_dstaddr).map(|b| format!(" brd {b}")).unwrap_or_default() } else { String::new() };
            out.push_str(&format!("{n}: {name}    inet {addr}/{prefix}{brd} scope global {name}\n"));
        }
        libc::freeifaddrs(head);
    }
    out
}
