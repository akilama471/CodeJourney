fn main() {
    let name: &str = "Akila";
    let mut age: u8 = 27;
    let country: &str = "Sri Lanka";

    let mark: f64 = 95.8;
    let active: bool = false;

    age = age + 1;

    println!("=======================");
    println!("=====Student Report====");
    println!("=======================");
    println!(" ");
    println!("Name    : {}", name);
    println!("Age     : {}", age);
    println!("Country : {}", country);
    println!("=======================");
}
