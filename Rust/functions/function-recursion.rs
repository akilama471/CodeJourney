/*
 * Recursion :: means that a function calls itself.
 */

fn countdown(number: i32) {
    // Halting Condition
    // if number = 0, 0 > 0 is false. so function dosent call itself again.
    if number > 0 {
        println!("{}", number);
        countdown(number - 1);
    } else {
        println!("Liftoff!");
    }
}

fn main() {
    countdown(5);
}
