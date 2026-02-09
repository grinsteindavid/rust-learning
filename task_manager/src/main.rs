// 1. Define the possible states
#[derive(Debug)]
enum Status {
    Pending,
    Completed,
}

// 2. Define the Task
struct Task {
    description: String,
    status: Status,
}

fn main() {
    // 1. Create a mutable Vector to hold tasks
    let mut tasks: Vec<Task> = Vec::new();

    // 2. Add a task to the vector
    tasks.push(Task {
        description: String::from("Learn Rust"),
        status: Status::Pending,
    });

    tasks.push(Task {
        description: String::from("Build a project"),
        status: Status::Completed,
    });

    // 3. Iterate over the list
    // We use &tasks because we want to borrow the list, not destroy it
    for task in &tasks {
        println!("Task: {} is {:?}", task.description, task.status);
    }
}
