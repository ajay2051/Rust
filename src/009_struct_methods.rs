#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.height * self.width
    }

    fn can_hold(&self, other: Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

// Associate Hunction/ Static Function
impl Rectangle {
    fn square(size: u32) -> u32 {
        size * size
    }
}

// Multiple Implementation blocks
impl Rectangle {
    fn r_area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn r_can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

pub fn struct_method() {
    let rect = Rectangle {
        height: 10,
        width: 15,
    };

    let rect_1 = Rectangle {
        height: 5,
        width: 5,
    };
    let r = rect.area();
    let r1 = rect.can_hold(rect_1);
    let sq = Rectangle::square(5);
    println!("The area of {:#?} is {}", rect, r);
    println!("Rect and hold REct2 {}", r1);
    println!("Square: {:#?}", sq);
}
