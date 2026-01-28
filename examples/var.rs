#![allow(unused)]

// constants
const NUM: u32 = 1;

fn main() {
    // immutable by default
    // use mut to make mutable

    let mut x = 1;
    x += 1;
    //  type inference
    let y: i32 = -1;
    let z = -1;

    // shadowing

    let x: i32 = 1;
    let x: i32 = 2;
    let x: bool = true;

    //  type placeholder
    let x: _ = 1234;

    let x = 1;
    println!("x is {x}");
}
