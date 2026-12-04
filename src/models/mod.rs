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