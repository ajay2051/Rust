struct User {
    email: String,
    username: String,
    sign_in_count: u64,
    active: bool,
}

pub fn create_user() {
    let mut user_1: User = build_user(String::from("ajaythk.94@gmail.com"), String::from("ajay"));
    user_1.username = String::from("hello ajay");
    user_1.username.push_str("thakur");
    let s1 = user_1.username; // hello ajaythakur is moved into s1, so username is empty

    user_1.username = String::from("new username");

    println!("Username is {}", user_1.username);
    println!("Strin 1 {}", s1);

    let user2 = User {
        email: String::from("another@example.com"),
        ..user_1
    }; // All other fields will same as of user_1, only email will update
    // We cannot use user_1 now.
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username: username,
        email: email,
        sign_in_count: 1,
    }
}
