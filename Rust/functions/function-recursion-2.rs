// without return keyword
fn sum1(number: i32) -> i32 {
    if number > 0 {
        number + sum(number - 1)
    } else {
        0
    }
}

// with return keyword
fn sum2(number: i32) -> i32 {
    if number > 0 {
        return number + sum(number - 1);
    } else {
        0
    }
}

fn main() {
    let result1 = sum1(10);
    let result2 = sum2(10);
    println!("{}", result1);
    println!("{}", result2);
}
