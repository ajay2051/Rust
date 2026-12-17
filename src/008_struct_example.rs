#[derive(Debug)]
struct Rectangle {
    height: u32,
    width: u32,
}

pub fn result() {
    let rect_1 = Rectangle {
        height: 10,
        width: 5,
    };
    let area = calculate_area(&rect_1);
    println!("The area of {:#?} is {}", rect_1, area);
}

fn calculate_area(rect: &Rectangle) -> u32 {
    rect.width * rect.height
}
