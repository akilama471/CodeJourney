fn main() {
    for i in 1..=2 {
        println!("Outer: {}", i);
        for j in 1..=3 {
            println!("Inner: {}", j)
        }
    }
}
