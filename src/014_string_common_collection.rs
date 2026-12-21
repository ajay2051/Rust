use unicode_segmentation::UnicodeSegmentation;
pub fn string_result() {
    let hello = String::from("नमस्ते");
    // Updating a string
    let mut s = String::from("Hello");
    s.push_str("World");

    let mut s1 = String::from("Hello");
    let s2 = "World";
    s1.push_str(s2);
    println!("s2 is {s2}");

    // Concatenating with + or format!
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{s1}-{s2}-{s3}");
    for e in hello.graphemes(true).collect::<Vec<&str>>() {
        println!("E = {e}");
    }
    println!("{hello}");
}
