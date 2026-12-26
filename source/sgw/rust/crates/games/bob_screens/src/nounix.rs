// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

pub struct UnixListener {
    l: TcpListener,
}

pub struct UnixStream {
    s: TcpStream,
}

impl UnixListener {
    pub fn bind(path: &Path) -> io::Result<UnixListener> {
        let l = TcpListener::bind(("127.0.0.1", 0))?;
        let addr = l.local_addr()?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, format!("{addr}\n"))?;
        std::fs::rename(&tmp, path)?;
        Ok(UnixListener { l })
    }
    pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
        self.l.set_nonblocking(on)
    }
    pub fn accept(&self) -> io::Result<(UnixStream, SocketAddr)> {
        let (s, a) = self.l.accept()?;
        s.set_nonblocking(false)?;
        let _ = s.set_nodelay(true);
        Ok((UnixStream { s }, a))
    }
}

pub fn address_in(path: &Path) -> io::Result<SocketAddr> {
    let t = std::fs::read_to_string(path)?;
    t.trim().parse().map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{}: {e}", path.display())))
}

impl UnixStream {
    pub fn connect(path: &Path) -> io::Result<UnixStream> {
        let s = TcpStream::connect(address_in(path)?)?;
        let _ = s.set_nodelay(true);
        Ok(UnixStream { s })
    }
    pub fn try_clone(&self) -> io::Result<UnixStream> {
        Ok(UnixStream { s: self.s.try_clone()? })
    }
    pub fn set_read_timeout(&self, d: Option<Duration>) -> io::Result<()> {
        self.s.set_read_timeout(d)
    }
}

impl io::Read for UnixStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.s.read(buf)
    }
}

impl io::Write for UnixStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.s.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.s.flush()
    }
}
