// fn : Function Define Keyword

fn function_name() {
    // function code
}

// Simple Function
fn say_hello(){
    println!("Hello from function");
}
say_hello();// call  function by name

// FUnction with parameeters
fn greet(name: &str){
    prinln!("Hello, {}!", name);
}
greet("John");
