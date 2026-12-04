use crate::data_structures::linked_list::LinkedList;
use crate::errors::PackageError;
use serde_json::Value;
use std::fs;


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum InstallType {
    Direct,
    Dependency,
}

pub struct PackageDefinition {
    pub name: String,
    pub dependencies: LinkedList<String>,
}

pub struct PackageRegistry {
    packages: LinkedList<PackageDefinition>,
}

impl PackageRegistry {
    pub fn new() -> Self {
        Self {
            packages: LinkedList::new(),
        }
    }

    pub fn add(&mut self, package: PackageDefinition) {
        self.packages.push_front(package);
    }

    pub fn find(&self, name: &str) -> Option<&PackageDefinition> {
        self.packages.find_by(|package| package.name == name)
    }

    pub fn len(&self) -> usize {
        self.packages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.packages.is_empty()
    }

    pub fn load_from_file(path: &str) -> Result<Self, PackageError> {
        let content = fs::read_to_string(path)
            .map_err(|error| PackageError::RegistryRead(error.to_string()))?;

        let data: Value = serde_json::from_str(&content)
            .map_err(|error| PackageError::InvalidJson(error.to_string()))?;

        let object = data
            .as_object()
            .ok_or_else(|| {
                PackageError::InvalidRegistry(
                    String::from("Registry must be a JSON object")
                )
            })?;

        let mut registry = Self::new();

        for (name, value) in object {
            let dependencies_array = value
                .as_array()
                .ok_or_else(|| {
                    PackageError::InvalidRegistry(
                        format!("Dependencies of {} must be an array", name)
                    )
                })?;

            let mut dependencies = LinkedList::new();

            for dependency in dependencies_array {
                let dependency_name = dependency
                    .as_str()
                    .ok_or_else(|| {
                        PackageError::InvalidRegistry(
                            format!("Invalid dependency in package {}", name)
                        )
                    })?;

                if dependencies.find_by(|item| item == dependency_name).is_none() {
                    dependencies.push_back(String::from(dependency_name));
                }
            }

            registry.add(PackageDefinition {
                name: name.clone(),
                dependencies,
            });
        }

        Ok(registry)
    }
}


pub struct InstalledPackage {
    pub name: String,
    pub install_type: InstallType,
}


pub struct InstalledStore {
    packages: LinkedList<InstalledPackage>,
}

impl InstalledStore {
    pub fn new() -> Self {
        Self {
            packages: LinkedList::new(),
        }
    }

    pub fn find(&self, name: &str) -> Option<&InstalledPackage> {
        self.packages
            .find_by(|package| package.name == name)
    }

    pub fn add(&mut self, package: InstalledPackage) {
        self.packages.push_front(package);
    }

    pub fn remove(&mut self, name: &str) -> Option<InstalledPackage> {
        self.packages
            .remove_by(|package| package.name == name)
    }

    pub fn len(&self) -> usize {
        self.packages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.packages.is_empty()
    }

    pub fn for_each<F>(&self, operation: F)
    where
        F: FnMut(&InstalledPackage),
    {
        self.packages.for_each(operation);
    }
}




pub struct CommandHistory {
    commands: LinkedList<String>,
}

impl CommandHistory {
    pub fn new() -> Self {
        Self {
            commands: LinkedList::new(),
        }
    }

    pub fn add(&mut self, command: String) {
        self.commands.push_front(command);
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn for_each<F>(&self, operation: F)
    where
        F: FnMut(&String),
    {
        self.commands.for_each(operation);
    }
}


