use std::cmp::Ordering;
use std::io;
use rand::prelude::*;

fn main() {
    
    println!("Guess the Number!");

    loop {
    let secret_number = rand::rng().random_range(1..=100); 
    println!("Please input your Guess");
    let mut guess = String::new();

    io::stdin()
    .read_line(&mut guess)
    .expect("Failed to read line");
  
    // this following guess is a shadow variable, used idiomatically particularly
    // for conversions of one type to another, i.e. a shadow

    let guess: u32 = match guess.trim().parse(){
        Ok(num) => num,
        Err(_) => continue,
    };
    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => {
            println!("You win!");
            break;
        }
        
    } // end match 
    println!("The secret number is: {secret_number}");
    } // end loop
   
}
