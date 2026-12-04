use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum PackageError {
    PackageNotFound(String),
    PackageNotInstalled(String),
    CircularDependency(String),
    CannotRemoveDependency(String),
    PackageRequired(String),
    InvalidCommand(String),
    RegistryRead(String),
    InvalidJson(String),
    InvalidRegistry(String),
    Input(String),
    Output(String),
}

impl fmt::Display for PackageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PackageNotFound(name) => {
                write!(formatter, "Package not found: {}", name)
            }
            Self::PackageNotInstalled(name) => {
                write!(formatter, "Package is not installed: {}", name)
            }
            Self::CircularDependency(path) => {
                write!(formatter, "Circular dependency detected: {}", path)
            }
            Self::CannotRemoveDependency(name) => {
                write!(formatter, "Cannot directly remove dependency: {}", name)
            }
            Self::PackageRequired(name) => {
                write!(
                    formatter,
                    "Cannot remove package: {} is required by another installed package",
                    name
                )
            }
            Self::InvalidCommand(message) => {
                write!(formatter, "{}", message)
            }
            Self::RegistryRead(message) => {
                write!(formatter, "Failed to read package registry: {}", message)
            }
            Self::InvalidJson(message) => {
                write!(formatter, "Invalid JSON: {}", message)
            }
            Self::InvalidRegistry(message) => {
                write!(formatter, "Invalid registry: {}", message)
            }
            Self::Input(message) => {
                write!(formatter, "Input error: {}", message)
            }
            Self::Output(message) => {
                write!(formatter, "Output error: {}", message)
            }
        }
    }
}

impl std::error::Error for PackageError {}