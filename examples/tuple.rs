#![allow(unused)]


// Tuple = fixed state, mixed types, known at compile time

fn main() {
    let t: (bool, char, u32) = (false, 's, 8);
    println!("{}, {}, {}", t.0, t.1, t.2);
    // empty tuple = unit type
    let t = ();
    // nested tuple
    // destructuring a tuple 
    // Funtion that return multiple values using a tuple
}