use crate::controllers::dependency_resolver::DependencyResolver;
use crate::models::{
    CommandHistory,
    InstalledStore,
    PackageRegistry,
};

pub struct PackageManager {
    resolver: DependencyResolver,
    installed: InstalledStore,
    history: CommandHistory,
}

impl PackageManager {
    pub fn new(registry: PackageRegistry) -> Self {
        Self {
            resolver: DependencyResolver::new(registry),
            installed: InstalledStore::new(),
            history: CommandHistory::new(),
        }
    }
}