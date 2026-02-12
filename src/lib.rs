use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reminder {
    pub id: u64,
    pub text: String,
    pub due: Option<String>,
    pub done: bool,
    pub created_at_unix: u64,
    pub completed_at_unix: Option<u64>,
}

#[derive(Debug, Default)]
pub struct ReminderStore {
    next_id: u64,
    reminders: Vec<Reminder>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReminderError {
    NotFound(u64),
    AlreadyDone(u64),
    Parse(String),
}

impl fmt::Display for ReminderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReminderError::NotFound(id) => write!(f, "Reminder #{id} does not exist."),
            ReminderError::AlreadyDone(id) => write!(f, "Reminder #{id} is already marked done."),
            ReminderError::Parse(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for ReminderError {}

impl ReminderStore {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            reminders: Vec::new(),
        }
    }

    pub fn reminders(&self) -> &[Reminder] {
        &self.reminders
    }

    pub fn add(&mut self, text: String, due: Option<String>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        self.reminders.push(Reminder {
            id,
            text,
            due,
            done: false,
            created_at_unix: now_unix(),
            completed_at_unix: None,
        });

        id
    }

    pub fn mark_done(&mut self, id: u64) -> Result<(), ReminderError> {
        let reminder = self
            .reminders
            .iter_mut()
            .find(|reminder| reminder.id == id)
            .ok_or(ReminderError::NotFound(id))?;

        if reminder.done {
            return Err(ReminderError::AlreadyDone(id));
        }

        reminder.done = true;
        reminder.completed_at_unix = Some(now_unix());
        Ok(())
    }

    pub fn delete(&mut self, id: u64) -> Result<(), ReminderError> {
        let before = self.reminders.len();
        self.reminders.retain(|reminder| reminder.id != id);

        if self.reminders.len() == before {
            return Err(ReminderError::NotFound(id));
        }

        Ok(())
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        if !path.exists() {
            return Ok(Self::new());
        }

        let content = fs::read_to_string(path)?;
        Self::from_string(&content).map_err(io::Error::other)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let content = self.to_string();
        let tmp_path = path.with_extension("tmp");
        fs::write(&tmp_path, content)?;
        fs::rename(tmp_path, path)?;
        Ok(())
    }

    fn from_string(content: &str) -> Result<Self, ReminderError> {
        let mut store = Self::new();

        for (index, line) in content.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }

            let parts: Vec<&str> = line.split('\t').collect();
            if parts.is_empty() {
                continue;
            }

            match parts[0] {
                "next_id" => {
                    if parts.len() != 2 {
                        return Err(ReminderError::Parse(format!(
                            "Invalid next_id at line {}.",
                            index + 1
                        )));
                    }
                    store.next_id = parse_u64(parts[1], index + 1, "next_id")?;
                }
                "reminder" => {
                    if parts.len() != 7 {
                        return Err(ReminderError::Parse(format!(
                            "Invalid reminder record at line {}.",
                            index + 1
                        )));
                    }

                    let id = parse_u64(parts[1], index + 1, "id")?;
                    let done = parse_bool(parts[2], index + 1, "done")?;
                    let created_at_unix = parse_u64(parts[3], index + 1, "created_at_unix")?;
                    let completed_at_unix =
                        parse_optional_u64(parts[4], index + 1, "completed_at_unix")?;
                    let due = parse_optional_string(parts[5]);
                    let text = unescape(parts[6]);

                    store.reminders.push(Reminder {
                        id,
                        text,
                        due,
                        done,
                        created_at_unix,
                        completed_at_unix,
                    });
                }
                _ => {
                    return Err(ReminderError::Parse(format!(
                        "Unknown record type '{}' at line {}.",
                        parts[0],
                        index + 1
                    )));
                }
            }
        }

        if store.next_id == 0 {
            store.next_id = store
                .reminders
                .iter()
                .map(|reminder| reminder.id)
                .max()
                .unwrap_or(0)
                + 1;
        }

        Ok(store)
    }

    fn to_string(&self) -> String {
        let mut lines = Vec::new();
        lines.push(format!("next_id\t{}", self.next_id));

        for reminder in &self.reminders {
            let due = reminder.due.as_deref().map(escape).unwrap_or_default();
            let completed = reminder
                .completed_at_unix
                .map(|value| value.to_string())
                .unwrap_or_default();

            lines.push(format!(
                "reminder\t{}\t{}\t{}\t{}\t{}\t{}",
                reminder.id,
                reminder.done,
                reminder.created_at_unix,
                completed,
                due,
                escape(&reminder.text)
            ));
        }

        lines.join("\n")
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn parse_u64(value: &str, line: usize, field: &str) -> Result<u64, ReminderError> {
    value.parse::<u64>().map_err(|_| {
        ReminderError::Parse(format!(
            "Invalid value for {field} at line {line}: '{value}'."
        ))
    })
}

fn parse_bool(value: &str, line: usize, field: &str) -> Result<bool, ReminderError> {
    value.parse::<bool>().map_err(|_| {
        ReminderError::Parse(format!(
            "Invalid value for {field} at line {line}: '{value}'."
        ))
    })
}

fn parse_optional_u64(value: &str, line: usize, field: &str) -> Result<Option<u64>, ReminderError> {
    if value.is_empty() {
        return Ok(None);
    }

    parse_u64(value, line, field).map(Some)
}

fn parse_optional_string(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(unescape(value))
    }
}

fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn unescape(value: &str) -> String {
    let mut result = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch != '\\' {
            result.push(ch);
            continue;
        }

        match chars.next() {
            Some('t') => result.push('\t'),
            Some('n') => result.push('\n'),
            Some('r') => result.push('\r'),
            Some('\\') => result.push('\\'),
            Some(other) => {
                result.push('\\');
                result.push(other);
            }
            None => result.push('\\'),
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_done_delete_flow() {
        let mut store = ReminderStore::new();
        let id = store.add("Buy milk".to_string(), Some("2026-02-20".to_string()));
        assert_eq!(id, 1);
        assert_eq!(store.reminders().len(), 1);
        assert!(!store.reminders()[0].done);

        store.mark_done(id).expect("mark_done should work");
        assert!(store.reminders()[0].done);

        store.delete(id).expect("delete should work");
        assert!(store.reminders().is_empty());
    }

    #[test]
    fn serialize_and_parse_roundtrip() {
        let mut store = ReminderStore::new();
        store.add("Line1\nLine2".to_string(), Some("2026-03-01".to_string()));
        store.add("No due date".to_string(), None);
        store.mark_done(2).expect("mark done");

        let encoded = store.to_string();
        let parsed = ReminderStore::from_string(&encoded).expect("parse should work");

        assert_eq!(store.next_id, parsed.next_id);
        assert_eq!(store.reminders(), parsed.reminders());
    }

    #[test]
    fn parse_invalid_line() {
        let content = "reminder\t1\ttrue";
        let result = ReminderStore::from_string(content);
        assert!(result.is_err());
    }
}
