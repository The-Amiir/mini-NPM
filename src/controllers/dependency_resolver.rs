use crate::data_structures::linked_list::LinkedList;
use crate::data_structures::stack::Stack;
use crate::data_structures::queue::Queue;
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
            return Err(self.cycle_message(stack, package_name));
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

    fn cycle_message(&self, stack: &Stack<String>, package_name: &str) -> String {
        let mut reversed_path = LinkedList::new();

        stack.for_each(|name| {
            reversed_path.push_front(name.clone());
        });

        let mut message = String::from("Circular dependency detected: ");
        let mut started = false;
        let mut first = true;

        reversed_path.for_each(|name| {
            if name == package_name {
                started = true;
            }

            if started {
                if !first {
                    message.push_str(" -> ");
                }

                message.push_str(name);
                first = false;
            }
        });

        message.push_str(" -> ");
        message.push_str(package_name);

        message
    }

    pub fn get_dependencies(
        &self,
        package_name: &str,
    ) -> Result<LinkedList<String>, String> {
        self.detect_cycle(package_name)?;

        let mut queue = Queue::new();
        let mut visited = LinkedList::new();
        let mut result = LinkedList::new();

        queue.enqueue(String::from(package_name));
        visited.push_front(String::from(package_name));

        while let Some(current_name) = queue.dequeue() {
            let package = self.registry
                .find(&current_name)
                .ok_or(format!("Package not found: {}", current_name))?;

            let mut error = None;

            package.dependencies.for_each(|dependency| {
                if visited.find_by(|name| name == dependency).is_none() {
                    if self.registry.find(dependency).is_none() {
                        error = Some(format!(
                            "Package not found: {}",
                            dependency
                        ));
                    } else {
                        visited.push_front(dependency.clone());
                        result.push_back(dependency.clone());
                        queue.enqueue(dependency.clone());
                    }
                }
            });

            if let Some(message) = error {
                return Err(message);
            }
        }

        Ok(result)
    }
}

