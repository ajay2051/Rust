// Scalar Types
// Integer Types
let y: u32 = 10;

// Floating Point Types

let y: f32 = 3.0;

// Numeric Operations

fn main(){
    // addition
    let sum = 5 + 10;

    // subtraction
    let difference = 95.5 - 4.3;

    // multiplication
    let product = 4 * 30;

    // division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // Results in -1

    // remainder
    let remainder = 43 % 5;
}

// Boolean

let t = true;

let t: bool = false;

// Character Type

let c = 'z';
let z: char = "ajay";
let heart_eyed_cat = '😻';

// Compound Types
// The Tuple Type

fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);
}

fn main() {
    let tup = (500, 6.4, 1);

    let (x, y, z) = tup;
}

// Accessing elements in tuple
fn main() {
    let x:(i32, f64, u8) = (500, 6.4, 1);

    let five_hundred = x.0;
    let six_point_four = x.1;
    let one = x.2;
}

// The Array Type
fn main(){
    let a = [1, 2, 3, 4, 5];

    let a: [i32; 5] = [1, 2, 3, 4, 5];

    let a = [3; 5];

}

// Accessing Array elements
fn main() {
    let a = [1, 2, 3, 4, 5];
    let first = a[0];
    let second = a[1];
}