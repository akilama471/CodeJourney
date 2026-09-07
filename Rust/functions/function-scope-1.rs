fn my_func() {
    let message = "Hello!"; // FUnction level Variable
    println!("{}", message);
}
my_func();

// Wrong : cant access varible inside of function scope directly.
println!("{}", message);
