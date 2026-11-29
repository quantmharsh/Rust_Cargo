const  maxp:u32= 10_100;
fn main() {
    //println is a macro that prints text to the console .so thats why we use the ! after println
    //macros are a way of writing code that writes other code, which is known as metaprogramming.
    println!("Hello, world!");
    //variables are immutable by default in rust, so we need to use the mut keyword to make a variable mutable.
    let x = 5;
    println!("The value of x is:{}",x);
    //But if we want to change the value of x, without using mut .we need to use the shadowing feature of rust, which allows us to declare a new variable with the same name as a previous variable.
    let x=x*5;
    println!("The value of x after shadowing is:{}",x);

    let mut y=10;  
    println!("The value of y is:{}",y);
    y= 15;
    println!("The value of y after mutation is:{}",y);

    print!("the value of maxp is:{}",maxp);

}
