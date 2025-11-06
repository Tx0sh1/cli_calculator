use std::io;

fn main() {

    println!("input your question");
    
    let mut user_input = String::new();

    io::stdin().read_line(&mut user_input).expect("Failed to read line");

}
