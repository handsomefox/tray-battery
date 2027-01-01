//! Learns how fast each battery drains and fills, to estimate the time left.
//!
//! Only time in which the app saw the device counts, so an estimate is hours of
//! use. The app keeps two rates and the last reading for each model, and no log
//! of when a device was used. The file has a line for each model: its key, the
//! seconds and the points of draining, the seconds and the points of filling,
//! and the last reading.

use std::collections::BTreeMap;
use std::fmt;
use std::time::{Duration, Instant};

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
/// How many percentage points to measure before the first estimate.
const MIN_POINTS: u32 = 3;
/// Above this many points, the older ones fade. That way, an estimate follows
/// a battery that ages.
const MAX_POINTS: u32 = 100;
/// An estimate stays as it is until a new one is lower, or higher by more than
/// one part in this many. Otherwise, it would go up and down with every step.
const TOLERANCE: u32 = 4;

/// The time that a number of percentage points took.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Rate {
    time: Duration,
    points: u32,
}

impl Rate {
    fn add(&mut self, time: Duration, points: u8) {
        self.time += time;
        self.points += u32::from(points);
        if self.points > MAX_POINTS {
            let kept = self.points / 2;
            self.time = self.time * kept / self.points;
            self.points = kept;
        }
    }

    fn time_for(self, points: u8) -> Option<Duration> {
        (self.points >= MIN_POINTS).then(|| self.time * u32::from(points) / self.points)
    }

    fn parse(seconds: &str, points: &str) -> Option<Self> {
        let seconds: u32 = seconds.parse().ok()?;
        let points = points.parse().ok().filter(|points| *points <= MAX_POINTS)?;
        Some(Self {
            time: Duration::from_secs(seconds.into()),
            points,
        })
    }
}

impl fmt::Display for Rate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.time.as_secs(), self.points)
    }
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

    /// Takes the next reading. Returns how long the battery took for how many
    /// points, if this reading finished a step that the app saw all of.
    fn advance(&mut self, trend: Trend, percent: u8, now: Instant) -> Option<(Duration, u8)> {
        let gap = now.saturating_duration_since(self.seen);
        let is_watched = gap <= MAX_GAP;
        let (from, to) = match trend {
            Trend::Draining => (percent, self.mark),
            Trend::Filling => (self.mark, percent),
        };
        let step = to.saturating_sub(from);
        let continues = trend == self.trend
            // A device that was off comes back unchanged.
            && (is_watched || percent == self.percent)
            && step <= MAX_STEP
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
        if step == 0 {
            return None;
        }
        self.mark = percent;
        let time = self.since_mark.replace(Duration::ZERO)?;
        Some((time, step))
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Record {
    drain: Rate,
    fill: Rate,
    /// The newest reading, to show while the device is away.
    last: Option<Charge>,
    /// Not saved. After a restart, a new run begins.
    run: Option<Run>,
    /// The estimate for the run.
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
        let Some((time, points)) = run.advance(trend, percent, now) else {
            return false;
        };
        match trend {
            Trend::Draining => self.drain.add(time, points),
            Trend::Filling => self.fill.add(time, points),
        }
        true
    }

    fn estimate(&mut self, percent: u8, trend: Trend) {
        let time = match trend {
            Trend::Draining => self.drain.time_for(percent),
            Trend::Filling => self.fill.time_for(Percentage::FULL.get() - percent),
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

    fn parse(line: &str) -> Option<(&'static str, Self)> {
        let words: Vec<&str> = line.split_whitespace().collect();
        // Version 0.8 did not save the last reading.
        let ([key, drain_time, drained, fill_time, filled]
        | [key, drain_time, drained, fill_time, filled, _]) = words[..]
        else {
            return None;
        };
        let record = Self {
            drain: Rate::parse(drain_time, drained)?,
            fill: Rate::parse(fill_time, filled)?,
            last: words.get(5).and_then(|word| Charge::parse(word)),
            ..Self::default()
        };
        Some((by_key(key)?.key, record))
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
#[derive(Debug, Default)]
pub(crate) struct History(BTreeMap<&'static str, Record>);

impl History {
    /// Reads the saved text and skips lines that it cannot use.
    pub(crate) fn parse(text: &str) -> Self {
        Self(text.lines().filter_map(Record::parse).collect())
    }

    pub(crate) fn to_text(&self) -> String {
        let mut text = String::new();
        for (key, record) in &self.0 {
            text.extend([key, " ", &record.drain.to_string()]);
            text.extend([" ", &record.fill.to_string()]);
            if let Some(last) = record.last {
                text.extend([" ", &last.to_string()]);
            }
            text.push('\n');
        }
        text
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

        fn drain(&self) -> Rate {
            self.history.0[device().key].drain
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
        assert_eq!(headset.drain().points, 4);
        assert_eq!(headset.drain().time + 3 * SCAN, 4 * 20 * MINUTE);
    }

    #[test]
    fn a_change_that_nobody_saw_is_not_measured() {
        let mut headset = Headset::new();
        headset.go([80, 79, 78], 20 * MINUTE, Power::NotCharging);
        let before = headset.drain();
        headset.now += 5 * HOUR;
        headset.go([60], 20 * MINUTE, Power::NotCharging);
        headset.scan(59, Power::NotCharging);
        assert_eq!(headset.drain(), before);
        // A jump between two scans is not use either.
        headset.scan(30, Power::NotCharging);
        assert_eq!(headset.drain(), before);
    }

    #[test]
    fn the_only_unit_can_be_another_one_than_before() {
        let mut headset = Headset::new();
        headset.go([80, 79, 78], 20 * MINUTE, Power::NotCharging);
        let before = headset.drain();
        let both = [78, 75].map(|percent| {
            let charge = Charge::Exact(Percentage::new(percent).unwrap());
            unit(charge, Power::NotCharging)
        });
        let now = headset.now + SCAN;
        let reading = Reading::Scanned(both.to_vec());
        headset.history.observe(device(), &reading, now);
        headset.now = now;
        headset.scan(75, Power::NotCharging);
        assert_eq!(headset.drain(), before);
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
        assert_eq!(headset.drain().points, 4);
        assert_eq!(headset.drain().time, (20 + 3 * 30) * MINUTE);
    }

    #[test]
    fn an_estimate_follows_a_battery_that_ages() {
        let mut headset = Headset::new();
        for minutes in [30, 15, 15] {
            headset.go((20..=100).rev(), minutes * MINUTE, Power::NotCharging);
            headset.scan(100, Power::Full);
        }
        let rate = headset.drain();
        assert!(rate.points <= MAX_POINTS);
        assert!(rate.time / rate.points < 18 * MINUTE, "{rate:?}");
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
        assert_eq!(history.to_text(), "");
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
        let loaded = History::parse(&history.to_text());
        assert_eq!(loaded.last(device()), Some(charge(40)));
    }

    #[test]
    fn the_file_reads_back_and_bad_lines_are_skipped() {
        let old = "inzone-h9-ii 72000 50 0 0\n";
        let mut history = History::parse(&format!(
            "future-mouse 1 2 3 4\nviper-v3-pro 1 2\nviper-v3-pro 1 101 3 4\n\
             viper-v3-pro 99999999999 2 3 4\n{old}"
        ));
        assert_eq!(history.to_text(), old);
        // The first scan after a restart can already show an estimate.
        let reading = reading(50, Power::NotCharging);
        history.observe(device(), &reading, Instant::now());
        let time = history.time_left(device(), &reading).unwrap();
        assert_eq!(time.to_string(), "~20h left");
        history.forget(device());
        assert_eq!(history.to_text(), "");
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
