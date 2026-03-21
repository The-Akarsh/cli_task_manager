mod my_io;
mod task;
mod manager;
use my_io::read_int;
use task::Task;
use manager::TaskManager;


fn main(){
    println!("Task Manager");
    let choice:u8 = menu();
}

fn menu() -> u8 {
    let menu: [&str; 3] = ["Add new task", "Edit task", "View all tasks"];
    for (index,item) in menu.iter().enumerate(){
        println!(" {} {}", index+1, item);
    }
    let choice = read_int("Enter your choice"); 
    return choice as u8;
}
