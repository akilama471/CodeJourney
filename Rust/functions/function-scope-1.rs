/*
 * Variable Inside a Function
 */
fn my_func() {
    let message = "Hello!"; // FUnction level Variable
    println!("{}", message);
}
my_func();

// Wrong : cant access varible inside of function scope directly.
println!("{}", message);

/*
 * Variable Inside a Block
 */
let score = 80;

if score > 50 {
    let result = "Pass";
    println!("Result: {}", result);
}

// wrong : cant access result. is it inside of if block.
println!("Result: {}", result);


/*
 * Variables in the Same Scope
 */
let x = 5;
let x = 10; // this one repalce first x =5.
println!("x is: {}", x); // prints 10

/*
 * Variables in the Diffrent Scope
 */
let x = 5;
{
  let x = 10;
  println!("Inside block: {}", x);
}
println!("Outside block: {}", x);
