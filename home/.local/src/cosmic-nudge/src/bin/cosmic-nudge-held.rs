//! cosmic-nudge-held left|right|up|down
//!
//! Runs for as long as Super, Alt and the given arrow key are all held down, then exits.
//!
//! COSMIC does not tell programs when a shortcut's key is let go, so this asks the
//! keyboards. It is meant to be installed setgid `input`, which is why it is a program of
//! its own: it never reads key events, reports nothing but "still held" by staying alive,
//! and takes no paths, settings or other input.

use std::fs::File;
use std::os::fd::AsRawFd;
use std::process::exit;
use std::thread::sleep;
use std::time::{Duration, Instant};

const SUPER: [usize; 2] = [125, 126];
const ALT: [usize; 2] = [56, 100];
/// `EVIOCGKEY(96)`: which keys are down right now, one bit each.
const EVIOCGKEY: libc::c_ulong = 0x8060_4518;
/// `EVIOCGBIT(EV_KEY, 96)`: which keys the device has.
const EVIOCGBIT_KEY: libc::c_ulong = 0x8060_4521;
const LONGEST: Duration = Duration::from_secs(15);

type Keys = [u8; 96];

fn query(device: &File, request: libc::c_ulong) -> Option<Keys> {
    let mut keys: Keys = [0; 96];
    // SAFETY: both requests write at most 96 bytes, the size of the buffer.
    let res = unsafe { libc::ioctl(device.as_raw_fd(), request, keys.as_mut_ptr()) };
    (res >= 0).then_some(keys)
}

fn has(keys: &Keys, key: usize) -> bool {
    keys[key / 8] & (1 << (key % 8)) != 0
}

/// The keys may be spread over several keyboards.
fn held(keyboards: &[Keys], arrow: usize) -> bool {
    let down = |key: usize| keyboards.iter().any(|keys| has(keys, key));
    down(arrow) && SUPER.into_iter().any(down) && ALT.into_iter().any(down)
}

fn main() {
    let arrow = match std::env::args().nth(1).as_deref() {
        Some("up") => 103,
        Some("left") => 105,
        Some("right") => 106,
        Some("down") => 108,
        _ => exit(2),
    };
    let keyboards: Vec<File> = std::fs::read_dir("/dev/input")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_name().as_encoded_bytes().starts_with(b"event"))
        .filter_map(|entry| File::open(entry.path()).ok())
        .filter(|device| {
            query(device, EVIOCGBIT_KEY)
                .is_some_and(|keys| [arrow, SUPER[0], ALT[0]].iter().any(|key| has(&keys, *key)))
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
        if !held(&down, arrow) {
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
    fn needs_super_alt_and_the_right_arrow() {
        assert!(held(&[keys(&[125, 56, 106])], 106));
        assert!(held(&[keys(&[126, 100]), keys(&[106])], 106));
        assert!(!held(&[keys(&[125, 56, 105])], 106));
        assert!(!held(&[keys(&[125, 106])], 106));
        assert!(!held(&[keys(&[56, 106])], 106));
        assert!(!held(&[], 106));
    }
}
