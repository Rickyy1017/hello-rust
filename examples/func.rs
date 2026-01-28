#![allow(unused)]

fn add_with_return(x: u32, y: u32) -> u32 {
    return x + y;
}

fn add(x: u32, y: u32) -> u32 {
    x + y
}

fn print(s: String) {
    println!("{s} {s} {s}")
}

fn main() {
    let x = 12;
    let y = 4;
    let z = add(x, y);

    println!("{x} + {y} = {z}");

    print("young metro".to_string())
}
