//! Devices that are not in the catalog, because their name is known only when
//! a scan finds them.

use std::fmt::Write as _;
use std::sync::{Mutex, PoisonError};

use super::{Device, Kind, Source};

/// Every device found so far. They live until the app exits, so that the rest
/// of the app can treat them like the catalog. A computer has few.
static FOUND: Mutex<Vec<&'static Device>> = Mutex::new(Vec::new());

/// Separates the source and the kind from the name in a key.
const SEPARATOR: char = ':';

/// Where a name can come from, by what it is called in a key.
const SOURCES: [(&str, Source); 2] = [
    ("bluetooth", Source::Bluetooth),
    ("logitech", Source::Logitech),
];

const KINDS: [(&str, Kind); 5] = [
    ("headset", Kind::Headset),
    ("mouse", Kind::Mouse),
    ("keyboard", Kind::Keyboard),
    ("controller", Kind::Controller),
    ("other", Kind::Other),
];

/// A Bluetooth device, by the name that Windows shows.
pub(super) fn bluetooth(kind: Kind, name: &str) -> &'static Device {
    find_or_add("bluetooth", Source::Bluetooth, kind, name)
}

/// A device on a Logitech receiver or its cable, by the name that it reports.
pub(super) fn logitech(kind: Kind, name: &str) -> &'static Device {
    find_or_add("logitech", Source::Logitech, kind, name)
}

/// Returns the device for a key that an earlier run of the app saved.
pub(super) fn by_key(key: &str) -> Option<&'static Device> {
    let (prefix, name) = key.split_once(SEPARATOR)?;
    let (source, kind) = prefix.split_once('-')?;
    let (source_key, source) = SOURCES.into_iter().find(|(known, _)| *known == source)?;
    let (_, kind) = KINDS.into_iter().find(|(known, _)| *known == kind)?;
    let name = decode(name)?;
    Some(find_or_add(source_key, source, kind, &name))
}

/// The name alone identifies a device. Windows can learn what kind it is after
/// it connects, and that must not make it another device.
fn find_or_add(source_key: &str, source: Source, kind: Kind, name: &str) -> &'static Device {
    let name_key = encode(name);
    let mut found = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    let known = found.iter().find(|device| {
        device
            .key
            .split_once(SEPARATOR)
            .is_some_and(|(prefix, known)| known == name_key && prefix.starts_with(source_key))
    });
    if let Some(known) = known {
        return known;
    }
    let kind_key = KINDS
        .iter()
        .find(|(_, known)| *known == kind)
        .map_or("other", |(key, _)| key);
    let device: &'static Device = Box::leak(Box::new(Device {
        key: format!("{source_key}-{kind_key}{SEPARATOR}{name_key}").leak(),
        name: name.to_owned().leak(),
        kind,
        hardware: &[],
        source,
    }));
    found.push(device);
    device
}

/// Escapes what the settings and the history use to separate their fields.
fn encode(name: &str) -> String {
    let mut text = String::new();
    for character in name.chars() {
        if character == '%' || character.is_whitespace() || character.is_control() {
            // Writing to a string cannot fail.
            let _ = write!(text, "%{:x};", u32::from(character));
        } else {
            text.push(character);
        }
    }
    text
}

fn decode(text: &str) -> Option<String> {
    let mut parts = text.split('%');
    let mut name = parts.next()?.to_owned();
    for part in parts {
        let (code, rest) = part.split_once(';')?;
        name.push(char::from_u32(u32::from_str_radix(code, 16).ok()?)?);
        name.push_str(rest);
    }
    (!name.trim().is_empty()).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_brings_back_the_same_device() {
        let name = "Ed's 100% «Buds»\u{a0}\tPro";
        let device = bluetooth(Kind::Headset, name);
        assert_eq!(device.name, name);
        assert!(
            device
                .key
                .starts_with("bluetooth-headset:Ed's%20;100%25;%20;«Buds»")
        );
        assert!(!device.key.contains(char::is_whitespace));
        assert!(std::ptr::eq(by_key(device.key).unwrap(), device));
        // The first kind stays, and the source tells two devices apart.
        assert!(std::ptr::eq(bluetooth(Kind::Other, name), device));
        assert_ne!(logitech(Kind::Headset, name), device);
    }

    #[test]
    fn a_saved_key_works_before_a_scan() {
        let device = by_key("logitech-mouse:Logitech%20;MX%20;Master%20;3").unwrap();
        assert_eq!(device.name, "Logitech MX Master 3");
        assert_eq!(device.kind, Kind::Mouse);
        for bad in [
            "logitech-mouse",
            "logitech-mouse:",
            "logitech:x",
            "other-mouse:x",
            "logitech-other-mouse:x",
            "logitech-mouse:a%20",
            "logitech-mouse:a%zz;",
        ] {
            assert!(by_key(bad).is_none(), "{bad}");
        }
    }
}
