//! Protocol modules decode status reports. Offsets include the HID report ID.
//! Only the transport layer opens handles and performs Windows I/O.
mod hyperx;
mod razer;
mod sony;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Power {
    Charging,
    NotCharging,
    CableConnected,
    OnBattery,
    Unknown,
}

impl Power {
    fn from_flag(flag: u8) -> Option<Self> {
        match flag {
            0 => Some(Self::NotCharging),
            1 => Some(Self::Charging),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Battery {
    percent: u8,
    pub(crate) power: Power,
}

impl Battery {
    pub(crate) fn new(percent: u8, power: Power) -> Option<Self> {
        (percent <= 100).then_some(Self { percent, power })
    }

    pub(crate) fn percent(self) -> u8 {
        self.percent
    }
}

impl std::fmt::Display for Battery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = match self.power {
            Power::Charging => "Charging",
            Power::NotCharging => "Not charging",
            Power::CableConnected => "Cable connected",
            Power::OnBattery => "On battery",
            Power::Unknown => "Power unknown",
        };
        write!(f, "{}% · {state}", self.percent)
    }
}

#[cfg(windows)]
pub(crate) enum Probe {
    Reports(fn(&crate::hid::Reports) -> Option<Battery>),
    Feature(fn(&crate::hid::Feature) -> Option<Battery>),
}

#[cfg(windows)]
pub(crate) struct Target {
    pub(crate) id: &'static str,
    pub(crate) connection: &'static str,
    pub(crate) probe: Probe,
}

#[cfg(windows)]
#[derive(Clone, Copy)]
pub(crate) struct Device {
    pub(crate) key: &'static str,
    pub(crate) name: &'static str,
    pub(crate) short: &'static str,
    /// Tried in order. The first successful target supplies the reading.
    pub(crate) targets: &'static [Target],
}

#[cfg(windows)]
pub(crate) const DEVICES: &[Device] = &[sony::DEVICE, razer::DEVICE, hyperx::DEVICE];
