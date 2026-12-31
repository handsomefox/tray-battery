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
    pub(crate) status: Status,
    pub(crate) connection: Connection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Battery(Battery),
    BasicBluetooth,
    Unavailable,
}

impl Status {
    pub(crate) fn battery(self) -> Option<Battery> {
        if let Self::Battery(b) = self {
            Some(b)
        } else {
            None
        }
    }
}

impl From<Option<Battery>> for Status {
    fn from(value: Option<Battery>) -> Self {
        value.map_or(Self::Unavailable, Self::Battery)
    }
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
    pub(crate) fn detected(&self) -> bool {
        match self {
            Self::Missing => false,
            Self::Gamepads(pads) => pads.players().next().is_some(),
            _ => true,
        }
    }

    pub(crate) fn enhanced_bluetooth(&self) -> bool {
        matches!(self,Self::Devices(samples) if samples.iter().any(|s|s.connection==Connection::Bluetooth && matches!(s.status,Status::Battery(_))))
    }

    pub(crate) fn battery(&self) -> Option<Charge> {
        match self {
            Self::Gamepads(pads) => pads.lowest(),
            Self::Devices(samples) => samples
                .iter()
                .filter_map(|s| s.status.battery())
                .min_by_key(|b| b.percent)
                .map(Charge::Numeric),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Identity {
    Container([u8; 16]),
    Controller([u8; 6]),
}

// Prefer USB when it succeeds. Keep devices with unknown identities separate.
#[derive(Default)]
pub(crate) struct Samples {
    groups: Vec<(Option<Identity>, Sample)>,
}

impl Samples {
    pub(crate) fn probe(
        &mut self,
        group: Option<Identity>,
        connection: Connection,
        read: impl FnOnce() -> Status,
    ) {
        if let Some(id) = group
            && let Some((_, sample)) = self.groups.iter_mut().find(|(key, _)| *key == Some(id))
        {
            if sample.status.battery().is_none() {
                let status = read();
                if status != Status::Unavailable {
                    *sample = Sample { status, connection };
                }
            }
            return;
        }
        self.groups.push((
            group,
            Sample {
                connection,
                status: read(),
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
pub(super) fn poll(enabled: &[Device], enhance: impl Fn() -> bool) -> Readings {
    #[cfg(debug_assertions)]
    if std::env::var("TRAY_BATTERY_DEMO").as_deref() == Ok("1") {
        return demo(enabled);
    }
    // XInput is independent of HID enumeration, including scan failures.
    let paths = enabled
        .iter()
        .any(|d| matches!(d.source, Source::Hid(_)))
        .then(hid::paths)
        .flatten();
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
                    Source::Gamepads(poll) => Reading::Gamepads(poll(&hid::xbox_batteries())),
                    Source::Hid(targets) => {
                        interfaces.as_ref().map_or(Reading::ScanFailed, |list| {
                            hid::probe_device(targets, list, &|| {
                                device.model == Model::DualSense && enhance()
                            })
                        })
                    }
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
                status: match device.model {
                    Model::DualSense | Model::Edge | Model::DualShock => {
                        Battery::estimate(percent, power)
                    }
                    _ => Battery::new(percent, power),
                }
                .into(),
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
        samples.probe(Some(Identity::Container([1; 16])), Connection::Usb, || {
            Status::Unavailable
        });
        samples.probe(Some(Identity::Container([2; 16])), Connection::Usb, || {
            Status::Unavailable
        });
        samples.probe(
            Some(Identity::Container([2; 16])),
            Connection::Wireless,
            || Battery::new(75, Power::OnBattery).into(),
        );
        samples.probe(
            Some(Identity::Container([2; 16])),
            Connection::Wireless,
            || panic!("already read"),
        );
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

    #[test]
    fn one_controller_on_two_transports_keeps_usb_and_other_units() {
        let mut samples = Samples::default();
        let id = Some(Identity::Controller([1; 6]));
        samples.probe(id, Connection::Usb, || {
            Battery::new(100, Power::Full).into()
        });
        samples.probe(id, Connection::Bluetooth, || panic!("already read via USB"));
        samples.probe(
            Some(Identity::Controller([2; 6])),
            Connection::Bluetooth,
            || Status::BasicBluetooth,
        );
        let rows = samples.finish().rows(DEVICES[4]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].status, "USB · 100% · Full");
        assert_eq!(rows[1].status, "Bluetooth · Basic mode, no battery data");
    }

    #[test]
    fn reconnect_notice_requires_an_extended_bluetooth_reading() {
        let battery = Battery::new(95, Power::OnBattery).into();
        let mut samples = vec![
            Sample {
                connection: Connection::Usb,
                status: battery,
            },
            Sample {
                connection: Connection::Bluetooth,
                status: Status::BasicBluetooth,
            },
        ];
        assert!(!Reading::Devices(samples.clone()).enhanced_bluetooth());
        samples.push(Sample {
            connection: Connection::Bluetooth,
            status: battery,
        });
        assert!(Reading::Devices(samples).enhanced_bluetooth());
        assert!(!Reading::Missing.enhanced_bluetooth());
    }
}
