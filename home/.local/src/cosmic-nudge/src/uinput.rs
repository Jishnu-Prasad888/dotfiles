//! A virtual mouse that jumps to absolute positions, and a virtual Super key.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const BTN_LEFT: u16 = 0x110;
const KEY_RIGHTMETA: u16 = 126;
const ABS_MAX: i32 = 65535;

const UI_DEV_CREATE: libc::c_ulong = 0x5501;
const UI_DEV_SETUP: libc::c_ulong = 0x405c_5503;
const UI_ABS_SETUP: libc::c_ulong = 0x401c_5504;
const UI_SET_EVBIT: libc::c_ulong = 0x4004_5564;
const UI_SET_KEYBIT: libc::c_ulong = 0x4004_5565;
const UI_SET_ABSBIT: libc::c_ulong = 0x4004_5567;

#[repr(C)]
struct Setup {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
    name: [u8; 80],
    ff_effects_max: u32,
}

#[repr(C)]
struct AbsSetup {
    code: u16,
    value: i32,
    minimum: i32,
    maximum: i32,
    fuzz: i32,
    flat: i32,
    resolution: i32,
}

struct Device(File);

impl Device {
    fn new(name: &str, keys: &[u16], axes: &[u16]) -> io::Result<Self> {
        let file = OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_CLOEXEC)
            .open("/dev/uinput")?;
        let fd = file.as_raw_fd();
        let check = |res: libc::c_int| {
            if res < 0 {
                Err(io::Error::last_os_error())
            } else {
                Ok(())
            }
        };
        let mut setup = Setup {
            bustype: 6, // BUS_VIRTUAL
            vendor: 0x1209,
            product: 0x6e75,
            version: 1,
            name: [0; 80],
            ff_effects_max: 0,
        };
        setup.name[..name.len()].copy_from_slice(name.as_bytes());
        // SAFETY: the structs above match linux/uinput.h and outlive the calls.
        unsafe {
            check(libc::ioctl(fd, UI_SET_EVBIT, libc::c_int::from(EV_KEY)))?;
            for key in keys {
                check(libc::ioctl(fd, UI_SET_KEYBIT, libc::c_int::from(*key)))?;
            }
            if !axes.is_empty() {
                check(libc::ioctl(fd, UI_SET_EVBIT, libc::c_int::from(EV_ABS)))?;
            }
            for code in axes {
                check(libc::ioctl(fd, UI_SET_ABSBIT, libc::c_int::from(*code)))?;
                let abs = AbsSetup {
                    code: *code,
                    value: 0,
                    minimum: 0,
                    maximum: ABS_MAX,
                    fuzz: 0,
                    flat: 0,
                    resolution: 0,
                };
                check(libc::ioctl(fd, UI_ABS_SETUP, &abs))?;
            }
            check(libc::ioctl(fd, UI_DEV_SETUP, &setup))?;
            check(libc::ioctl(fd, UI_DEV_CREATE))?;
        }
        Ok(Self(file))
    }

    fn send(&mut self, events: &[(u16, u16, i32)]) -> io::Result<()> {
        let mut bytes = Vec::with_capacity((events.len() + 1) * 24);
        for (kind, code, value) in events.iter().chain(&[(EV_SYN, 0, 0)]) {
            bytes.extend([0; 16]); // the kernel fills in the time
            bytes.extend(kind.to_ne_bytes());
            bytes.extend(code.to_ne_bytes());
            bytes.extend(value.to_ne_bytes());
        }
        self.0.write_all(&bytes)
    }
}

pub struct Input {
    mouse: Device,
    keyboard: Device,
}

impl Input {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            mouse: Device::new("cosmic-nudge mouse", &[BTN_LEFT], &[0, 1])?,
            keyboard: Device::new("cosmic-nudge super", &[KEY_RIGHTMETA], &[])?,
        })
    }

    /// Moves the pointer to a point on a display of the given logical size.
    pub fn point(&mut self, at: (i32, i32), size: (i32, i32)) -> io::Result<()> {
        // Stay clear of whole and half pixels, where rounding could go either way.
        let scale = |p: i32, s: i32| {
            ((f64::from(p) + 0.25) * f64::from(ABS_MAX + 1) / f64::from(s)).round() as i32
        };
        self.mouse.send(&[
            (EV_ABS, 0, scale(at.0, size.0)),
            (EV_ABS, 1, scale(at.1, size.1)),
        ])
    }

    pub fn button(&mut self, down: bool) -> io::Result<()> {
        self.mouse.send(&[(EV_KEY, BTN_LEFT, down.into())])
    }

    pub fn super_key(&mut self, down: bool) -> io::Result<()> {
        self.keyboard.send(&[(EV_KEY, KEY_RIGHTMETA, down.into())])
    }
}
