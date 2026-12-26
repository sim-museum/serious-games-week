// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::fs;
use std::path::{Path, PathBuf};

use crate::week::{FbPlace, FbRow, FileBrowserData, Menu};
use iq_common::files::{Event, FileBrowser, Mode, Outcome};
use slint::ComponentHandle;
use std::cell::RefCell;
use std::rc::Rc;

pub const VENDOR: &str = "131d";
pub const RULE_NAME: &str = "99-sgw-headtracker.rules";

pub const HELP: &str = "Allow USB access asks for your password once, so this program may talk to the head tracker. If it is still not found, unplug the head tracker and plug it in again.\n\nGet the firmware: the head tracker needs firmware from its maker, which is not part of this program. Choose the maker's installer file, or the maker's program file in the folder it was installed to (for example on a Windows partition), and the firmware is taken out of it for you. Firmware files you already have (*.fw or *.fw.gz) can be chosen too.";

pub fn model(product: &str) -> Option<(&'static str, Option<&'static str>)> {
    iq_sgwplay::headtracker::ir_model(product)
}

#[derive(Clone, Debug)]
pub struct Paths {
    pub sys_root: PathBuf,
    pub rules_dir: PathBuf,
    pub home: PathBuf,
    pub bundle: Option<PathBuf>,
}

impl Paths {
    pub fn from_env() -> Paths {
        let env = iq_sgwplay::headtracker::Env::from_env();
        let var = |k: &str, d: &str| PathBuf::from(std::env::var_os(k).filter(|v| !v.is_empty()).unwrap_or_else(|| d.into()));
        Paths { sys_root: var("SGW_SYS_ROOT", "/sys"), rules_dir: var("SGW_UDEV_RULES_DIR", "/etc/udev/rules.d"), home: env.home.clone(), bundle: env.bundle }
    }
    pub fn firmware_dir(&self) -> PathBuf {
        self.home.join(".config/linuxtrack/tir_firmware")
    }
    fn bundled_rule(&self) -> Option<PathBuf> {
        self.bundle.as_ref().map(|b| b.join("share/udev").join(RULE_NAME)).filter(|p| p.is_file())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub plugged: bool,
    pub access: bool,
    pub firmware: bool,
    pub product: Option<String>,
}

impl Status {
    pub fn unsupported(&self) -> bool {
        self.plugged && self.product.as_deref().is_some_and(|p| model(p).is_none())
    }
}

pub fn status(p: &Paths) -> Status {
    let mut devs: Vec<PathBuf> = fs::read_dir(p.sys_root.join("bus/usb/devices"))
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|d| fs::read_to_string(d.join("idVendor")).is_ok_and(|v| v.trim().eq_ignore_ascii_case(VENDOR))).collect())
        .unwrap_or_default();
    devs.sort();
    let plugged = !devs.is_empty();
    let products: Vec<String> = devs.iter().filter_map(|d| fs::read_to_string(d.join("idProduct")).ok()).map(|v| v.trim().to_ascii_lowercase()).collect();
    let product = products.iter().find(|p| model(p).is_some()).or(products.first()).cloned();
    let access = p.rules_dir.join(RULE_NAME).is_file() || p.rules_dir.join("99-TIR.rules").is_file();
    let firmware = match product.as_deref().and_then(model) {
        Some((_, None)) => true,
        Some((_, Some(f))) => p.firmware_dir().join(f).is_file(),
        None => fs::read_dir(p.firmware_dir()).map(|rd| rd.flatten().any(|e| e.file_name().to_string_lossy().ends_with(".fw.gz"))).unwrap_or(false),
    };
    Status { plugged, access, firmware, product }
}

