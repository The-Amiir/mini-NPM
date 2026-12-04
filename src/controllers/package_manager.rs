use crate::data_structures::linked_list::LinkedList;
use crate::controllers::dependency_resolver::DependencyResolver;
use crate::errors::PackageError;
use crate::models::{
    CommandHistory,
    InstallType,
    InstalledPackage,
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

    pub fn install_preview(
        &self,
        package_name: &str,
    ) -> Result<(LinkedList<String>, LinkedList<String>), PackageError> {
        let dependencies = self.resolver.get_dependencies(package_name)?;

        let mut new_packages = LinkedList::new();
        let mut already_installed = LinkedList::new();

        if self.installed.find(package_name).is_some() {
            already_installed.push_back(String::from(package_name));
        } else {
            new_packages.push_back(String::from(package_name));
        }

        dependencies.for_each(|dependency| {
            if self.installed.find(dependency).is_some() {
                already_installed.push_back(dependency.clone());
            } else {
                new_packages.push_back(dependency.clone());
            }
        });

        Ok((new_packages, already_installed))
    }

    pub fn install(&mut self, package_name: &str) -> Result<(), PackageError> {
        if let Some(package) = self.installed.find(package_name)
            && package.install_type == InstallType::Direct
        {
            return Ok(());
        }

        let dependencies = self.resolver.get_dependencies(package_name)?;

        dependencies.for_each(|dependency_name| {
            if self.installed.find(dependency_name).is_none() {
                self.installed.add(InstalledPackage {
                    name: dependency_name.clone(),
                    install_type: InstallType::Dependency,
                });
            }
        });

        if self.installed.find(package_name).is_some() {
            self.installed.remove(package_name);
        }

        self.installed.add(InstalledPackage {
            name: String::from(package_name),
            install_type: InstallType::Direct,
        });

        self.history.add(format!("install {}", package_name));

        Ok(())
    }

    pub fn remove_preview(
        &self,
        package_name: &str,
    ) -> Result<(LinkedList<String>, LinkedList<String>), PackageError> {
        let removal_plan = self.resolver.get_removal_plan(
            package_name,
            &self.installed,
        )?;

        let mut remaining_packages = LinkedList::new();

        self.installed.for_each(|package| {
            if removal_plan.find_by(|name| name == &package.name).is_none() {
                remaining_packages.push_back(package.name.clone());
            }
        });

        Ok((removal_plan, remaining_packages))
    }

    pub fn remove(&mut self, package_name: &str) -> Result<(), PackageError> {
        let removal_plan = self.resolver.get_removal_plan(
            package_name,
            &self.installed,
        )?;

        removal_plan.for_each(|name| {
            self.installed.remove(name);
        });

        self.history.add(format!("remove {}", package_name));

        Ok(())
    }

    pub fn installed_packages(&self) -> &InstalledStore {
        &self.installed
    }

    pub fn command_history(&self) -> &CommandHistory {
        &self.history
    }
}



