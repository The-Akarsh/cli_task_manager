use colored::Colorize;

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
    
    pub  fn len(&self) -> usize{
        self.tasks.len()
    }

    fn if_pending(&self,index: usize) -> bool{
         self.tasks[index].pending    
    }
    pub fn add_task(&mut self, task: Task){
        self.tasks.push(task)
    }

    pub fn list_task(&self,index: usize){
        if index > self.tasks.len(){
            println!("{}","Error: The index number does not exist.".red())
        }
        println!();
        println!("Task {}: {}",index + 1, self.tasks[index].name.blue());
        println!("___________________________________");
        println!();
        println!("Task priority: {}",self.tasks[index].importance);
        let status: colored::ColoredString = if self.tasks[index].pending {"Pending".red()} else {"Completed".green()};
        println!("Status: {}" ,status);
        println!("Deadline: {}",self.tasks[index].deadline);
        println!("Catagory: {}",self.tasks[index].category);
        println!("Description:");
        println!("{}",self.tasks[index].description);
        println!("___________________________________");
        println!();
    }

    pub fn list_tasks(&self){
        let mut pending:u8 = 0;
        let size: usize = self.len();

        if size == 0{
            println!("\nNo tasks to view...");
            return;
        }

        for (index,_task) in self.tasks.iter().enumerate(){
           self.list_task(index);
           if self.if_pending(index) {
            pending += 1;
           }
        }

        println!("Total number of tasks = {}, number of pending = {}, number completed = {}",
            size, format!("{}",pending).red(),format!("{}",size - pending as usize).green());
        println!();
    }

    pub fn replace_task(&mut self,new_task:Task, index:usize){
        self.tasks[index] = new_task;
    }

    pub fn delete_task(&mut self,index: usize) -> String {
        let task = self.tasks.remove(index);
        task.name
    }
}