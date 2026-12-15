pub fn references() {
    let s = String::from("Ajay Thakur");

    let l = calculate_length(&s);

    println!("The length of {s} is {l}");

    // No Two references for same ownership
    let mut s = String::from("hello");

//     let r1 = &mut s;
//     let r2 = &mut s;
// 
//     println!("{r1}, {r2}");

    {
        let r1 = &mut s;
    } // r1 goes out of scope here, so we can make a new reference with no problems.
}

fn calculate_length(s: &String) -> usize {
    let length = s.len();
    length
}
