use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

pub fn guess_game() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("The secret number is: {secret_number}");
        println!("Please input your guess!");
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = guess.trim().parse().expect("Please type a number!");

        println!("You guess: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("You won");
                break;
            }
            Ordering::Greater => println!("Greater Number"),
            Ordering::Less => println!("Less Number"),
        }
    }
}
