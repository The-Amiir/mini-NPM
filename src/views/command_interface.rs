use std::io::{self, Write};
use crate::controllers::package_manager::PackageManager;
use crate::models::InstallType;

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

pub fn run(manager: &mut PackageManager) {
    loop {
        let input = match read_command() {
            Ok(Some(input)) => input,
            Ok(None) => {
                println!("\nGoodbye!");
                break;
            }
            Err(error) => {
                println!("{}", error);
                continue;
            }
        };

        if input.is_empty() {
            continue;
        }

        match parse_command(&input) {
            Ok(command) => {
                if !execute_command(command, manager) {
                    break;
                }
            }
            Err(error) => println!("Error: {}", error),
        }
    }
}

fn execute_command(
    command: Command,
    manager: &mut PackageManager,
) -> bool {
    match command {
        Command::Install(name) => {
            match manager.install(&name) {
                Ok(()) => println!("Package installed: {}", name),
                Err(error) => println!("Error: {}", error),
            }
        }

        Command::Remove(name) => {
            match manager.remove(&name) {
                Ok(()) => println!("Package removed: {}", name),
                Err(error) => println!("Error: {}", error),
            }
        }

        Command::List => {
            println!("Installed packages:");

            manager.installed_packages().for_each(|package| {
                let install_type = match package.install_type {
                    InstallType::Direct => "Direct",
                    InstallType::Dependency => "Dependency",
                };

                println!("{} ({})", package.name, install_type);
            });
        }

        Command::History => {
            println!("Command history:");

            manager.command_history().for_each(|command| {
                println!("{}", command);
            });
        }

        Command::Help => {
            println!("Available commands:");
            println!("install <package>");
            println!("remove <package>");
            println!("list");
            println!("history");
            println!("help");
            println!("exit");
            println!("quit");
        }

        Command::Exit => {
            println!("Goodbye!");
            return false;
        }
    }

    true
}