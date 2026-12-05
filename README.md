# Mini NPM Package Manager

A simple command-line package manager implemented in Rust.

Mini NPM is a terminal-based application that simulates package installation and removal by managing package dependencies in memory. It supports dependency resolution, circular dependency detection, safe package removal, operation previews, and command history.

The project is implemented using the MVC architectural pattern and custom generic data structures.

## Features

- Install packages and their dependencies.
- Remove packages safely without removing dependencies required by other installed packages.
- Detect circular dependencies and display the dependency cycle.
- Prevent duplicate package installation.
- Upgrade an installed dependency to a directly installed package when requested.
- Preview installation and removal operations before confirmation.
- Maintain a history of successful installation and removal commands.
- Load package definitions and dependencies from a JSON registry.
- Handle invalid commands, missing packages, and other errors without terminating the application.

**Note:** This project simulates package management in memory. It does not download or install actual software.

## Requirements

- Rust
- Cargo

## Compilation

Clone or download the project source code and navigate to its root directory.

Run the following command to compile the project:

```bash
cargo build
```

For an optimized release build:

```bash
cargo build --release
```

## Running the Application

Make sure that `registry.json` is located in the project root directory.

Run the application using:

```bash
cargo run
```

The application will display the command prompt:

```text
mini-npm>
```

## Package Registry

Package definitions are stored in `registry.json`.

Each package is represented by its name and an array of its direct dependencies.

Example:

```json
{
    "app": ["ui", "net"],
    "ui": ["core", "utils"],
    "net": ["core"],
    "core": ["z"],
    "z": [],
    "utils": [],
    "logger": ["utils"],
    "x": ["y"],
    "y": ["x"],
    "selfref": ["selfref"],
    "broken": ["utils", "ghost"]
}
```

In this example:

- `app` depends on `ui` and `net`.
- Both `ui` and `net` depend on `core`.
- `core` depends on `z`.
- `x` and `y` form a circular dependency.
- `selfref` has a dependency on itself.
- `broken` contains a dependency that does not exist in the registry.

## Available Commands

| Command | Description |
|---|---|
| `install <package>` | Install a package and all its dependencies. |
| `remove <package>` | Remove a directly installed package and its unused dependencies. |
| `list` | Display all installed packages and their installation types. |
| `history` | Display the history of successful installation and removal commands. |
| `help` | Display available commands and their descriptions. |
| `exit` | Exit the application. |
| `quit` | Exit the application. |

### Installation

Example:

```text
mini-npm> install app
```

Before installation, the application displays a preview containing:

- Packages that will be installed.
- Packages that are already installed.

The operation is performed only after user confirmation.

### Removal

Example:

```text
mini-npm> remove app
```

Before removal, the application displays:

- Packages that will be removed.
- Packages that will remain installed.

The application prevents removal of packages that are still required by other directly installed packages.

### Listing Installed Packages

```text
mini-npm> list
```

### Command History

```text
mini-npm> history
```

### Help

```text
mini-npm> help
```

### Exiting

```text
mini-npm> exit
```

## Project Structure

```text
src/
├── main.rs
├── errors.rs
├── models/
│   └── mod.rs
├── controllers/
│   ├── mod.rs
│   ├── dependency_resolver.rs
│   └── package_manager.rs
├── views/
│   ├── mod.rs
│   └── command_interface.rs
└── data_structures/
    ├── mod.rs
    ├── linked_list.rs
    ├── queue.rs
    └── stack.rs
```

## Dependencies

The project uses:

- `serde_json` for parsing the JSON package registry.

The required generic data structures (`LinkedList`, `Queue`, and `Stack`) are implemented manually.

## Error Handling

The application uses a custom `PackageError` enum to represent different error conditions, including:

- Package not found.
- Package not installed.
- Circular dependency.
- Attempt to directly remove a dependency.
- Package required by another installed package.
- Invalid command.
- Registry loading and JSON parsing errors.
- Input and output errors.

Errors are displayed to the user without unexpectedly terminating the application.