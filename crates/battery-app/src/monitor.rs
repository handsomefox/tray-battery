//! Scan each enabled model once. Results are keyed by model, independent of menu order.
use crate::drivers::{Battery, Charge, Connection, xbox::Gamepads};
#[cfg(windows)]
use crate::{
    drivers::{Device, Model, Source},
    hid,
};

#[cfg(windows)]
pub(crate) type Readings = std::collections::HashMap<Model, Reading>;

#[derive(Clone, Copy)]
pub(crate) struct Sample {
    pub(crate) battery: Option<Battery>,
    pub(crate) connection: Connection,
}

#[derive(Clone)]
pub(crate) enum Reading {
    Gamepads(Gamepads),
    Checking,
    ScanFailed,
    Missing,
    Devices(Vec<Sample>),
}

impl Reading {
    pub(crate) fn battery(&self) -> Option<Charge> {
        match self {
            Self::Gamepads(pads) => pads.lowest(),
            Self::Devices(samples) => samples
                .iter()
                .filter_map(|s| s.battery)
                .min_by_key(|b| b.percent)
                .map(Charge::Numeric),
            _ => None,
        }
    }
}

// A failed preferred interface can still succeed over another transport.
// Devices without a container ID stay separate.
#[derive(Default)]
pub(crate) struct Samples {
    groups: Vec<(Option<[u8; 16]>, Sample)>,
}

impl Samples {
    pub(crate) fn probe(
        &mut self,
        group: Option<[u8; 16]>,
        connection: Connection,
        read: impl FnOnce() -> Option<Battery>,
    ) {
        if let Some(id) = group
            && let Some((_, sample)) = self.groups.iter_mut().find(|(key, _)| *key == Some(id))
        {
            if sample.battery.is_none()
                && let Some(battery) = read()
            {
                *sample = Sample {
                    battery: Some(battery),
                    connection,
                };
            }
            return;
        }
        self.groups.push((
            group,
            Sample {
                connection,
                battery: read(),
            },
        ));
    }

    pub(crate) fn finish(self) -> Reading {
        if self.groups.is_empty() {
            Reading::Missing
        } else {
            Reading::Devices(self.groups.into_iter().map(|(_, s)| s).collect())
        }
    }
}

#[cfg(windows)]
pub(super) fn poll(enabled: &[Device]) -> Readings {
    #[cfg(debug_assertions)]
    if std::env::var("TRAY_BATTERY_DEMO").as_deref() == Ok("1") {
        return demo(enabled);
    }
    // XInput is independent of HID enumeration, including scan failures.
    let paths = hid::paths();
    let interfaces = paths.as_ref().map(|paths| {
        let mut list = paths
            .iter()
            .map(|p| {
                (
                    String::from_utf16_lossy(p).to_ascii_lowercase(),
                    p.as_slice(),
                )
            })
            .collect::<Vec<_>>();
        list.sort_unstable();
        list
    });
    enabled
        .iter()
        .map(|device| {
            (
                device.model,
                match device.source {
                    Source::Gamepads(poll) => Reading::Gamepads(poll(&hid::xbox_batteries(
                        interfaces.as_deref().unwrap_or_default(),
                    ))),
                    Source::Hid(targets) => interfaces
                        .as_ref()
                        .map_or(Reading::ScanFailed, |list| hid::probe_device(targets, list)),
                },
            )
        })
        .collect()
}

#[cfg(all(windows, debug_assertions))]
fn demo(enabled: &[Device]) -> Readings {
    use crate::drivers::Power;
    enabled
        .iter()
        .map(|device| {
            let sample = |percent, power, connection| Sample {
                battery: match device.model {
                    Model::DualSense | Model::Edge | Model::DualShock => {
                        Battery::estimate(percent, power)
                    }
                    _ => Battery::new(percent, power),
                },
                connection,
            };
            (
                device.model,
                match device.model {
                    Model::Inzone => {
                        Reading::Devices(vec![sample(86, Power::Charging, Connection::Wireless)])
                    }
                    Model::Viper => {
                        Reading::Devices(vec![sample(65, Power::NotCharging, Connection::Wireless)])
                    }
                    Model::Xbox => Reading::Gamepads(Gamepads::demo()),
                    Model::DualSense => Reading::Devices(vec![
                        sample(75, Power::Charging, Connection::Usb),
                        sample(35, Power::OnBattery, Connection::Bluetooth),
                    ]),
                    Model::Edge | Model::DualShock => {
                        Reading::Devices(vec![sample(65, Power::OnBattery, Connection::Bluetooth)])
                    }
                    Model::Cloud => Reading::Devices(vec![sample(
                        100,
                        Power::CableConnected,
                        Connection::Wireless,
                    )]),
                },
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::{DEVICES, Power};
    #[test]
    fn failed_instances_survive_and_successful_groups_skip_duplicates() {
        let mut samples = Samples::default();
        samples.probe(Some([1; 16]), Connection::Usb, || None);
        samples.probe(Some([2; 16]), Connection::Usb, || None);
        samples.probe(Some([2; 16]), Connection::Wireless, || {
            Battery::new(75, Power::OnBattery)
        });
        samples.probe(Some([2; 16]), Connection::Wireless, || {
            panic!("already read")
        });
        let rows = samples.finish().rows(DEVICES[1]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].status, "USB · Unavailable");
        assert_eq!(rows[1].status, "Wireless · 75% · On battery");
        for state in [
            Reading::Checking,
            Reading::ScanFailed,
            Samples::default().finish(),
        ] {
            assert_eq!(state.battery(), None);
        }
    }
}
