fn main() {
    let mut num = 10;

    while num <= 10 {
        if num == 6 {
            num += 1;
            continue;
        }

        println!("Number : {}", num);
        num += 1;
    }
}
