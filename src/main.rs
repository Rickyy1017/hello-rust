use std::io; // 

fn main() {
    println!("welcome to rust calculator!");

    // ask for first number 

    println!("enter first number:");

    let mut first_input = String::new();

    io::stdin()
    .read_line(&mut first_input);
    .expect("Failed to read input");

    println!("you entered: {}", first_input);
}
