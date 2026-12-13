pub fn ownership() {
    let s1 = gives_ownership(); // gives_ownership moves its return
    // value into s1

    let s2 = String::from("hello"); // s2 comes into scope

    let s3 = takes_and_gives_back(s2); // s2 is moved into
    // takes_and_gives_back, which also
    // moves its return value into s3
    println!("{s1} {s3}");

    let s4 = String::from("Ajay");

    let (s5, len) = calculate_length(s4);
    println!("The length of '{s5}' is {len}.");

    fn gives_ownership() -> String {
        let some_string = String::from("Hello");
        some_string
    }

    fn takes_and_gives_back(a_string: String) -> String {
        a_string
    }

    fn calculate_length(s: String) -> (String, usize) {
        let length = s.len();
        (s, length)
    }
}
