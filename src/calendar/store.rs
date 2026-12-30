use std::env;
use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Event {
    pub id: u64,
    pub title: String,
    pub start: DateTime,
    pub end: DateTime,
    pub all_day: bool,
    pub location: String,
    pub notes: String,
}

impl Event {
    pub fn occurs_on(&self, date: Date) -> bool {
        self.start.date() <= date && self.end > midnight(date)
    }
}

pub(super) fn midnight(date: Date) -> DateTime {
    date.at(0, 0, 0, 0)
}

pub(super) fn path() -> io::Result<PathBuf> {
    let directory = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .ok_or_else(|| io::Error::other("No user data directory is available"))?;
    Ok(directory.join("kimoi/calendar.json"))
}

pub(super) fn load(path: &Path) -> io::Result<Vec<Event>> {
    match File::open(path) {
        Ok(file) => Ok(serde_json::from_reader(BufReader::new(file))?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

pub(super) fn save(path: &Path, events: &[Event]) -> io::Result<()> {
    let directory = path.parent().expect("calendar data directory");
    fs::create_dir_all(directory)?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer(temporary.as_file_mut(), events)?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_replaces_the_local_calendar() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("kimoi/calendar.json");
        assert!(load(&path).unwrap().is_empty());
        let date = Date::new(2026, 12, 30).unwrap();
        let event = Event {
            id: 1,
            title: "Planning".into(),
            start: midnight(date),
            end: midnight(date.tomorrow().unwrap()),
            all_day: true,
            location: "Studio".into(),
            notes: "Bring the drafts".into(),
        };
        save(&path, &[event]).unwrap();
        let events = load(&path).unwrap();
        assert_eq!(events[0].notes, "Bring the drafts");
        assert!(events[0].occurs_on(date));
        save(&path, &[]).unwrap();
        assert!(load(&path).unwrap().is_empty());
    }

    #[test]
    fn reads_and_preserves_saved_chrono_timestamps() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("calendar.json");
        let legacy = serde_json::json!([
            {
                "id": 1,
                "title": "Overnight",
                "start": "2026-12-30T23:45:00.123",
                "end": "2026-12-31T00:15:00",
                "all_day": false,
                "location": "",
                "notes": ""
            },
            {
                "id": 2,
                "title": "New Year",
                "start": "2026-12-31T00:00:00",
                "end": "2027-01-02T00:00:00",
                "all_day": true,
                "location": "",
                "notes": ""
            }
        ]);
        fs::write(&path, legacy.to_string()).unwrap();

        let events = load(&path).unwrap();
        let date = jiff::civil::date(2026, 12, 31);
        assert!(events[0].occurs_on(date));
        assert!(events[1].occurs_on(date.tomorrow().unwrap()));
        assert!(!events[1].occurs_on(jiff::civil::date(2027, 1, 2)));

        save(&path, &events).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved, legacy);
    }
}
