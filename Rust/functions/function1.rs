// fn : Function Define Keyword

fn function_name() {
    // function code
}

/*
 * Function : Simple FUnction
 */
fn say_hello(){
    println!("Hello from function");
}
say_hello();// call  function by name

/*
 * Function : with parameeters
 */
fn greet(name: &str){
    prinln!("Hello, {}!", name);
}
greet("John");

/*
 * Function : Return value
 * use "->" symbol in the function header to show what type of value will be returned.
 */
fn add(a: i32, b: i32) -> i32 {
    return a + b;
}

let sum = add(3,4);
prinln!("Sum is: {}", sum);
