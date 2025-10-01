use std::io;

fn main() {
    println!("Welcome to the caesar cypher");
    
    user_input();
    shift()
}

fn user_input(){
    println!("Enter the string you would like to encrypt");
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
}

fn shift() { #function to shift characters
    let mut shift = String::new();

    io::stdin().read_line(&mut shift).expect("Failed to read line");

    println!("Enter the number you want to shift the cypher");
    println!("you entered:{shift}")
}