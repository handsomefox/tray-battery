//! Protocol modules decode status reports. Offsets include the HID report ID.
//! HID probes share a transport. `XInput` polls player slots independently.
mod dualsense;
mod dualshock;
mod hyperx;
pub(crate) mod playstation;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Percentage(u8);

impl Percentage {
    pub(crate) fn new(value: u8) -> Option<Self> {
        (value <= 100).then_some(Self(value))
    }

    pub(crate) fn get(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Battery {
    pub(crate) percent: Percentage,
    estimated: bool,
    pub(crate) power: Power,
}

impl Battery {
    pub(crate) fn new(percent: u8, power: Power) -> Option<Self> {
        Some(Self::measured(Percentage::new(percent)?, power))
    }

    pub(crate) fn measured(percent: Percentage, power: Power) -> Self {
        Self {
            percent,
            estimated: false,
            power,
        }
    }

    pub(crate) fn estimate(percent: u8, power: Power) -> Option<Self> {
        Some(Self {
            estimated: true,
            ..Self::new(percent, power)?
        })
    }

    pub(crate) fn label(self) -> String {
        let prefix = if self.estimated { "~" } else { "" };
        format!("{prefix}{}%", self.percent.get())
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
    Numeric(Battery),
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
        write!(f, "{} · {state}", self.label())
    }
}

#[cfg(windows)]
pub(crate) enum Probe {
    Input {
        serial: u8,
        usage: (u16, u16),
        timeout: std::time::Duration,
        decode: fn(Connection, &[u8]) -> Option<Battery>,
    },
    Reports(fn(&crate::hid::Reports) -> Option<Battery>),
    Feature(fn(&crate::hid::Feature) -> Option<Battery>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Connection {
    Usb,
    Wireless,
    Bluetooth,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Model {
    Inzone,
    Viper,
    Cloud,
    Xbox,
    DualSense,
    Edge,
    DualShock,
}

#[derive(Clone, Copy)]
pub(crate) struct Device {
    pub(crate) model: Model,
    pub(crate) key: &'static str,
    pub(crate) name: &'static str,
    pub(crate) short: &'static str,
    pub(crate) default_enabled: bool,
    #[cfg(windows)]
    pub(crate) source: Source,
}

#[cfg(windows)]
#[derive(Clone, Copy)]
pub(crate) enum Source {
    /// Tried in order. The first successful interface in each Windows device container wins.
    Hid(&'static [Target]),
    Gamepads(fn(&[Option<Percentage>]) -> xbox::Gamepads),
}

pub(crate) const DEVICES: &[Device] = &[
    sony::DEVICE,
    razer::DEVICE,
    hyperx::DEVICE,
    xbox::DEVICE,
    dualsense::DEVICE,
    dualsense::EDGE,
    dualshock::DEVICE,
];
