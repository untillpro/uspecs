//! The log of uspecsui: a file a day, `uspecsui.2026-11-30.log`, in `logs/` beside `state.json`, the last 7 kept, each line the time,
//! the process, the level, and the message, at most 5 MB a day; written as each line comes, so that the last lines before a crash, or
//! before the window closes the process, are in it; and its lines read back for the tab Output.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use time::{Date, Duration, OffsetDateTime, UtcOffset};
use tracing::{Event, Level, Subscriber};
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::util::SubscriberInitExt;

/// The files kept, a day each, and the most written in a day.
const KEPT: usize = 7;
const CAP: u64 = 5 * 1024 * 1024;

/// The offset of the local time, read once, before the threads of the window start.
static OFFSET: OnceLock<UtcOffset> = OnceLock::new();
/// When this run started, as its lines write the time; `this run` of Output takes its lines since then.
static STARTED: OnceLock<String> = OnceLock::new();

/// The folder of the log; none with no home folder.
pub fn dir() -> Option<PathBuf> {
    crate::state::dir().map(|dir| dir.join("logs"))
}

/// The time, as the lines of the log write it, in the local time of the machine, e.g. `2026-11-30 10:12:03.418`.
fn stamp(at: OffsetDateTime) -> String {
    let at = at.to_offset(*OFFSET.get_or_init(|| UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC)));
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}", at.year(), u8::from(at.month()), at.day(), at.hour(), at.minute(), at.second(), at.millisecond())
}

/// The time now, as the lines of the log write it.
pub fn now() -> String {
    stamp(OffsetDateTime::now_utc())
}

/// The time some seconds ago, as the lines of the log write it.
pub fn ago(seconds: i64) -> String {
    stamp(OffsetDateTime::now_utc() - Duration::seconds(seconds))
}

/// When this run started, as its lines write the time.
pub fn started() -> &'static str {
    STARTED.get().map_or("", String::as_str)
}

/// Starts the log: the lines of uspecsui and of its page from `info`, or `debug` when verbose, and those of Dioxus and the crates
/// under it from `warn`, or `info`; and a panic, written with its backtrace before the window goes. With no folder for it, nothing is
/// written.
pub fn init(verbose: bool) {
    let _ = STARTED.set(now());
    let Some(dir) = dir() else { return };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    prune(&dir);
    let Ok(appender) = RollingFileAppender::builder().rotation(Rotation::DAILY).filename_prefix("uspecsui").filename_suffix("log").max_log_files(KEPT).build(&dir) else {
        return;
    };
    // What today's file holds already, from the runs before this one, counts towards its cap
    let today = OffsetDateTime::now_utc().date();
    let written = std::fs::metadata(dir.join(file_name(today))).map_or(0, |meta| meta.len());
    let (own, others) = if verbose { (Level::DEBUG, Level::INFO) } else { (Level::INFO, Level::WARN) };
    let targets = Targets::new().with_target("uspecsui", own).with_target("page", own).with_default(others);
    let layer = tracing_subscriber::fmt::layer().event_format(LineFormat).with_writer(Mutex::new(Capped { inner: appender, day: today, written, full: false }));
    if tracing_subscriber::registry().with(layer).with(targets).try_init().is_err() {
        return;
    }
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!("panic: {info}\n{}", std::backtrace::Backtrace::force_capture());
        default(info);
    }));
}

/// The file of a day, as the rolling appender names it, by the day in UTC.
fn file_name(day: Date) -> String {
    format!("uspecsui.{:04}-{:02}-{:02}.log", day.year(), u8::from(day.month()), day.day())
}

/// The files of the log, the oldest first.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with("uspecsui.") && name.ends_with(".log")))
        .collect();
    found.sort();
    found
}

/// The files of the days before the last 7 deleted, at the start, as the appender deletes them when a day turns.
fn prune(dir: &Path) {
    let found = files(dir);
    for old in found.iter().take(found.len().saturating_sub(KEPT)) {
        let _ = std::fs::remove_file(old);
    }
}

/// A line of the log: `2026-11-30 10:12:03.418  pid 15204  INFO   read crm: 134 files in 13 ms`; the target of an event of another
/// crate after it, so that the lines of Dioxus tell themselves apart.
struct LineFormat;

impl<S, N> FormatEvent<S, N> for LineFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(&self, ctx: &FmtContext<'_, S, N>, mut writer: Writer<'_>, event: &Event<'_>) -> std::fmt::Result {
        let level = event.metadata().level().to_string();
        write!(writer, "{}  pid {}  {level:<5}  ", now(), std::process::id())?;
        ctx.field_format().format_fields(writer.by_ref(), event)?;
        let target = event.metadata().target();
        if !target.starts_with("uspecsui") && target != "page" {
            write!(writer, "  ({target})")?;
        }
        writeln!(writer)
    }
}