fn yes(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

pub fn lines(s: &Status) -> [String; 3] {
    let known = s.product.as_deref().and_then(model);
    let plugged = match (s.plugged, known, &s.product) {
        (false, ..) => "no".to_string(),
        (true, Some((name, _)), _) => format!("yes ({name})"),
        (true, None, Some(p)) => format!("yes, but this model (USB id {VENDOR}:{p}) is not supported"),
        (true, None, None) => "yes".to_string(),
    };
    let firmware = match known {
        Some((_, None)) if s.plugged => "not needed for this model".to_string(),
        _ => yes(s.firmware).to_string(),
    };
    [format!("Head tracker plugged in: {plugged}"), format!("USB access allowed: {}", yes(s.access)), format!("Firmware present: {firmware}")]
}

pub fn summary(s: &Status) -> String {
    if s.unsupported() {
        return format!(
            "This head tracker model (USB id {VENDOR}:{}) is not supported, so it cannot be used here.",
            s.product.as_deref().unwrap_or("")
        );
    }
    let mut miss = vec![];
    if !s.plugged {
        miss.push("no head tracker found (plug it in)");
    }
    if !s.access {
        miss.push("USB access (press Allow USB access)");
    }
    if !s.firmware {
        miss.push("the firmware (press Get the firmware)");
    }
    if miss.is_empty() { "Ready: the head tracker can be used.".into() } else { format!("Missing: {}.", miss.join("; ")) }
}

pub fn allow_access(p: &Paths) -> String {
    let Some(rule) = p.bundled_rule() else { return "No head tracker comes with this program, so there is nothing to allow.".into() };
    let rule = rule.display().to_string();
    if rule.contains('\'') {
        return "The program's folder name has a quote in it; cannot continue.".into();
    }
    let script = format!(
        "install -m 644 '{rule}' /etc/udev/rules.d/{RULE_NAME} && udevadm control --reload && udevadm trigger"
    );
    let prog = std::env::var("SGW_PKEXEC").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "pkexec".into());
    match std::process::Command::new(&prog).args(["sh", "-c", &script]).status() {
        Ok(st) if st.success() => "USB access allowed. Now unplug the head tracker and plug it in again.".into(),
        Ok(st) => format!("USB access was not allowed (the password step ended with {}).", st.code().map_or("a signal".to_string(), |c| format!("code {c}"))),
        Err(e) => format!("Could not ask for permission ({prog}: {e})."),
    }
}

pub fn import_firmware(p: &Paths, from: &Path) -> String {
    let files: Vec<PathBuf> = fs::read_dir(from)
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|f| f.is_file() && f.file_name().is_some_and(|n| n.to_string_lossy().ends_with(".fw") || n.to_string_lossy().ends_with(".fw.gz"))).collect())
        .unwrap_or_default();
    if files.is_empty() {
        return format!("No firmware files (*.fw or *.fw.gz) in {}.", from.display());
    }
    let dest = p.firmware_dir();
    if let Err(e) = make_private_dir(&dest) {
        return format!("Cannot create {}: {e}", dest.display());
    }
    let mut n = 0;
    for f in &files {
        let to = dest.join(f.file_name().unwrap());
        match fs::copy(f, &to) {
            Ok(_) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(&to, fs::Permissions::from_mode(0o600));
                }
                n += 1;
            }
            Err(e) => return format!("Cannot copy {}: {e}", f.display()),
        }
    }
    format!("Copied {n} firmware file{}.", if n == 1 { "" } else { "s" })
}

fn make_private_dir(d: &Path) -> std::io::Result<()> {
    if let Some(parent) = d.parent() {
        fs::create_dir_all(parent)?;
    }
    #[cfg(not(unix))]
    return fs::create_dir_all(d);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        if !d.exists() {
            fs::DirBuilder::new().mode(0o700).create(d)?;
        }
        fs::set_permissions(d, fs::Permissions::from_mode(0o700))
    }
}

pub fn get_firmware(p: &Paths, chosen: &Path) -> String {
    let name = chosen.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if chosen.is_file() && (name.ends_with(".fw") || name.ends_with(".fw.gz")) {
        let dir = chosen.parent().map(Path::to_path_buf).unwrap_or_default();
        return import_firmware(p, &dir);
    }
    let r = crate::ht_firmware::extract(chosen, &p.firmware_dir(), &crate::ht_firmware::TARGETS);
    crate::ht_firmware::message(&r, chosen)
}

pub fn redetect(m: &Menu) {
    if m.get_gs_open() && m.get_gs_tab() == HT_TAB {
        push_status(m, &Paths::from_env());
    }
}

