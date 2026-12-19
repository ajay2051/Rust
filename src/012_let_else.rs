#[derive(Debug)]
pub enum UsState {
    Alabama,
    Alaska,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

pub fn let_else_result() {
    let_else_concise_control_flow(Coin::Dime);
}

fn let_else_concise_control_flow(coin: Coin) {
    // let mut count = 0;
    //     match coin {
    //         Coin::Quarter(state) => println!("State quarter from {state:?}!"),
    //         _ => count += 1,
    //     }

    // Or we could use an if let and else expression, like this:
    let mut count = 0;
    if let Coin::Quarter(state) = coin {
        println!("State quarter from {state:?}!");
    } else {
        count += 1;
    }
}

impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
        }
    }
}

fn describe_state_quarter(coin: Coin) -> Option<String> {
    let state = if let Coin::Quarter(state) = coin {
        state
    } else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}
