//! Learns how fast each battery drains and fills, to estimate the time left.
//!
//! Only time in which the app saw the device counts, so an estimate is hours of
//! use. Batteries do not drain or fill evenly: most charge slower near the
//! top, and many percentages come from a voltage. So each model has a rate for
//! every tenth of its battery. `history.json` keeps those and the last reading,
//! and no log of when a device was used.

use std::collections::BTreeMap;
use std::fmt;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::battery::{Charge, Percentage};
use crate::drivers::{Device, by_key};
use crate::reading::{Reading, Trend};

/// Two scans further apart than this say nothing about the time between them.
/// The app scans every 30 seconds, so this allows for a missing answer.
const MAX_GAP: Duration = Duration::from_secs(90);
/// Some batteries go back by a point or two on their own.
const JITTER: u8 = 2;
/// The largest step that counts as use. `PlayStation` controllers report in
/// steps of this size.
const MAX_STEP: u8 = 10;
/// The app learns a rate for each part of the battery of this size.
const TENTH: u8 = 10;
/// How many percentage points to measure before the first estimate, and before
/// a tenth of the battery counts with its own rate.
const MIN_POINTS: u32 = 3;
/// Above this many points, the older ones fade. That way, an estimate follows
/// a battery that ages. This is two trips through a tenth of the battery.
const MAX_POINTS: u32 = 20;
/// An estimate stays as it is until a new one is lower, or higher by more than
/// one part in this many. Otherwise, it would go up and down with every step.
const TOLERANCE: u32 = 4;

/// The time that a number of percentage points took.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Rate {
    seconds: u32,
    points: u32,
}

impl Rate {
    fn add(&mut self, time: Duration, points: u8) {
        let seconds = u32::try_from(time.as_secs()).unwrap_or(u32::MAX);
        *self = self.plus(Self {
            seconds,
            points: points.into(),
        });
        if self.points > MAX_POINTS {
            let kept = self.points / 2;
            let time = Duration::from_secs(self.seconds.into()) * kept / self.points;
            self.seconds = u32::try_from(time.as_secs()).unwrap_or(u32::MAX);
            self.points = kept;
        }
    }

    fn plus(self, other: Self) -> Self {
        Self {
            seconds: self.seconds.saturating_add(other.seconds),
            points: self.points.saturating_add(other.points),
        }
    }

    fn time_for(self, points: u8) -> Option<Duration> {
        let time = Duration::from_secs(self.seconds.into());
        (self.points >= MIN_POINTS).then(|| time * points.into() / self.points)
    }
}

/// The rate of each tenth of the battery that the app has measured, by the
/// percentage where that tenth starts.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Rates(BTreeMap<u8, Rate>);

impl Rates {
    fn add(&mut self, step: Step) {
        let points = step.to - step.from;
        for (tenth, part) in tenths(step.from, step.to) {
            let time = step.time * part.into() / points.into();
            self.0.entry(tenth).or_default().add(time, part);
        }
    }

    /// How long the battery takes between two percentages. A tenth without a
    /// rate of its own takes the average of the others.
    fn time_between(&self, from: u8, to: u8) -> Option<Duration> {
        let average = self.average();
        average.time_for(0)?;
        tenths(from, to)
            .map(|(tenth, points)| {
                let own = self.0.get(&tenth).and_then(|rate| rate.time_for(points));
                own.or_else(|| average.time_for(points))
            })
            .sum()
    }

    fn average(&self) -> Rate {
        self.0.values().copied().fold(Rate::default(), Rate::plus)
    }
}

/// Splits a range of percentages into the tenths of the battery that it
/// crosses: where each tenth starts, and how many points of it are in the range.
fn tenths(from: u8, to: u8) -> impl Iterator<Item = (u8, u8)> {
    (0..Percentage::FULL.get())
        .step_by(TENTH.into())
        .map(move |start| {
            let end = to.min(start + TENTH);
            (start, end.saturating_sub(from.max(start)))
        })
        .filter(|(_, points)| *points > 0)
}

/// A change of the battery that the app saw from start to end.
#[derive(Clone, Copy, Debug)]
struct Step {
    /// The lower percentage, also while the battery drains.
    from: u8,
    to: u8,
    time: Duration,
}

