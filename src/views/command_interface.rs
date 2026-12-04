use std::io::{self, Write};

#[derive(Debug)]
pub enum Command {
    Install(String),
    Remove(String),
    List,
    History,
    Help,
    Exit,
}

pub fn parse_command(input: &str) -> Result<Command, String> {
    let mut parts = input.split_whitespace();

    let command = match parts.next() {
        Some(command) => command,
        None => return Err(String::from("Empty command")),
    };

    let argument = parts.next();

    if parts.next().is_some() {
        return Err(String::from("Too many arguments"));
    }

    match command {
        "install" => match argument {
            Some(name) => Ok(Command::Install(String::from(name))),
            None => Err(String::from("Usage: install <package>")),
        },

        "remove" => match argument {
            Some(name) => Ok(Command::Remove(String::from(name))),
            None => Err(String::from("Usage: remove <package>")),
        },

        "list" if argument.is_none() => Ok(Command::List),

        "history" if argument.is_none() => Ok(Command::History),

        "help" if argument.is_none() => Ok(Command::Help),

        "exit" | "quit" if argument.is_none() => Ok(Command::Exit),

        "list" | "history" | "help" | "exit" | "quit" => {
            Err(String::from("This command does not accept arguments"))
        }

        _ => Err(String::from("Unknown command")),
    }
}

pub fn read_command() -> Result<Option<String>, String> {
    print!("mini-npm> ");

    io::stdout()
        .flush()
        .map_err(|error| error.to_string())?;

    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(0) => Ok(None),
        Ok(_) => Ok(Some(input.trim().to_string())),
        Err(error) => Err(format!("Input error: {}", error)),
    }
}