fn main() {
    let mut count = 5;

    // Write your code here
    while count > 0 {
        if count == 3 {
            count -= 1;
            continue;
        }
        println!("{}", count);
        count -= 1;
    }
    println!("Liftoff!");
}
