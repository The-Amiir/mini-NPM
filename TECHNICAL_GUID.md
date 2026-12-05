# Technical Guide

## 1. Architecture: MVC

The project follows the Model-View-Controller (MVC) architectural pattern.

The main purpose of this architecture is to separate data management, application logic, and user interaction.

### Model

The Model layer represents and manages the application's data.

It contains the following components:

- **PackageDefinition:** Represents a package and its direct dependencies.
- **PackageRegistry:** Stores available package definitions and provides package lookup functionality. It also loads package information from a JSON file.
- **InstalledPackage:** Represents an installed package and stores its installation type (`Direct` or `Dependency`).
- **InstalledStore:** Manages the collection of installed packages.
- **CommandHistory:** Stores successful installation and removal commands.

### Controller

The Controller layer contains the application's main logic.

It consists of two components:

- **DependencyResolver:** Responsible for traversing the dependency graph, detecting circular dependencies, calculating installation dependencies, and generating safe removal plans.
- **PackageManager:** Coordinates package installation and removal, manages installed packages, and updates command history.

### View

The View layer handles communication with the user.

Its main component is `CommandInterface`, which:

- Reads commands from standard input.
- Parses and validates commands.
- Displays installation and removal previews.
- Requests user confirmation.
- Displays operation results and error messages.

This separation allows the application's logic to remain independent of the command-line interface.

---

## 2. Data Structures

Three generic data structures are implemented manually and used in the application's core logic.

### 2.1 LinkedList<T>

A singly linked list is used in several parts of the application.

**Applications:**

- Storing package definitions in `PackageRegistry`.
- Managing installed packages in `InstalledStore`.
- Maintaining command history.
- Storing dependency lists.
- Maintaining visited nodes and removal plans during dependency resolution.

**Reason for selection:**

The linked list allows dynamic storage without relying on Rust's built-in `Vec` collection. Insertion and removal at the head take constant time, and its generic implementation allows it to store different data types.

**Time complexity:**

| Operation | Complexity |
|---|---|
| `push_front` | O(1) |
| `pop_front` | O(1) |
| `push_back` | O(n) |
| `find_by` | O(n) |
| `remove_by` | O(n) |
| `for_each` | O(n) |

### 2.2 Queue<T>

A generic FIFO queue is implemented using linked nodes and `Rc<RefCell<Node<T>>>`.

**Application:**

The queue is used in Breadth-First Search (BFS) during dependency resolution and removal-plan calculation.

**Reason for selection:**

BFS requires processing nodes in the same order in which they are discovered. A FIFO queue provides this behavior.

The queue maintains references to both its head and tail, allowing insertion and removal without traversing the entire structure.

**Time complexity:**

| Operation | Complexity |
|---|---|
| `enqueue` | O(1) |
| `dequeue` | O(1) |
| `is_empty` | O(1) |
| `len` | O(1) |

### 2.3 Stack<T>

A generic LIFO stack is implemented using the custom linked list.

**Application:**

The stack is used during Depth-First Search (DFS) for circular dependency detection.

**Reason for selection:**

DFS requires tracking the current traversal path. A stack naturally represents this path and allows recently visited nodes to be removed first when backtracking.

The stack also provides a `contains` operation to determine whether a node is already present in the current DFS path.

**Time complexity:**

| Operation | Complexity |
|---|---|
| `push` | O(1) |
| `pop` | O(1) |
| `contains` | O(n) |
| `is_empty` | O(1) |
| `len` | O(1) |

---

## 3. Dependency Resolution

The package registry represents a directed graph:

- Each package is a vertex.
- Each dependency is a directed edge from a package to its dependency.

For example:

```text
app
├── ui
│   ├── core
│   └── utils
└── net
    └── core
```

### 3.1 Circular Dependency Detection

Circular dependencies are detected using Depth-First Search (DFS).

The resolver maintains:

- A stack representing the current traversal path.
- A visited list containing fully processed packages.

When a package is encountered that already exists in the current stack, a circular dependency is detected.

