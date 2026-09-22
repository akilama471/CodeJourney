fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn area(width: i32, height: i32) -> i32 {
    return width * height;
}

fn main() {
    greet("Jenny");
    let areaVal = area(4, 5);
    println!("Area: {}", areaVal);
}
