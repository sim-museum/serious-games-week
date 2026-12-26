// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_long, c_uint, c_void, CString};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Device,
    Off,
    Record,
}

#[derive(Clone, Debug)]
pub struct Clip {
    pub channels: u32,
    pub rate: u32,
    pub samples: Vec<i16>,
}

pub fn parse_wav(b: &[u8]) -> Option<Clip> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let u16_at = |o: usize| u16::from_le_bytes([b[o], b[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let (mut pos, mut fmt, mut data) = (12usize, None, None);
    while pos + 8 <= b.len() {
        let id = &b[pos..pos + 4];
        let len = u32_at(pos + 4) as usize;
        let body = pos + 8;
        let end = (body + len).min(b.len());
        if id == b"fmt " && end - body >= 16 {
            fmt = Some((u16_at(body), u16_at(body + 2) as u32, u32_at(body + 4), u16_at(body + 14)));
        } else if id == b"data" {
            data = Some((body, end));
        }
        pos = body + len + (len & 1);
    }
    let ((tag, channels, rate, bits), (s, e)) = (fmt?, data?);
    if tag != 1 || bits != 16 || channels == 0 || channels > 2 {
        return None;
    }
    let samples = b[s..e].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
    Some(Clip { channels, rate, samples })
}

struct Alsa {
    lib: libloading::Library,
}

impl Alsa {
    fn open() -> Option<Alsa> {
        let lib = unsafe { libloading::Library::new("libasound.so.2") }.ok()?;
        Some(Alsa { lib })
    }

    fn play(&self, clip: &Clip, volume: f32, stop: &AtomicBool) -> bool {
        type Open = unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int;
        type Params = unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int;
        type Writei = unsafe extern "C" fn(*mut c_void, *const c_void, std::ffi::c_ulong) -> c_long;
        type Recover = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int;
        type Simple = unsafe extern "C" fn(*mut c_void) -> c_int;
        unsafe {
            let (Ok(open), Ok(params), Ok(writei), Ok(recover), Ok(drain), Ok(drop_), Ok(close)) = (
                self.lib.get::<Open>(b"snd_pcm_open\0"),
                self.lib.get::<Params>(b"snd_pcm_set_params\0"),
                self.lib.get::<Writei>(b"snd_pcm_writei\0"),
                self.lib.get::<Recover>(b"snd_pcm_recover\0"),
                self.lib.get::<Simple>(b"snd_pcm_drain\0"),
                self.lib.get::<Simple>(b"snd_pcm_drop\0"),
                self.lib.get::<Simple>(b"snd_pcm_close\0"),
            ) else {
                return false;
            };
            let name = CString::new("default").unwrap();
            let mut pcm: *mut c_void = std::ptr::null_mut();
            if open(&mut pcm, name.as_ptr(), 0, 0) < 0 || pcm.is_null() {
                return false;
            }
            if params(pcm, 2, 3, clip.channels, clip.rate, 1, 100_000) < 0 {
                close(pcm);
                return false;
            }
            let vol = volume.clamp(0.0, 1.0);
            let buf: Vec<i16> = clip.samples.iter().map(|&s| (s as f32 * vol) as i16).collect();
            let ch = clip.channels as usize;
            let mut at = 0usize;
            while at < buf.len() && !stop.load(Ordering::Relaxed) {
                let frames = ((buf.len() - at) / ch).min(2048);
                if frames == 0 {
                    break;
                }
                let n = writei(pcm, buf[at..].as_ptr() as *const c_void, frames as std::ffi::c_ulong);
                if n < 0 {
                    if recover(pcm, n as c_int, 1) < 0 {
                        break;
                    }
                    continue;
                }
                at += n as usize * ch;
            }
            if stop.load(Ordering::Relaxed) {
                drop_(pcm);
            } else {
                drain(pcm);
            }
            close(pcm);
        }
        true
    }
}

struct Shared {
    mode: Mode,
    log: Mutex<Vec<String>>,
    clips: Mutex<HashMap<&'static str, Option<Arc<Clip>>>>,
    running: Mutex<HashMap<&'static str, Arc<AtomicBool>>>,
    alsa: Mutex<Option<Option<Arc<Alsa>>>>,
}

#[derive(Clone)]
pub struct Audio {
    s: Arc<Shared>,
}

impl Audio {
    pub fn new(mode: Mode) -> Audio {
        Audio { s: Arc::new(Shared { mode, log: Mutex::new(vec![]), clips: Mutex::new(HashMap::new()), running: Mutex::new(HashMap::new()), alsa: Mutex::new(None) }) }
    }

    pub fn from_env() -> Audio {
        let m = match std::env::var("SGW_SOUND").ok().as_deref() {
            Some("0") | Some("off") => Mode::Off,
            Some("record") => Mode::Record,
            _ => Mode::Device,
        };
        Audio::new(m)
    }

    pub fn mode(&self) -> Mode {
        self.s.mode
    }

    pub fn log(&self) -> Vec<String> {
        self.s.log.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn clear_log(&self) {
        self.s.log.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    pub fn play(&self, name: &'static str, wav: &'static [u8], volume: f32) {
        match self.s.mode {
            Mode::Off => return,
            Mode::Record => {
                self.s.log.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{name}@{volume}"));
                return;
            }
            Mode::Device => {}
        }
        let s = self.s.clone();
        let stop = Arc::new(AtomicBool::new(false));
        if let Some(old) = s.running.lock().unwrap_or_else(|e| e.into_inner()).insert(name, stop.clone()) {
            old.store(true, Ordering::Relaxed);
        }
        std::thread::spawn(move || {
            let clip = {
                let mut m = s.clips.lock().unwrap_or_else(|e| e.into_inner());
                m.entry(name).or_insert_with(|| parse_wav(wav).map(Arc::new)).clone()
            };
            let alsa = {
                let mut a = s.alsa.lock().unwrap_or_else(|e| e.into_inner());
                a.get_or_insert_with(|| Alsa::open().map(Arc::new)).clone()
            };
            if let (Some(clip), Some(alsa)) = (clip, alsa) {
                alsa.play(&clip, volume, &stop);
            }
        });
    }

    pub fn stop(&self, name: &'static str) {
        match self.s.mode {
            Mode::Off => {}
            Mode::Record => self.s.log.lock().unwrap_or_else(|e| e.into_inner()).push(format!("stop:{name}")),
            Mode::Device => {
                if let Some(f) = self.s.running.lock().unwrap_or_else(|e| e.into_inner()).get(name) {
                    f.store(true, Ordering::Relaxed);
                }
            }
        }
    }
}

pub struct Stream {
    mode: Mode,
    channels: u32,
    pcm: *mut c_void,
    alsa: Option<Alsa>,
    log: Vec<String>,
    pub frames: u64,
}

unsafe impl Send for Stream {}

impl Stream {
    pub fn open(mode: Mode, rate: u32, channels: u32, latency_us: u32) -> Stream {
        let mut s = Stream { mode, channels, pcm: std::ptr::null_mut(), alsa: None, log: vec![], frames: 0 };
        if mode != Mode::Device { return s; }
        let Some(alsa) = Alsa::open() else { return s };
        type Open = unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int;
        type Params = unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int;
        type Simple = unsafe extern "C" fn(*mut c_void) -> c_int;
        unsafe {
            let (Ok(open), Ok(params), Ok(close)) = (alsa.lib.get::<Open>(b"snd_pcm_open\0"), alsa.lib.get::<Params>(b"snd_pcm_set_params\0"), alsa.lib.get::<Simple>(b"snd_pcm_close\0")) else { return s };
            let dev = std::env::var("SGW_AUDIO_DEV").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| "default".into());
            let name = CString::new(dev).unwrap_or_else(|_| CString::new("default").unwrap());
            let mut pcm: *mut c_void = std::ptr::null_mut();
            if open(&mut pcm, name.as_ptr(), 0, 0) < 0 || pcm.is_null() { return s; }
            if params(pcm, 14, 3, channels, rate, 1, latency_us) < 0 { close(pcm); return s; }
            s.pcm = pcm;
        }
        s.alsa = Some(alsa);
        s
    }

    pub fn is_live(&self) -> bool { !self.pcm.is_null() }

    pub fn log(&self) -> &[String] { &self.log }

    pub fn write(&mut self, interleaved: &[f32]) -> bool {
        let ch = self.channels as usize;
        let frames = interleaved.len() / ch.max(1);
        match self.mode {
            Mode::Off => return false,
            Mode::Record => {
                let mut h = 0xcbf29ce484222325u64;
                for x in interleaved { for b in x.to_bits().to_le_bytes() { h = (h ^ b as u64).wrapping_mul(0x00000100000001b3); } }
                self.log.push(format!("stream:{frames}:{h:x}"));
                self.frames += frames as u64;
                return true;
            }
            Mode::Device => {}
        }
        let Some(alsa) = &self.alsa else { return false };
        if self.pcm.is_null() { return false; }
        type Writei = unsafe extern "C" fn(*mut c_void, *const c_void, std::ffi::c_ulong) -> c_long;
        type Recover = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int;
        unsafe {
            let (Ok(writei), Ok(recover)) = (alsa.lib.get::<Writei>(b"snd_pcm_writei\0"), alsa.lib.get::<Recover>(b"snd_pcm_recover\0")) else { return false };
            let mut at = 0usize;
            while at < frames {
                let n = writei(self.pcm, interleaved[at * ch..].as_ptr() as *const c_void, (frames - at) as std::ffi::c_ulong);
                if n < 0 {
                    if recover(self.pcm, n as c_int, 1) < 0 { return false; }
                    continue;
                }
                at += n as usize;
            }
        }
        self.frames += frames as u64;
        true
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        if let (Some(alsa), false) = (&self.alsa, self.pcm.is_null()) {
            type Simple = unsafe extern "C" fn(*mut c_void) -> c_int;
            unsafe {
                if let (Ok(drop_), Ok(close)) = (alsa.lib.get::<Simple>(b"snd_pcm_drop\0"), alsa.lib.get::<Simple>(b"snd_pcm_close\0")) { drop_(self.pcm); close(self.pcm); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(channels: u16, rate: u32, samples: &[i16]) -> Vec<u8> {
        let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mut b = b"RIFF".to_vec();
        b.extend((36 + data.len() as u32).to_le_bytes());
        b.extend(b"WAVEfmt ");
        b.extend(16u32.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(channels.to_le_bytes());
        b.extend(rate.to_le_bytes());
        b.extend((rate * channels as u32 * 2).to_le_bytes());
        b.extend((channels * 2).to_le_bytes());
        b.extend(16u16.to_le_bytes());
        b.extend(b"data");
        b.extend((data.len() as u32).to_le_bytes());
        b.extend(data);
        b
    }

    #[test]
    fn wav_round_trip_and_rejects() {
        let c = parse_wav(&wav(2, 44100, &[1, -2, 3, -4])).unwrap();
        assert_eq!((c.channels, c.rate, c.samples.clone()), (2, 44100, vec![1, -2, 3, -4]));
        assert!(parse_wav(b"nope").is_none());
        let mut bad = wav(2, 44100, &[1, 2]);
        bad[34] = 8;
        assert!(parse_wav(&bad).is_none());
    }

    #[test]
    fn stream_record_and_off_never_touch_a_device() {
        let mut r = Stream::open(Mode::Record, 44100, 2, 100_000);
        assert!(!r.is_live());
        assert!(r.write(&[0.0, 0.5, -0.5, 1.0]));
        assert_eq!(r.frames, 2);
        assert!(r.log()[0].starts_with("stream:2:"));
        let mut o = Stream::open(Mode::Off, 44100, 2, 100_000);
        assert!(!o.write(&[0.0, 0.0]));
    }

    #[test]
    fn record_and_off_modes_never_touch_a_device() {
        let a = Audio::new(Mode::Record);
        a.play("x.wav", b"", 0.5);
        a.stop("x.wav");
        assert_eq!(a.log(), vec!["x.wav@0.5".to_string(), "stop:x.wav".to_string()]);
        let o = Audio::new(Mode::Off);
        o.play("x.wav", b"", 1.0);
        assert!(o.log().is_empty());
    }
}
