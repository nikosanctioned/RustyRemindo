use std::env;
use std::path::PathBuf;
use std::process;

use rusty_remindo::ReminderStore;

const DEFAULT_DB_FILE: &str = "reminders.db";

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return Ok(());
    }

    let command = args.remove(0);
    let db_path = db_path();
    let mut store =
        ReminderStore::load(&db_path).map_err(|err| format!("Failed to load reminders: {err}"))?;

    match command.as_str() {
        "add" => {
            let (text, due) = parse_add_args(&args)?;
            let id = store.add(text, due);
            store
                .save(&db_path)
                .map_err(|err| format!("Failed to save reminders: {err}"))?;
            println!("Added reminder #{id}.");
        }
        "list" => {
            let show_all = match args.as_slice() {
                [] => false,
                [flag] if flag == "--all" => true,
                _ => return Err("Usage: rusty-remindo list [--all]".to_string()),
            };
            print_list(&store, show_all);
        }
        "done" => {
            let id = parse_id_arg(&args, "Usage: rusty-remindo done <id>")?;
            store.mark_done(id).map_err(|err| err.to_string())?;
            store
                .save(&db_path)
                .map_err(|err| format!("Failed to save reminders: {err}"))?;
            println!("Marked reminder #{id} as done.");
        }
        "delete" => {
            let id = parse_id_arg(&args, "Usage: rusty-remindo delete <id>")?;
            store.delete(id).map_err(|err| err.to_string())?;
            store
                .save(&db_path)
                .map_err(|err| format!("Failed to save reminders: {err}"))?;
            println!("Deleted reminder #{id}.");
        }
        "help" | "--help" | "-h" => {
            print_help();
        }
        _ => {
            return Err(format!(
                "Unknown command: '{command}'. Run 'rusty-remindo help' for usage."
            ));
        }
    }

    Ok(())
}

fn db_path() -> PathBuf {
    match env::var("REMINDO_DB") {
        Ok(path) => PathBuf::from(path),
        Err(_) => PathBuf::from(DEFAULT_DB_FILE),
    }
}

fn parse_add_args(args: &[String]) -> Result<(String, Option<String>), String> {
    if args.is_empty() {
        return Err("Usage: rusty-remindo add <text> [--due YYYY-MM-DD]".to_string());
    }

    let mut due = None;
    let mut text_parts = Vec::new();
    let mut index = 0;

    while index < args.len() {
        let current = &args[index];
        if current == "--due" || current == "-d" {
            index += 1;
            if index >= args.len() {
                return Err("Missing value for --due. Expected format YYYY-MM-DD.".to_string());
            }
            let due_value = args[index].clone();
            validate_due(&due_value)?;
            due = Some(due_value);
        } else {
            text_parts.push(current.clone());
        }
        index += 1;
    }

    let text = text_parts.join(" ").trim().to_string();
    if text.is_empty() {
        return Err("Reminder text cannot be empty.".to_string());
    }

    Ok((text, due))
}

fn validate_due(value: &str) -> Result<(), String> {
    if value.len() != 10 {
        return Err("Due date must be in format YYYY-MM-DD.".to_string());
    }

    let bytes = value.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return Err("Due date must be in format YYYY-MM-DD.".to_string());
    }

    let year = &value[0..4];
    let month = &value[5..7];
    let day = &value[8..10];

    if !year.chars().all(|c| c.is_ascii_digit())
        || !month.chars().all(|c| c.is_ascii_digit())
        || !day.chars().all(|c| c.is_ascii_digit())
    {
        return Err("Due date must be in format YYYY-MM-DD.".to_string());
    }

    let month: u32 = month
        .parse()
        .map_err(|_| "Invalid month in due date.".to_string())?;
    let day: u32 = day
        .parse()
        .map_err(|_| "Invalid day in due date.".to_string())?;

    if !(1..=12).contains(&month) {
        return Err("Month in due date must be from 01 to 12.".to_string());
    }
    if !(1..=31).contains(&day) {
        return Err("Day in due date must be from 01 to 31.".to_string());
    }

    Ok(())
}

fn parse_id_arg(args: &[String], usage: &str) -> Result<u64, String> {
    if args.len() != 1 {
        return Err(usage.to_string());
    }

    args[0]
        .parse::<u64>()
        .map_err(|_| "Reminder id must be a positive number.".to_string())
}

fn print_list(store: &ReminderStore, show_all: bool) {
    let reminders: Vec<_> = store
        .reminders()
        .iter()
        .filter(|reminder| show_all || !reminder.done)
        .collect();

    if reminders.is_empty() {
        if show_all {
            println!("No reminders.");
        } else {
            println!("No pending reminders.");
        }
        return;
    }

    for reminder in reminders {
        let status = if reminder.done { "x" } else { " " };
        if let Some(due) = &reminder.due {
            println!("[{status}] #{} {} (due: {due})", reminder.id, reminder.text);
        } else {
            println!("[{status}] #{} {}", reminder.id, reminder.text);
        }
    }
}

fn print_help() {
    println!("RustyRemindo - simple CLI reminder app");
    println!();
    println!("Usage:");
    println!("  rusty-remindo add <text> [--due YYYY-MM-DD]");
    println!("  rusty-remindo list [--all]");
    println!("  rusty-remindo done <id>");
    println!("  rusty-remindo delete <id>");
    println!("  rusty-remindo help");
    println!();
    println!("Environment:");
    println!("  REMINDO_DB=path/to/file   Override storage file (default: reminders.db)");
}
