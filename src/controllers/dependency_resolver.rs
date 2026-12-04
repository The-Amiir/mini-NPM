use crate::data_structures::linked_list::LinkedList;
use crate::data_structures::stack::Stack;
use crate::models::PackageRegistry;

pub struct DependencyResolver {
    registry: PackageRegistry,
}

impl DependencyResolver {
    pub fn new(registry: PackageRegistry) -> Self {
        Self { registry }
    }

    pub fn detect_cycle(&self, package_name: &str) -> Result<(), String> {
        let mut stack = Stack::new();
        let mut visited = LinkedList::new();

        self.dfs(package_name, &mut stack, &mut visited)
    }

    fn dfs(
        &self,
        package_name: &str,
        stack: &mut Stack<String>,
        visited: &mut LinkedList<String>,
    ) -> Result<(), String> {
        if stack.contains(&package_name.to_string()) {
            return Err(format!(
                "Circular dependency detected at package: {}",
                package_name
            ));
        }

        if visited.find_by(|name| name == package_name).is_some() {
            return Ok(());
        }

        let package = self.registry.find(package_name)
            .ok_or(format!("Package not found: {}", package_name))?;

        stack.push(package_name.to_string());

        let mut result = Ok(());

        package.dependencies.for_each(|dependency| {
            if result.is_ok() {
                result = self.dfs(dependency, stack, visited);
            }
        });

        stack.pop();

        if result.is_ok() {
            visited.push_front(package_name.to_string());
        }

        result
    }
}