/// A stretch of draining or filling that the app is watching.
#[derive(Clone, Copy, Debug)]
struct Run {
    trend: Trend,
    seen: Instant,
    percent: u8,
    /// The furthest that the battery got.
    mark: u8,
    /// The time since it got there. `None` before the first step, because
    /// nobody saw when that point began.
    since_mark: Option<Duration>,
}

impl Run {
    fn new(trend: Trend, percent: u8, now: Instant) -> Self {
        Self {
            trend,
            seen: now,
            percent,
            mark: percent,
            since_mark: None,
        }
    }

    /// Takes the next reading. Returns a step if this reading finished one that
    /// the app saw all of.
    fn advance(&mut self, trend: Trend, percent: u8, now: Instant) -> Option<Step> {
        let gap = now.saturating_duration_since(self.seen);
        let is_watched = gap <= MAX_GAP;
        let (from, to) = match trend {
            Trend::Draining => (percent, self.mark),
            Trend::Filling => (self.mark, percent),
        };
        let points = to.saturating_sub(from);
        let continues = trend == self.trend
            // A device that was off comes back unchanged.
            && (is_watched || percent == self.percent)
            && points <= MAX_STEP
            && from.saturating_sub(to) <= JITTER;
        if !continues {
            *self = Self::new(trend, percent, now);
            return None;
        }
        self.seen = now;
        self.percent = percent;
        if is_watched && let Some(time) = &mut self.since_mark {
            *time += gap;
        }
        if points == 0 {
            return None;
        }
        self.mark = percent;
        let time = self.since_mark.replace(Duration::ZERO)?;
        Some(Step { from, to, time })
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Record {
    draining: Rates,
    filling: Rates,
    /// The newest reading, to show while the device is away.
    last: Option<Charge>,
    /// After a restart, a new run begins.
    #[serde(skip)]
    run: Option<Run>,
    /// The estimate for the run.
    #[serde(skip)]
    time_left: Option<TimeLeft>,
}

impl Record {
    /// Returns whether a rate changed.
    fn observe(&mut self, percent: u8, trend: Option<Trend>, now: Instant) -> bool {
        let Some(trend) = trend else {
            self.run = None;
            self.time_left = None;
            return false;
        };
        let has_learned = self.learn(percent, trend, now);
        self.estimate(percent, trend);
        has_learned
    }

    fn learn(&mut self, percent: u8, trend: Trend, now: Instant) -> bool {
        let run = self
            .run
            .get_or_insert_with(|| Run::new(trend, percent, now));
        let Some(step) = run.advance(trend, percent, now) else {
            return false;
        };
        match trend {
            Trend::Draining => self.draining.add(step),
            Trend::Filling => self.filling.add(step),
        }
        true
    }

    fn estimate(&mut self, percent: u8, trend: Trend) {
        let time = match trend {
            Trend::Draining => self.draining.time_between(0, percent),
            Trend::Filling => self.filling.time_between(percent, Percentage::FULL.get()),
        };
        let newest = time.map(|time| TimeLeft { trend, time });
        let shown = self.time_left.filter(|shown| shown.trend == trend);
        self.time_left = match (shown, newest) {
            (Some(shown), Some(newest))
                if newest.time > shown.time
                    && newest.time <= shown.time + shown.time / TOLERANCE =>
            {
                Some(shown)
            }
            _ => newest,
        };
    }
}

/// How long until the battery is empty, or full if it is charging.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TimeLeft {
    trend: Trend,
    time: Duration,
}

impl fmt::Display for TimeLeft {
    /// Rounds to ten minutes, and to hours when there are many.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const MANY_HOURS: u64 = 5;
        let minutes = self.time.as_secs() / 60;
        let minutes = if minutes >= MANY_HOURS * 60 {
            (minutes + 30) / 60 * 60
        } else {
            ((minutes + 5) / 10).max(1) * 10
        };
        let time = match (minutes / 60, minutes % 60) {
            (0, minutes) => format!("{minutes}m"),
            (hours, 0) => format!("{hours}h"),
            (hours, minutes) => format!("{hours}h {minutes}m"),
        };
        match self.trend {
            Trend::Draining => write!(f, "~{time} left"),
            Trend::Filling => write!(f, "Full in {time}"),
        }
    }
}

