mod my_io;
mod task;
mod manager;
mod cli;
use manager::TaskManager;
use crate::{cli::{add_task, delete, edit_task}, my_io::read_u8};


fn main(){
    let mut task_manager: TaskManager = TaskManager::new();
    println!("Task Manager");
    loop {
        
        let choice:u8 = menu();
        println!();
        match choice {
            1 => { add_task(&mut task_manager);
                
            }
            2 => edit_task(&mut task_manager),
            3 => {
                    print!("{}",task_manager.len());
                    let index = read_u8("Enter task number: ");
                    task_manager.list_task(index as usize);
            },
            4 => task_manager.list_tasks(),
            5 => delete(&mut task_manager),
            _ => println!("Invalid input")
        }
    }
}

fn menu() -> u8 {
    println!();
    let menu: [&str; 5] = ["Add new task", "Edit task", "View task", "View all tasks", "Delete task" ];
    for (index,item) in menu.iter().enumerate(){
        println!(" {} {}", index+1, item);
    }
    let choice = read_u8("Enter your choice: ");
    choice
}
