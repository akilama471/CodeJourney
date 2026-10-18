fn main() {
    for i in 1..=10 {
        if i == 3 {
            // Skip 3
            continue;
        }
        if i == 5 {
            // Stop Before Printing 5
            break;
        }
        println!(" i is: {}", i);
    }
}
