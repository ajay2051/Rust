pub fn data_types() {
    // =================================
    // 1. Scalar Types
    // =================================

    // Integer Types
    let integer: u32 = 10;
    println!("Integer: {}", integer);

    // Floating Point Types
    let float: f32 = 3.0;
    println!("Float: {}", float);

    // =================================
    // 2. Numeric Operations
    // =================================

    // Addition
    let sum = 5 + 10;
    println!("Sum: {}", sum);

    // Subtraction
    let difference = 95.5 - 4.3;
    println!("Difference: {}", difference);

    // Multiplication
    let product = 4 * 30;
    println!("Product: {}", product);

    // Division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3;

    println!("Quotient: {}", quotient);
    println!("Truncated Division: {}", truncated);

    // Remainder
    let remainder = 43 % 5;
    println!("Remainder: {}", remainder);

    // =================================
    // 3. Boolean Types
    // =================================

    let is_true = true;
    let is_false: bool = false;

    println!("True: {}", is_true);
    println!("False: {}", is_false);

    // =================================
    // 4. Character Types
    // =================================

    let character = 'z';
    let letter: char = 'A';
    let heart_eyed_cat = '😻';

    println!("Character: {}", character);
    println!("Letter: {}", letter);
    println!("Emoji: {}", heart_eyed_cat);

    // =================================
    // 5. Compound Types - Tuples
    // =================================

    let tup: (i32, f64, u8) = (500, 6.4, 1);

    // Destructuring a tuple
    let (x, y, z) = tup;

    println!("Tuple values: {}, {}, {}", x, y, z);

    // Accessing tuple elements using index
    let five_hundred = tup.0;
    let six_point_four = tup.1;
    let one = tup.2;

    println!("First element: {}", five_hundred);
    println!("Second element: {}", six_point_four);
    println!("Third element: {}", one);

    // =================================
    // 6. Compound Types - Arrays
    // =================================

    // Array declaration
    let a = [1, 2, 3, 4, 5];

    // Explicit array type
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];

    // Array with repeated values
    let repeated = [3; 5];

    println!("Array: {:?}", a);
    println!("Numbers: {:?}", numbers);
    println!("Repeated Array: {:?}", repeated);

    // =================================
    // 7. Accessing Array Elements
    // =================================

    let first = a[0];
    let second = a[1];

    println!("First Element: {}", first);
    println!("Second Element: {}", second);
}
