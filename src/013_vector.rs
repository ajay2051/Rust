#[derive(Debug)]
enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

pub fn vector_result() {
    let v: Vec<i32> = Vec::new(); // Create new vector with empty values
    let v1 = vec![1, 2, 3]; // Creating new vector containing values

    // Updating a vector
    let mut v3: Vec<i32> = Vec::new();
    v3.push(5);
    v3.push(6);
    println!("After push {:#?}", v3);

    // Reading elements of vector
    let mut v4 = vec![1, 2, 3, 4, 5];
    let third = v4[2];
    println!("The third element is {third}");

    let third: Option<&i32> = v4.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }
    // When the get method is passed an index that is outside the vector, it returns None without panicking.

    v4.push(10); // To push in v4 we should make v4 mutuable.
    println!("{:?}", { v4 });

    // Iterating Over the Values in a Vector
    let mut v5 = vec![100, 32, 57];
    for i in &mut v5 {
        *i += 50;
    }
    println!("{:?}", { v5 });

    let cells: Vec<SpreadsheetCell> = vec![
        SpreadsheetCell::Int(20),
        SpreadsheetCell::Text(String::from("Nice")),
        SpreadsheetCell::Float(2.0),
        SpreadsheetCell::Int(50),
        SpreadsheetCell::Text(String::from("This is Nice")),
        SpreadsheetCell::Float(20.0),
    ];
    println!("My vector looks = {:#?}", cells);
    match cells.get(1) {
        Some(SpreadsheetCell::Int(value)) => println!("The value is {}", value),
        Some(value) => println!("Some other value {:?}", value),
        None => println!("None"),
    }
}
