#[derive(Debug)]
pub struct Task {
    pub name: String,
    pub description: String,
    pub category: String,
    pub importance: u8,
    pub deadline: String,
    pub pending: bool
}

impl Task {
    pub fn new(name: String, description: String, category: String, importance: u8, deadline: String) -> Task {
        Task{
            name,
            description,
            category,
            importance,
            deadline,
            pending : true
        }
    }
}