The resolver then constructs and returns the cycle path.

A package that has already been fully processed is not considered a cycle. This prevents shared dependencies from being incorrectly identified as circular dependencies.

### 3.2 Getting Dependencies

The resolver uses Breadth-First Search (BFS) to collect all transitive dependencies.

A queue is used to process discovered packages in FIFO order.

A visited list prevents duplicate processing and ensures that shared dependencies are included only once.

The resulting list contains dependencies in BFS traversal order, excluding the requested package itself.

### 3.3 Safe Removal

Before removing a directly installed package, the resolver calculates a removal plan.

It starts from all other directly installed packages and traverses their dependencies.

Any installed dependency that is still reachable from another directly installed package must remain installed.

The target package and dependencies that are no longer required can then be removed.

If the target package is still required by another installed package, the operation is rejected.

---

## 4. Package Installation and Removal

### Installation

The installation process consists of the following steps:

1. Resolve all dependencies.
2. Detect circular dependencies and missing packages.
3. Identify packages that are not already installed.
4. Display an installation preview.
5. Ask the user for confirmation.
6. Install missing dependencies as `Dependency`.
7. Install the requested package as `Direct`.
8. Record the successful command in command history.

If the requested package was previously installed as a dependency, its installation type is changed to `Direct`.

### Removal

The removal process consists of the following steps:

1. Verify that the requested package is installed directly.
2. Calculate a safe removal plan.
3. Identify packages that will remain installed.
4. Display a removal preview.
5. Ask the user for confirmation.
6. Remove the packages in the removal plan.
7. Record the successful command in command history.

Both operations calculate their plans before modifying the installed package collection. Therefore, validation errors and cancelled operations do not partially modify the installed state.

---

## 5. Error Handling

The application defines a custom `PackageError` enum to represent different error conditions.

This approach provides structured errors instead of relying on plain strings throughout the application.

The error type implements:

- `Display` for readable error messages.
- `std::error::Error` for standard Rust error compatibility.

Errors are propagated between application layers using the `Result` type.

---

## 6. Complexity Analysis

Let:

- `N` be the total number of packages in the registry.
- `V` be the number of reachable packages during a dependency traversal.
- `E` be the number of dependency edges among those packages.
- `I` be the number of installed packages.
- `R` be the number of packages in a removal plan.

The following complexities describe the current implementation, which uses linked lists for package lookup and visited-node tracking.

### Dependency Lookup

Each registry lookup takes O(N) because the registry is implemented using a linked list.

### Circular Dependency Detection

DFS processes reachable packages and their dependency edges. Stack membership, visited-node lookup, and registry lookup use linear searches.

Therefore, the worst-case time complexity is:

**O(V × (V + E + N))**

Since V cannot exceed N, this can be expressed as O(N × (N + E)).

### Getting All Dependencies

BFS processes each reachable package and its dependency edges.

The visited list and registry are both searched linearly, so the worst-case time complexity is:

**O(V × (V + E + N))**

### Package Installation

After dependency resolution, each dependency may require a linear search in the installed package list.

For V dependencies and I installed packages, the additional installation work is:

**O(V × I)**

The total installation complexity also includes dependency resolution.

### Safe Removal Plan

The removal-plan calculation traverses dependencies using BFS and performs linear searches in the registry and visited list.

Its traversal complexity is:

**O(V × (V + E + N))**

Checking installed packages and constructing the removal plan also involve linear linked-list operations.

### Package Removal

Removing each package from the installed store requires a linear search.

For R packages to remove and I installed packages, the removal operation takes:

**O(R × I)**

This is in addition to the time required to calculate the removal plan.

---

## 7. Design Considerations

The project prioritizes implementing and using fundamental data structures rather than relying on built-in collection types.

The selected structures have specific responsibilities:

- LinkedList provides dynamic storage for package-related collections.
- Queue supports FIFO traversal in BFS.
- Stack supports LIFO traversal and backtracking in DFS.

The MVC architecture separates data, business logic, and user interaction, making the project easier to understand, maintain, and extend.