use std::io::{self, Write};
use crate::controllers::package_manager::PackageManager;
use crate::models::{InstallType, InstalledPackage};
use crate::errors::PackageError;

#[derive(Debug)]
pub enum Command {
    Install(String),
    Remove(String),
    List,
    History,
    Help,
    Exit,
}

pub fn parse_command(input: &str) -> Result<Command, PackageError> {
    let mut parts = input.split_whitespace();

    let command = match parts.next() {
        Some(command) => command,
        None => return Err(PackageError::InvalidCommand(
            String::from("Empty Command")
        )),
    };

    let argument = parts.next();

    if parts.next().is_some() {
        return Err(PackageError::InvalidCommand(
            String::from("Too Many Arguments")
        ));
    }

    match command {
        "install" => match argument {
            Some(name) => Ok(Command::Install(String::from(name))),
            None => Err(PackageError::InvalidCommand(
                String::from("Usage: install <package>")
            )),
        },

        "remove" => match argument {
            Some(name) => Ok(Command::Remove(String::from(name))),
            None => Err(PackageError::InvalidCommand(
                String::from("Usage: remove <package>")
            )),
        },

        "list" if argument.is_none() => Ok(Command::List),

        "history" if argument.is_none() => Ok(Command::History),

        "help" if argument.is_none() => Ok(Command::Help),

        "exit" | "quit" if argument.is_none() => Ok(Command::Exit),

        "list" | "history" | "help" | "exit" | "quit" => {
            Err(PackageError::InvalidCommand(
                String::from("This command does not accept arguments")
            ))
        }

        _ => Err(PackageError::InvalidCommand(
                String::from("Unknown command")
            )),
    }
}

pub fn read_command() -> Result<Option<String>, PackageError> {
    print!("mini-npm> ");

    io::stdout()
        .flush()
        .map_err(|error| PackageError::Output(error.to_string()))?;

    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(0) => Ok(None),
        Ok(_) => Ok(Some(input.trim().to_string())),
        Err(error) => Err(PackageError::Input(error.to_string())),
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

fn confirm_action(action: &str) -> Result<bool, PackageError> {
    loop {
        print!("Are you sure you want to {}? (y/n): ", action);

        if let Err(error) = io::stdout().flush() {
            return Err(PackageError::Output(error.to_string()));
        }

        let mut input = String::new();

        match io::stdin().read_line(&mut input) {
            Ok(0) => {
                println!("\nOperation cancelled.");
                return Ok(false);
            }
            Ok(_) => {
                match input.trim().to_lowercase().as_str() {
                    "y" => return Ok(true),
                    "n" => return Ok(false),
                    _ => println!("Please enter y or n."),
                }
            }
            Err(error) => {
                return Err(PackageError::Input(error.to_string()));
            }
        }
    }
}

fn execute_command(
    command: Command,
    manager: &mut PackageManager,
) -> bool {
    match command {
        Command::Install(name) => {
            match manager.install_preview(&name) {
                Ok((new_packages, already_installed)) => {
                    println!("Installation preview:");

                    println!("Packages to be installed:");
                    if new_packages.is_empty() {
                        println!("  None");
                    } else {
                        new_packages.for_each(|package| {
                            println!("  + {}", package);
                        });
                    }

                    println!("Already installed:");
                    if already_installed.is_empty() {
                        println!("  None");
                    } else {
                        already_installed.for_each(|package| {
                            println!("  = {}", package);
                        });
                    }

                    match confirm_action(&format!("install {}", name)) {
                        Ok(true) => {
                            match manager.install(&name) {
                                Ok(()) => println!("Package installed: {}", name),
                                Err(error) => println!("Error: {}", error),
                            }
                        }
                        Ok(false) => {
                            println!("Installation cancelled.");
                        }
                        Err(error) => {
                            println!("Error: {}", error);
                        }
                    }
                }
                Err(error) => println!("Error: {}", error),
            }
        }

        Command::Remove(name) => {
            match manager.remove_preview(&name) {
                Ok((removal_plan, remaining_packages)) => {
                    println!("Removal preview:");

                    println!("Packages to be removed:");
                    if removal_plan.is_empty() {
                        println!("  None");
                    } else {
                        removal_plan.for_each(|package| {
                            println!("  - {}", package);
                        });
                    }

                    println!("Packages that will remain:");
                    if remaining_packages.is_empty() {
                        println!("  None");
                    } else {
                        remaining_packages.for_each(|package| {
                            println!("  = {}", package);
                        });
                    }

                    match confirm_action(&format!("remove {}", name)) {
                        Ok(true) => {
                            match manager.remove(&name) {
                                Ok(()) => println!("Package removed: {}", name),
                                Err(error) => println!("Error: {}", error),
                            }
                        }
                        Ok(false) => {
                            println!("Removal cancelled.");
                        }
                        Err(error) => {
                            println!("Error: {}", error);
                        }
                    }
                }
                Err(error) => println!("Error: {}", error),
            }
        }

        Command::List => {
            println!("Installed packages:");
            
            if manager.installed_packages().is_empty(){
                println!("No packages installed")
            }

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

            if manager.command_history().is_empty() {
                println!("No command has been executed")
            }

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

