#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum InstallType {
    Direct,
    Dependency,
}

pub struct PackageDefinition {
    pub name: String,
    pub dependencies: Vec<String>,
}

pub struct InstalledPackage {
    pub name: String,
    pub install_type: InstallType,
}

use crate::data_structures::linked_list::LinkedList;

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