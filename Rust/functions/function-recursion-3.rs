/*
 * factorial : The factorial of a number is the number multiplied by every whole number below it, down to 1.
 * For example, the factorial of 5 is 5 * 4 * 3 * 2 * 1, which is 120.
 */

fn factorial(number: u64) -> u64 {
    if number > 1 {
        number * factorial(number - 1)
    } else {
        1
    }
}

fn main() {
    println!("{}", factorial(5));
}