/// What the app learned about each model, by its key.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(from = "BTreeMap<String, Record>")]
pub(crate) struct History(BTreeMap<&'static str, Record>);

impl From<BTreeMap<String, Record>> for History {
    /// Skips models that this version does not know.
    fn from(saved: BTreeMap<String, Record>) -> Self {
        let known = saved
            .into_iter()
            .filter_map(|(key, record)| Some((by_key(&key)?.key, record)));
        Self(known.collect())
    }
}

impl History {
    /// Pretends that the app measured how many minutes each of these models
    /// takes to drain and to fill by one point.
    #[cfg(any(test, debug_assertions))]
    pub(crate) fn with_rates(models: impl IntoIterator<Item = (&'static str, u32, u32)>) -> Self {
        let rates = |minutes| {
            let points = MAX_POINTS / 2;
            let seconds = minutes * 60 * points;
            Rates(BTreeMap::from([(0, Rate { seconds, points })]))
        };
        let models = models.into_iter().map(|(key, drain, fill)| {
            let record = Record {
                draining: rates(drain),
                filling: rates(fill),
                ..Record::default()
            };
            (key, record)
        });
        Self(models.collect())
    }

    /// Keeps the reading for when the device is away. Returns whether there is
    /// something new to save.
    pub(crate) fn remember(&mut self, device: &Device, reading: &Reading) -> bool {
        let Some(battery) = reading.lowest() else {
            return false;
        };
        let last = &mut self.0.entry(device.key).or_default().last;
        last.replace(battery.charge) != Some(battery.charge)
    }

    pub(crate) fn last(&self, device: &Device) -> Option<Charge> {
        self.0.get(device.key)?.last
    }

    /// Learns from a scan. Returns whether there is something new to save.
    pub(crate) fn observe(&mut self, device: &Device, reading: &Reading, now: Instant) -> bool {
        let Some((percent, trend)) = only_battery(reading) else {
            // Later, the only unit can be another one than before.
            if reading.units().len() > 1
                && let Some(record) = self.0.get_mut(device.key)
            {
                record.run = None;
                record.time_left = None;
            }
            return false;
        };
        self.0
            .entry(device.key)
            .or_default()
            .observe(percent, trend, now)
    }

    pub(crate) fn forget(&mut self, device: &Device) {
        self.0.remove(device.key);
    }

    /// The estimate from the last call to [`observe`](Self::observe), or `None`
    /// until the app has measured enough.
    pub(crate) fn time_left(&self, device: &Device, reading: &Reading) -> Option<TimeLeft> {
        only_battery(reading)?;
        self.0.get(device.key)?.time_left
    }
}

/// The percentage of the only connected unit. Nothing tells two units of a
/// model apart from scan to scan, so the app does not learn from them.
fn only_battery(reading: &Reading) -> Option<(u8, Option<Trend>)> {
    let [unit] = reading.units() else {
        return None;
    };
    let percent = unit.status.battery()?.charge.percentage()?;
    Some((percent.get(), unit.trend()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battery::{Battery, Charge, Level, Power};
    use crate::reading::{Connection, Status, Unit};

    const SCAN: Duration = Duration::from_secs(30);
    const MINUTE: Duration = Duration::from_mins(1);
    const HOUR: Duration = Duration::from_hours(1);

    fn device() -> &'static Device {
        by_key("inzone-h9-ii").unwrap()
    }

    fn unit(charge: Charge, power: Power) -> Unit {
        Unit {
            player: None,
            connection: Connection::Wireless,
            status: Status::Battery(Battery {
                charge,
                power: Some(power),
            }),
        }
    }

    fn reading(percent: u8, power: Power) -> Reading {
        let charge = Charge::Exact(Percentage::new(percent).unwrap());
        Reading::Scanned(vec![unit(charge, power)])
    }

    /// A headset whose clock and battery the test controls.
    struct Headset {
        history: History,
        now: Instant,
        reading: Reading,
    }

    impl Headset {
        fn new() -> Self {
            Self {
                history: History::default(),
                now: Instant::now(),
                reading: Reading::Checking,
            }
        }

        fn scan(&mut self, percent: u8, power: Power) -> bool {
            self.now += SCAN;
            self.reading = reading(percent, power);
            self.history.observe(device(), &self.reading, self.now)
        }

        /// Goes through the levels and stays at each for `time`.
        fn go(&mut self, levels: impl IntoIterator<Item = u8>, time: Duration, power: Power) {
            for percent in levels {
                for _ in 0..time.as_secs() / SCAN.as_secs() {
                    self.scan(percent, power);
                }
            }
        }

        fn draining(&self) -> Rate {
            self.history.0[device().key].draining.average()
        }

        fn time_left(&self) -> Option<String> {
            self.history
                .time_left(device(), &self.reading)
                .map(|time| time.to_string())
        }
    }

    #[test]
    fn use_predicts_the_time_left() {
        let mut headset = Headset::new();
        headset.go([90, 89, 88, 87], 24 * MINUTE, Power::NotCharging);
        // The first step only starts the clock, so two points are measured.
        assert_eq!(headset.time_left(), None);
        assert!(headset.scan(86, Power::NotCharging));
        assert!(!headset.scan(86, Power::NotCharging));
        // 86 points at 24 minutes each.
        assert_eq!(headset.time_left().unwrap(), "~34h left");
    }

    #[test]
    fn charging_has_a_speed_of_its_own() {
        let mut headset = Headset::new();
        headset.go(50..=60, 2 * MINUTE, Power::Charging);
        assert_eq!(headset.time_left().unwrap(), "Full in 1h 20m");
        headset.scan(60, Power::NotCharging);
        assert_eq!(headset.time_left(), None);
        headset.scan(100, Power::Full);
        assert_eq!(headset.time_left(), None);
    }

    #[test]
    fn time_switched_off_does_not_count() {
        let mut headset = Headset::new();
        headset.go([80, 79], 20 * MINUTE, Power::NotCharging);
        for percent in [78, 77, 76] {
            headset.go([percent], 10 * MINUTE, Power::NotCharging);
            headset.now += 14 * HOUR;
            headset.go([percent], 10 * MINUTE, Power::NotCharging);
        }
        headset.scan(75, Power::NotCharging);
        // Each night also hides the one interval that it interrupts.
        assert_eq!(headset.draining().points, 4);
        assert_eq!(headset.draining().seconds + 3 * 30, 4 * 20 * 60);
    }

    #[test]
    fn a_change_that_nobody_saw_is_not_measured() {
        let mut headset = Headset::new();
        headset.go([80, 79, 78], 20 * MINUTE, Power::NotCharging);
        let before = headset.draining();
        headset.now += 5 * HOUR;
        headset.go([60], 20 * MINUTE, Power::NotCharging);
        headset.scan(59, Power::NotCharging);
        assert_eq!(headset.draining(), before);
        // A jump between two scans is not use either.
        headset.scan(30, Power::NotCharging);
        assert_eq!(headset.draining(), before);
    }

    #[test]
    fn the_only_unit_can_be_another_one_than_before() {
        let mut headset = Headset::new();
        headset.go([80, 79, 78], 20 * MINUTE, Power::NotCharging);
        let before = headset.draining();
        let both = [78, 75].map(|percent| {
            let charge = Charge::Exact(Percentage::new(percent).unwrap());
            unit(charge, Power::NotCharging)
        });
        let now = headset.now + SCAN;
        let reading = Reading::Scanned(both.to_vec());
        headset.history.observe(device(), &reading, now);
        headset.now = now;
        headset.scan(75, Power::NotCharging);
        assert_eq!(headset.draining(), before);
    }

    #[test]
    fn a_wobbling_reading_counts_each_point_once() {
        let mut headset = Headset::new();
        headset.go([80, 79], 20 * MINUTE, Power::NotCharging);
        for percent in [78, 77, 76] {
            let wobble = [percent, percent + 1, percent];
            headset.go(wobble, 10 * MINUTE, Power::NotCharging);
        }
        headset.scan(75, Power::NotCharging);
        assert_eq!(headset.draining().points, 4);
        assert_eq!(headset.draining().seconds, (20 + 3 * 30) * 60);
    }

    #[test]
    fn an_estimate_follows_a_battery_that_ages() {
        let mut headset = Headset::new();
        for minutes in [30, 15, 15] {
            headset.go((20..=100).rev(), minutes * MINUTE, Power::NotCharging);
            headset.scan(100, Power::Full);
        }
        for rate in headset.history.0[device().key].draining.0.values() {
            assert!(rate.points <= MAX_POINTS);
            assert!(rate.seconds / rate.points < 20 * 60, "{rate:?}");
        }
    }

    #[test]
    fn devices_without_one_clear_percentage_are_skipped() {
        let mut history = History::default();
        let coarse = unit(Charge::Coarse(Level::Low), Power::OnBattery);
        let exact = unit(Charge::Exact(Percentage::FULL), Power::OnBattery);
        for reading in [
            Reading::Checking,
            Reading::Scanned(Vec::new()),
            Reading::Scanned(vec![exact, exact]),
            Reading::Scanned(vec![coarse]),
        ] {
            assert!(!history.observe(device(), &reading, Instant::now()));
            assert_eq!(history.time_left(device(), &reading), None);
        }
        assert!(history.0.is_empty());
    }

    #[test]
    fn an_estimate_does_not_go_up_and_down() {
        let mut headset = Headset::new();
        headset.go([90, 89, 88, 87], 20 * MINUTE, Power::NotCharging);
        headset.scan(86, Power::NotCharging);
        assert_eq!(headset.time_left().unwrap(), "~29h left");
        // A little slower than before would be 30 hours.
        headset.go([86], 30 * MINUTE, Power::NotCharging);
        headset.scan(85, Power::NotCharging);
        assert_eq!(headset.time_left().unwrap(), "~29h left");
        // Much slower means that the first estimate was wrong.
        headset.go([85, 84, 83], 60 * MINUTE, Power::NotCharging);
        headset.scan(82, Power::NotCharging);
        assert_eq!(headset.time_left().unwrap(), "~53h left");
    }

    #[test]
    fn the_last_reading_stays_while_the_device_is_away() {
        let mut history = History::default();
        let charge = |percent| Charge::Exact(Percentage::new(percent).unwrap());
        assert!(history.remember(device(), &reading(40, Power::NotCharging)));
        assert!(!history.remember(device(), &reading(40, Power::NotCharging)));
        assert!(!history.remember(device(), &Reading::Scanned(Vec::new())));
        assert_eq!(history.last(device()), Some(charge(40)));
    }

    #[test]
    fn each_tenth_of_the_battery_has_its_own_speed() {
        let mut headset = Headset::new();
        headset.go(0..80, MINUTE, Power::Charging);
        headset.go(80..=100, 4 * MINUTE, Power::Charging);
        headset.go([50], 4 * MINUTE, Power::Charging);
        // 30 points at one minute and 20 points at four.
        assert_eq!(headset.time_left().unwrap(), "Full in 1h 50m");
        headset.scan(90, Power::Charging);
        assert_eq!(headset.time_left().unwrap(), "Full in 40m");
    }

    #[test]
    fn a_large_step_counts_for_every_tenth_that_it_crosses() {
        assert!(tenths(85, 95).eq([(80, 5), (90, 5)]));
        assert!(tenths(0, 21).eq([(0, 10), (10, 10), (20, 1)]));
        assert!(tenths(99, 100).eq([(90, 1)]));
        assert!(tenths(50, 50).eq([]));
    }

    #[test]
    fn the_file_reads_back_and_unknown_models_are_skipped() {
        let mut history = History::with_rates([(device().key, 24, 1)]);
        history.remember(device(), &reading(40, Power::NotCharging));
        let text = serde_json::to_string(&history).unwrap();
        let text = text.replacen('{', r#"{"future-mouse":{},"#, 1);
        let mut history: History = serde_json::from_str(&text).unwrap();
        assert_eq!(history.0.len(), 1);
        let last = Charge::Exact(Percentage::new(40).unwrap());
        assert_eq!(history.last(device()), Some(last));
        // The first scan after a restart can already show an estimate.
        let reading = reading(50, Power::NotCharging);
        history.observe(device(), &reading, Instant::now());
        let time = history.time_left(device(), &reading).unwrap();
        assert_eq!(time.to_string(), "~20h left");
        history.forget(device());
        assert!(history.0.is_empty());
    }

    #[test]
    fn times_are_rounded() {
        for (minutes, text) in [
            (0, "10m"),
            (35, "40m"),
            (58, "1h"),
            (100, "1h 40m"),
            (5 * 60 + 31, "6h"),
            (41 * 60, "41h"),
        ] {
            let text_for = |trend| {
                let time = minutes * MINUTE;
                TimeLeft { trend, time }.to_string()
            };
            assert_eq!(text_for(Trend::Draining), format!("~{text} left"));
            assert_eq!(text_for(Trend::Filling), format!("Full in {text}"));
        }
    }
}
