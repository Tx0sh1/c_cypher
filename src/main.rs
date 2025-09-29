use std::io;

fn main() {
    println!("Welcome to the caesar cypher");

    shift()
}

fn shift() {
    let mut shift = String::new();

    io::stdin().read_line(&mut shift).expect("Failed to read line");

    println!("Enter the number you want to shift the cypher");
    println!("you entered:{shift}")
}