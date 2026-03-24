use colored::Colorize;

use crate::my_io::{read_line, read_u8};
use crate::manager::TaskManager;
use crate::task::Task;

fn read_valid_index(user_prompt: &str,lower_limit: usize, upper_limit: usize) -> usize {
    loop {
        
        let index = read_u8(user_prompt);
        let index: usize = index as usize;
    
        if index < lower_limit || index > upper_limit {
            println!("{}",format!("Invalid user input! The task number out of range. Must be between {} - {}!", lower_limit,upper_limit).red());
            continue;
        }

        return index- 1;
    }
}


pub fn create_task() -> Task {
    
    let name: String = read_line("Enter task name: ");
    let description: String = read_line("Description:\n");
    let category: String = read_line("Category: ");
    let importance: u8  = loop {
        let val  = read_u8("Priority (0 - 5): ");
        if (1..6).contains(&val) {
            break val;
        }
        println!("{}","Input error: Please enter a value between 1-5!".red());
    };

    let deadline: String = read_line("Deadline (dd-MM-YYYYY hh:mm a): ");

    Task::new(name, description, category, importance, deadline)
}

pub fn add_task(task_manager: &mut TaskManager){
    println!("Creating new task:");
    let task = create_task();
    task_manager.add_task(task);
    println!("{}","Task added succesfully".green());
}

pub fn edit_task(task_manager:&mut TaskManager){

    let index = read_valid_index("Enter task number: ", 0, task_manager.len());
    println!("Editing task {}:", index+1);
    let new_task = create_task();
    task_manager.replace_task(new_task, index);
}

pub fn delete(task_manager: &mut TaskManager){

    let index: usize = read_valid_index("Enter task number: ", 0, task_manager.len());
    let name: String = task_manager.delete_task(index);

    println!("{}",format!("Deleted {}",name).green());
}