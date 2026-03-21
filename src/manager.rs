use crate::task::Task;

pub struct TaskManager{
    tasks: Vec<Task>
}
impl TaskManager {
    pub fn new() -> TaskManager{
        TaskManager{
            tasks: Vec::new()
        }
    }

    pub fn add_task(&mut self, task: Task){
        self.tasks.push(task)
    }

    pub fn list_tasks(&self){

        println!("__Current Tasks___");
        for (index,task) in self.tasks.iter().enumerate(){
            println!("Task {}:\n{:#?}",index+1,task);
        }
    }
}