/// The file of the day, which takes no more than its cap: past it, one line says so, and the rest of the day is not written.
struct Capped {
    inner: RollingFileAppender,
    day: Date,
    written: u64,
    full: bool,
}

impl Write for Capped {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let today = OffsetDateTime::now_utc().date();
        if today != self.day {
            (self.day, self.written, self.full) = (today, 0, false);
        }
        if self.written + buf.len() as u64 > CAP {
            if !self.full {
                self.full = true;
                let line = format!("{}  pid {}  WARN   the log of today has its 5 MB, and nothing more of today is written\n", now(), std::process::id());
                self.inner.write_all(line.as_bytes())?;
            }
            return Ok(buf.len());
        }
        self.inner.write_all(buf)?;
        self.written += buf.len() as u64;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// A line of the log, read back: its time, its process, its level, and its message, with the lines after it that have no time of their
/// own, such as a backtrace.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub time: String,
    pub pid: u32,
    pub level: String,
    pub message: String,
}

impl Entry {
    /// The line as the file writes it.
    pub fn line(&self) -> String {
        format!("{}  pid {}  {:<5}  {}", self.time, self.pid, self.level, self.message)
    }
}

/// The lines of the log written since a time, as the lines write it, the oldest first; the files of the day before it are read too,
/// since a file holds a day in UTC.
pub fn entries(since: &str) -> Vec<Entry> {
    let Some(dir) = dir() else { return Vec::new() };
    let first = since.get(..10).map(|day| format!("uspecsui.{day}.log")).unwrap_or_default();
    let mut found: Vec<Entry> = Vec::new();
    for file in files(&dir) {
        let name = file.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_string();
        // A file of a day before the day before `since` holds nothing since then
        if !first.is_empty() && name.as_str() < day_before(&first).as_str() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        for line in text.lines() {
            match parse(line) {
                Some(entry) => found.push(entry),
                None => {
                    if let Some(last) = found.last_mut() {
                        last.message.push('\n');
                        last.message.push_str(line);
                    }
                }
            }
        }
    }
    found.retain(|entry| entry.time.as_str() >= since);
    found
}

/// The name of the file of the day before that of a file, so that a line written before midnight in UTC, after it in the local time, is
/// found.
fn day_before(name: &str) -> String {
    let day = name.trim_start_matches("uspecsui.").trim_end_matches(".log");
    let mut parts = day.split('-').map(|part| part.parse::<i32>().ok());
    let date = match (parts.next().flatten(), parts.next().flatten(), parts.next().flatten()) {
        (Some(year), Some(month), Some(day)) => time::Month::try_from(month as u8).ok().and_then(|month| Date::from_calendar_date(year, month, day as u8).ok()),
        _ => None,
    };
    date.and_then(|date| date.previous_day()).map_or_else(String::new, file_name)
}

/// A line of the log as its parts; none for a line with no time of its own.
fn parse(line: &str) -> Option<Entry> {
    let time = line.get(..23)?;
    if !time.bytes().enumerate().all(|(at, byte)| match at {
        4 | 7 => byte == b'-',
        10 => byte == b' ',
        13 | 16 => byte == b':',
        19 => byte == b'.',
        _ => byte.is_ascii_digit(),
    }) {
        return None;
    }
    let rest = line.get(23..)?.trim_start().strip_prefix("pid ")?;
    let (pid, rest) = rest.split_once(' ')?;
    let rest = rest.trim_start();
    let (level, message) = rest.split_once(' ').unwrap_or((rest, ""));
    Some(Entry { time: time.to_string(), pid: pid.parse().ok()?, level: level.to_string(), message: message.trim_start().to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        let entry = parse("2026-11-30 10:12:03.418  pid 15204  INFO   read crm: 134 files in 13 ms").expect("a line");
        assert_eq!(entry, Entry { time: "2026-11-30 10:12:03.418".into(), pid: 15204, level: "INFO".into(), message: "read crm: 134 files in 13 ms".into() });
        assert_eq!(entry.line(), "2026-11-30 10:12:03.418  pid 15204  INFO   read crm: 134 files in 13 ms");
        assert_eq!(parse("   0: std::backtrace::Backtrace::create"), None);
        assert_eq!(day_before("uspecsui.2026-12-01.log"), "uspecsui.2026-11-30.log");
        assert_eq!(day_before("uspecsui.2026-01-01.log"), "uspecsui.2025-12-31.log");
    }
}