pub const HT_TAB: i32 = 1;

fn push_status(m: &Menu, p: &Paths) {
    let s = status(p);
    m.set_ht_summary(summary(&s).into());
    let [a, b, c] = lines(&s);
    m.set_ht_plugged(a.into());
    m.set_ht_access(b.into());
    m.set_ht_firmware(c.into());
}

pub fn wire(menu: &Menu) {
    let fb: Rc<RefCell<Option<FileBrowser>>> = Rc::new(RefCell::new(None));
    menu.set_ht_help(HELP.into());
    let mw = menu.as_weak();
    menu.on_ht_opened(move || {
        if let Some(m) = mw.upgrade() {
            let p = Paths::from_env();
            push_status(&m, &p);
            m.set_ht_note("".into());
        }
    });
    let mw = menu.as_weak();
    menu.on_ht_allow(move || {
        if let Some(m) = mw.upgrade() {
            let p = Paths::from_env();
            m.set_ht_note("Waiting for the password box...".into());
            let note = allow_access(&p);
            m.set_ht_note(note.into());
            push_status(&m, &p);
            for ms in [1500, 4000] {
                let mw = m.as_weak();
                slint::Timer::single_shot(std::time::Duration::from_millis(ms), move || {
                    if let Some(m) = mw.upgrade() {
                        redetect(&m);
                    }
                });
            }
        }
    });
    let show = {
        let (fb, mw) = (fb.clone(), menu.as_weak());
        move || {
            let Some(m) = mw.upgrade() else { return };
            match fb.borrow().as_ref() {
                Some(b) => {
                    m.set_fb_data(iq_ui::file_browser_data!(b, FileBrowserData, FbRow, FbPlace));
                    m.set_fb_open(true);
                }
                None => m.set_fb_open(false),
            }
        }
    };
    {
        let (fb, show) = (fb.clone(), show.clone());
        menu.on_ht_import(move || {
            let home = iq_common::files::home_dir();
            let start = home.clone().unwrap_or_else(|| PathBuf::from("/"));
            let places = iq_common::files::places(home.as_deref(), None, &[]);
            *fb.borrow_mut() = Some(FileBrowser::new(Mode::Open, "Choose the maker's installer or program file", &start, &["exe", "msi", "dll", "fw", "gz"], places));
            show();
        });
    }
    let event = {
        let (fb, show, mw) = (fb.clone(), show.clone(), menu.as_weak());
        Rc::new(move |ev: Event| {
            let out = match fb.borrow_mut().as_mut() {
                Some(b) => b.handle(ev),
                None => return,
            };
            if let Outcome::Chosen(path) = out {
                *fb.borrow_mut() = None;
                if let Some(m) = mw.upgrade() {
                    let p = Paths::from_env();
                    m.set_ht_note("Looking for the firmware...".into());
                    m.set_ht_note(get_firmware(&p, &path).into());
                    push_status(&m, &p);
                }
            }
            show();
        })
    };
    macro_rules! hook {
        ($on:ident, |$i:ident| $ev:expr) => {{
            let e = event.clone();
            menu.$on(move |$i| e($ev));
        }};
        ($on:ident, $ev:expr) => {{
            let e = event.clone();
            menu.$on(move || e($ev));
        }};
    }
    hook!(on_fb_select, |i| iq_ui::filebrowser::event_for("select", i));
    hook!(on_fb_open_row, |i| iq_ui::filebrowser::event_for("open", i));
    hook!(on_fb_place, |i| iq_ui::filebrowser::event_for("place", i));
    hook!(on_fb_navigate, |n| Event::Navigate(n));
    hook!(on_fb_up, Event::Up);
    hook!(on_fb_activate, Event::Activate);
    hook!(on_fb_choose, Event::Accept);
    hook!(on_fb_name_edited, |t| Event::NameEdited(t.to_string()));
    hook!(on_fb_confirm_yes, Event::ConfirmYes);
    hook!(on_fb_confirm_no, Event::ConfirmNo);
    let (fb2, show2) = (fb, show);
    menu.on_fb_cancel(move || {
        *fb2.borrow_mut() = None;
        show2();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let base = std::env::var_os("SGW_TEST_HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let d = base.join(format!("htbox-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn paths(root: &Path) -> Paths {
        Paths { sys_root: root.join("sys"), rules_dir: root.join("rules"), home: root.join("home"), bundle: Some(root.join("bundle")) }
    }

    #[test]
    fn status_lines_follow_the_files() {
        let root = scratch("status");
        let p = paths(&root);
        assert_eq!(status(&p), Status { plugged: false, access: false, firmware: false, product: None });
        let dev = root.join("sys/bus/usb/devices/1-2");
        fs::create_dir_all(&dev).unwrap();
        fs::write(dev.join("idVendor"), "046d\n").unwrap();
        assert!(!status(&p).plugged);
        fs::write(dev.join("idVendor"), "131d\n").unwrap();
        assert!(status(&p).plugged);
        fs::create_dir_all(&p.rules_dir).unwrap();
        fs::write(p.rules_dir.join("99-TIR.rules"), "x").unwrap();
        assert!(status(&p).access, "the old rule counts");
        fs::create_dir_all(p.firmware_dir()).unwrap();
        fs::write(p.firmware_dir().join("a.fw"), "x").unwrap();
        assert!(!status(&p).firmware, "only .fw.gz counts as present");
        fs::write(p.firmware_dir().join("b.fw.gz"), "x").unwrap();
        assert!(status(&p).firmware);
        assert_eq!(summary(&status(&p)), "Ready: the head tracker can be used.");
        fs::write(dev.join("idProduct"), "0158\n").unwrap();
        let s = status(&p);
        assert_eq!(s.product.as_deref(), Some("0158"));
        assert!(!s.firmware, "model 5 revision 2 needs tir5v2.fw.gz");
        assert_eq!(lines(&s)[0], "Head tracker plugged in: yes (infrared tracker, model 5, revision 2)");
        assert_eq!(summary(&s), "Missing: the firmware (press Get the firmware).");
        fs::write(p.firmware_dir().join("tir5v2.fw.gz"), "x").unwrap();
        assert!(status(&p).firmware);
        fs::write(dev.join("idProduct"), "0159\n").unwrap();
        let s = status(&p);
        assert!(s.firmware && !s.unsupported());
        assert_eq!(lines(&s)[2], "Firmware present: not needed for this model");
        fs::write(dev.join("idProduct"), "01ff\n").unwrap();
        let s = status(&p);
        assert!(s.unsupported());
        assert_eq!(summary(&s), "This head tracker model (USB id 131d:01ff) is not supported, so it cannot be used here.");
        assert_eq!(lines(&s)[0], "Head tracker plugged in: yes, but this model (USB id 131d:01ff) is not supported");
        fs::remove_dir_all(root.join("sys")).unwrap();
        fs::remove_dir_all(&p.rules_dir).unwrap();
        assert_eq!(
            summary(&status(&p)),
            "Missing: no head tracker found (plug it in); USB access (press Allow USB access)."
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn import_copies_fw_files_into_a_private_folder() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("import");
        let p = paths(&root);
        let from = root.join("from");
        fs::create_dir_all(&from).unwrap();
        assert!(import_firmware(&p, &from).starts_with("No firmware files"));
        assert!(!p.firmware_dir().exists());
        fs::write(from.join("one.fw.gz"), "fake one").unwrap();
        fs::write(from.join("two.fw"), "fake two").unwrap();
        fs::write(from.join("notes.txt"), "no").unwrap();
        assert_eq!(import_firmware(&p, &from), "Copied 2 firmware files.");
        let mut names: Vec<String> = fs::read_dir(p.firmware_dir()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into()).collect();
        names.sort();
        assert_eq!(names, ["one.fw.gz", "two.fw"]);
        assert_eq!(fs::metadata(p.firmware_dir()).unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(fs::read_to_string(p.firmware_dir().join("two.fw")).unwrap(), "fake two");
        let _ = fs::remove_dir_all(&root);
    }
}
