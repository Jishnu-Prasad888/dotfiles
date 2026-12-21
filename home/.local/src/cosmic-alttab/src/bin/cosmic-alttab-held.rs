// SPDX-License-Identifier: GPL-3.0-only
//! Runs for as long as Tab is held down together with Alt, Super or Ctrl, then exits.
//!
//! COSMIC does not tell programs when a shortcut's key is let go, so this asks the
//! keyboards. It is meant to be installed setgid `input`, which is why it is a program of
//! its own: it never reads key events, reports nothing but "still held" by staying alive,
//! and takes no arguments, paths or settings.

use std::fs::File;
use std::os::fd::AsRawFd;
use std::process::exit;
use std::thread::sleep;
use std::time::{Duration, Instant};

const TAB: usize = 15;
/// Left and right Alt, Super and Ctrl.
const MODIFIERS: [usize; 6] = [56, 100, 125, 126, 29, 97];
/// `EVIOCGKEY(96)`: which keys are down right now, one bit each.
const EVIOCGKEY: libc::c_ulong = 0x8060_4518;
/// `EVIOCGBIT(EV_KEY, 96)`: which keys the device has.
const EVIOCGBIT_KEY: libc::c_ulong = 0x8060_4521;
const LONGEST: Duration = Duration::from_secs(30);

type Keys = [u8; 96];

fn query(device: &File, request: libc::c_ulong) -> Option<Keys> {
    let mut keys: Keys = [0; 96];
    // SAFETY: both requests write at most 96 bytes, the size of the buffer.
    let res = unsafe { libc::ioctl(device.as_raw_fd(), request, keys.as_mut_ptr()) };
    (res >= 0).then_some(keys)
}

/// The keys may be spread over several keyboards.
fn held(keyboards: &[Keys]) -> bool {
    let down = |key: usize| {
        keyboards
            .iter()
            .any(|keys| keys[key / 8] & (1 << (key % 8)) != 0)
    };
    down(TAB) && MODIFIERS.into_iter().any(down)
}

fn main() {
    let keyboards: Vec<File> = std::fs::read_dir("/dev/input")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_name().as_encoded_bytes().starts_with(b"event"))
        .filter_map(|entry| File::open(entry.path()).ok())
        .filter(|device| {
            query(device, EVIOCGBIT_KEY).is_some_and(|keys| {
                std::iter::once(TAB)
                    .chain(MODIFIERS)
                    .any(|key| keys[key / 8] & (1 << (key % 8)) != 0)
            })
        })
        .collect();
    if keyboards.is_empty() {
        exit(1);
    }
    let start = Instant::now();
    while start.elapsed() < LONGEST {
        let down: Vec<Keys> = keyboards
            .iter()
            .filter_map(|device| query(device, EVIOCGKEY))
            .collect();
        if !held(&down) {
            break;
        }
        sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(down: &[usize]) -> Keys {
        let mut keys = [0; 96];
        for key in down {
            keys[key / 8] |= 1 << (key % 8);
        }
        keys
    }

    #[test]
    fn needs_tab_and_a_modifier() {
        assert!(held(&[keys(&[15, 56])]));
        assert!(held(&[keys(&[15]), keys(&[125])]));
        assert!(!held(&[keys(&[15])]));
        assert!(!held(&[keys(&[15, 42])]));
        assert!(!held(&[keys(&[56])]));
        assert!(!held(&[]));
    }
}
