pub fn expressions() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("The value of y is {y}");
    let x = plus_one(5);
    println!("The value of x is: {x}");
}

pub fn plus_one(x: i32) -> i32 {
    x + 1
}
