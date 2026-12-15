pub fn slice(){
    let mut s = String::from("Hello World");
    let len = s.len();

    let hello = &s[0..5];
    let world = &s[6..11];
    println!("Hello {hello} World {world}");// We can print here after referencing, before clear
    let word = find_first_word(&s);
    
    println!("String {s} Result {word}");
    
    s.clear();
    // 
    s = String::from("kjahsdagkabcaksd");


    
    println!("Length of {s} is {len}");
    // Result should be 16 but it is returning 11 that is the issue
    // That is the reason we use slice.
    
    println!("Hello {hello} World {world}");// cannot print here after clear, because it is referenced
}

// fn first_word(s: &String) -> usize{
//     let bytes = s.as_bytes();
//     for (i, &item) in bytes.iter().enumerate(){
//         if item == b' '{
//             return i;
//         }
//     }
//     s.len()
// }

fn find_first_word(s: &String) -> &str{
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate(){
        if item == b' '{
            return &s[..i];
        }
    }
    &s[..]
}