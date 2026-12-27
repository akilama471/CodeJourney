/*
 * Non changble Fixed string
 */
let name: &str = "Akila";
println!("My name is : {}", name);

/*
 * Changable String
 */
let text1 = "Hello World".to_string();
let text2 = String::from("Hello World!");

/*
 * Change a String : add text
 */
let mut greeting = String::from("Hello");
greeting.push_str(" World");
println!("{}", greeting); // Hello World

/*
 * Change a String : add Char
 */
let mut word = String::from("Hi");
word.push('!');
println!("{}", word); // Hi!

/*
 * Concatenate Strings : combine strings using the format! macro
 */
let s1 = String::from("Hello");
let s2 = String::from("World!");
let s3 = String::from("What a beautiful day!");
let result = format!("{} {} {}", s1, s2, s3);
println!("{}", result);

/*
 * String Length
 */
let name = String::from("John");
println!("Length: {}", name.len()); // 4
