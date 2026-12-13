fn main() {
    let mut count = 1;

    let result = loop {
        println!("Hello World!");

        if count == 3 {
            break;
        }

        count += 1;
    };
    printls!("The loop stopped at : {}", result);
}
