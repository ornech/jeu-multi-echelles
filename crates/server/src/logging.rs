//! Terminal diagnostics, separate from the world's FactLog.

use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Off,
    Error,
    Info,
    Debug,
}

#[derive(Clone, Copy, Debug)]
pub enum Category {
    Network,
    Auth,
    Query,
    IntentReceived,
    FactEmitted,
    World,
}

impl Category {
    const fn name(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Auth => "auth",
            Self::Query => "query",
            Self::IntentReceived => "intent-received",
            Self::FactEmitted => "fact-emitted",
            Self::World => "world",
        }
    }

    const ALL: [Self; 6] = [
        Self::Network,
        Self::Auth,
        Self::Query,
        Self::IntentReceived,
        Self::FactEmitted,
        Self::World,
    ];
}

#[derive(Clone, Copy, Debug)]
enum Selector {
    All,
    Errors,
    Category(Category),
}

#[derive(Clone, Debug)]
pub struct LogSetting(Vec<Selector>, Level);

impl FromStr for LogSetting {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "type=debug" {
            return Ok(Self(vec![Selector::All], Level::Debug));
        }
        let value = value
            .strip_prefix("type=")
            .ok_or("expected type=NAME[,NAME...][,level=LEVEL]")?;
        let (names, level) = value.split_once(",level=").unwrap_or((value, "debug"));
        let selectors = names.split(',').map(|name| match name {
            "all" => Ok(Selector::All),
            "error" => Ok(Selector::Errors),
            _ => Category::ALL.into_iter().find(|item| item.name() == name)
                .map(Selector::Category)
                .ok_or("unknown log type (all, error, network, auth, query, intent-received, fact-emitted, world)"),
        }).collect::<Result<Vec<_>, _>>()?;
        let level = match level {
            "off" => Level::Off,
            "error" => Level::Error,
            "info" => Level::Info,
            "debug" => Level::Debug,
            _ => return Err("unknown level (off, error, info, debug)"),
        };
        Ok(Self(selectors, level))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Logs([Level; Category::ALL.len()]);

impl Default for Logs {
    fn default() -> Self {
        Self([
            Level::Info,
            Level::Info,
            Level::Info,
            Level::Off,
            Level::Off,
            Level::Info,
        ])
    }
}

impl Logs {
    pub fn from_settings(settings: Vec<LogSetting>) -> Self {
        let mut logs = Self::default();
        for LogSetting(selectors, level) in settings {
            for selector in selectors {
                match selector {
                    Selector::All => logs.0.fill(level),
                    Selector::Errors => {
                        for threshold in &mut logs.0 {
                            *threshold = (*threshold).max(level.min(Level::Error));
                        }
                    }
                    Selector::Category(category) => logs.0[category as usize] = level,
                }
            }
        }
        logs
    }

    pub fn enabled(self, category: Category, level: Level) -> bool {
        level != Level::Off && self.0[category as usize] >= level
    }

    pub fn write(self, category: Category, level: Level, message: std::fmt::Arguments<'_>) {
        if self.enabled(category, level) {
            eprintln!("[{}] {} {message}", category.name(), clock_utc());
        }
    }
}

/// Wall-clock time of day in UTC to the millisecond (`HH:MM:SS.mmm`), so that a server line can
/// be compared with the client's player traces. Logging only: never read by the simulation.
fn clock_utc() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = now.as_secs() % 86_400;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60,
        now.subsec_millis()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_filters_are_independent_and_the_last_setting_wins() {
        let logs = Logs::from_settings(
            [
                "type=all",
                "type=network,level=off",
                "type=fact-emitted,level=info",
                "type=auth,level=error",
            ]
            .map(|setting| setting.parse().unwrap())
            .to_vec(),
        );
        assert!(logs.enabled(Category::Auth, Level::Error));
        assert!(!logs.enabled(Category::Auth, Level::Info));
        assert!(!logs.enabled(Category::Network, Level::Error));
        assert!(logs.enabled(Category::FactEmitted, Level::Info));
        assert!(!logs.enabled(Category::FactEmitted, Level::Debug));
        assert!(logs.enabled(Category::Query, Level::Debug));
        assert!("type=auth,level=loud".parse::<LogSetting>().is_err());
        assert!("type=unknown".parse::<LogSetting>().is_err());
    }

    #[test]
    fn the_clock_reads_hours_minutes_seconds_and_milliseconds() {
        let clock = clock_utc();
        let bytes = clock.as_bytes();
        assert_eq!(bytes.len(), 12, "{clock}");
        assert!(
            [2, 5].iter().all(|&i| bytes[i] == b':') && bytes[8] == b'.',
            "{clock}"
        );
    }

    #[test]
    fn one_option_accepts_several_log_types() {
        let logs = Logs::from_settings(
            ["type=all,level=off", "type=auth,error"]
                .map(|setting| setting.parse().unwrap())
                .to_vec(),
        );
        assert!(logs.enabled(Category::Auth, Level::Debug));
        assert!(logs.enabled(Category::Network, Level::Error));
        assert!(!logs.enabled(Category::Network, Level::Info));
        assert!("type=auth,".parse::<LogSetting>().is_err());
    }

    #[test]
    fn debug_enables_every_log_type_at_full_detail() {
        let logs = Logs::from_settings(
            ["type=all,level=off", "type=debug"]
                .map(|setting| setting.parse().unwrap())
                .to_vec(),
        );
        assert!(
            Category::ALL
                .into_iter()
                .all(|category| logs.enabled(category, Level::Debug))
        );
    }
}
