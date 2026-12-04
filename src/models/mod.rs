use crate::data_structures::linked_list::LinkedList;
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

