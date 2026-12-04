mod data_structures;
mod models;
mod controllers;
mod views;
mod errors;

use controllers::package_manager::PackageManager;
use models::PackageRegistry;
use views::command_interface;

fn main() {
    println!("Mini NPM Package Manager");

    let registry = match PackageRegistry::load_from_file("registry.json") {
        Ok(registry) => registry,
        Err(error) => {
            println!("Failed to load package registry: {}", error);
            return;
        }
    };

    let mut manager = PackageManager::new(registry);

    command_interface::run(&mut manager);
}