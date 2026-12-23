use std::collections::HashMap;

pub fn hash_map_result() {
    // Creating new hash maps
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Blue"), 25);
    scores.insert(String::from("Yellow"), 50);
    // Adding a Key and Value if key isn't present
    scores.entry(String::from("Yellow")).or_insert(75);
    println!("Scores {:?}", scores);
    // Accessing values in a Hash map
    let team_name = String::from("Blue");
    let score = scores.get(&team_name).copied().unwrap_or(0);
    println!("Score {:?}", score);
    for (key, value) in &scores {
        println!("{key}: {value}");
    }
    // Updating a value based on the old value
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1
    }
    println!("{map:?}");
}
