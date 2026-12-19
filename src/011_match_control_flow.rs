#[derive(Debug)]
pub enum Usstate {
    Alabama,
    Alaska,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(Usstate),
}

fn add_num(num: i32, num2: Option<i32>) -> i32 {
    match num2 {
        Some(i) => num + i, // Matches are exhaustive, it menas we need to match all values
        None => num,
    }
}

pub fn match_control_flow_result() {
    let coin = Coin::Quarter(Usstate::Alaska);
    println!("Value in {}", value_in_cents(coin));
    println!("Add Result = {}", add_num(50, Some(40)));
    println!("Add Result = {}", add_num(50, None));
    dice_roll(3);
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky Penny");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(Usstate::Alaska) => {
            println!("State quarter from Alska");
            25
        }
        Coin::Quarter(state) => {
            println!("State quarter from {state:#?}");
            25
        }
    }
}

fn dice_roll(dice: i32) {
    match dice {
        3 => println!("Fancy Hat"),
        6 => println!("Remove Hat"),
        other => println!("Move {} steps", other),
        // _ => (),
    };
}
