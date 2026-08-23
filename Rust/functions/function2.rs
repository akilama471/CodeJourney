// use "->" symbol in the function header to show what type of value will be returned.
fn add(a: i32, b: i32) -> i32 {
    return a + b;
}

let sum = add(3,4);
prinln!("Sum is: {}", sum);
