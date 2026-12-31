//! Protocol modules decode status reports. Offsets include the HID report ID.
//! HID probes share a transport. `XInput` polls player slots independently.
mod dualsense;
mod hyperx;
mod razer;
mod sony;
pub(crate) mod xbox;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Power {
    Full,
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
    level: Charge,
    pub(crate) power: Power,
}

impl Battery {
    pub(crate) fn new(percent: u8, power: Power) -> Option<Self> {
        (percent <= 100).then_some(Self {
            level: Charge::Percent(percent),
            power,
        })
    }

    fn estimate(percent: u8, power: Power) -> Option<Self> {
        (percent <= 100).then_some(Self {
            level: Charge::Estimate(percent),
            power,
        })
    }
    pub(crate) fn level(self) -> Charge {
        self.level
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Level {
    Empty,
    Low,
    Medium,
    Full,
}

impl Level {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::Full => "Full",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Charge {
    Percent(u8),
    Estimate(u8),
    Coarse(Level),
}

impl std::fmt::Display for Battery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = match self.power {
            Power::Full => "Full",
            Power::Charging => "Charging",
            Power::NotCharging => "Not charging",
            Power::CableConnected => "Cable connected",
            Power::OnBattery => "On battery",
            Power::Unknown => "Power unknown",
        };
        write!(f, "{}", self.level)?;
        if !matches!(self.level, Charge::Coarse(_)) {
            write!(f, " · {state}")?;
        }
        Ok(())
    }
}

impl std::fmt::Display for Charge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Percent(p) => write!(f, "{p}%"),
            Self::Estimate(p) => write!(f, "~{p}%"),
            Self::Coarse(level) => f.write_str(level.label()),
        }
    }
}

#[cfg(windows)]
pub(crate) enum Probe {
    Input {
        usage: (u16, u16),
        timeout: std::time::Duration,
        decode: fn(&[u8]) -> Option<Battery>,
    },
    Reports(fn(&crate::hid::Reports) -> Option<Battery>),
    Feature(fn(&crate::hid::Feature) -> Option<Battery>),
}

#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Connection {
    Usb,
    Wireless,
    Bluetooth,
}

#[cfg(windows)]
impl Connection {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Usb => "USB",
            Self::Wireless => "Wireless",
            Self::Bluetooth => "Bluetooth",
        }
    }
}

#[cfg(windows)]
pub(crate) struct Target {
    pub(crate) id: &'static str,
    pub(crate) connection: Connection,
    pub(crate) probe: Probe,
}

#[cfg(windows)]
#[derive(Clone, Copy)]
pub(crate) struct Device {
    pub(crate) key: &'static str,
    pub(crate) name: &'static str,
    pub(crate) short: &'static str,
    pub(crate) default_enabled: bool,
    pub(crate) source: Source,
}

#[cfg(windows)]
#[derive(Clone, Copy)]
pub(crate) enum Source {
    /// Tried in order. The first successful interface in each Windows device container wins.
    Hid(&'static [Target]),
    Gamepads(fn() -> xbox::Gamepads),
}

#[cfg(windows)]
pub(crate) const DEVICES: &[Device] = &[
    sony::DEVICE,
    razer::DEVICE,
    hyperx::DEVICE,
    xbox::DEVICE,
    dualsense::DEVICE,
];
