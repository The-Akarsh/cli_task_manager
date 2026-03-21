use std::io::{Write, stdin, stdout};

pub fn read_int(user_prompt : &str) -> i32 {
    let mut input: String = String::new();
    loop {
        input.clear();
    
        print!("{}: ",user_prompt);
        stdout().flush().unwrap();
        
        stdin().read_line(&mut input).expect("Critical error: Failed to read from stdin");
        match input.trim().parse::<i32>() {
            Ok(num) => return  num,
            Err(_) => println!("Error: Invalid input. Please enter a valid integer!"),
        };
    }
}

pub fn read_line (user_prompt : &str)  -> String{
    let mut input: String = String::new();

    print!("{}", user_prompt);
    std::io::stdout().flush().expect("Critical error: Could not flush stdout!");

    stdin().read_line(&mut input).expect("Critical error: Could not read input!");

   input.trim().to_string()
}