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


    //--------------Data types in rust-----------------
    //SCALAR TYPES
    //1. Integer types
    let a:u8= 255; //u8 is an unsigned 8-bit integer
    println!("The value of a is:{}",a);
    //2. Floating-point types
    let b:f32= 3.14; //f32 is a 32-bit floating-point number
    println!("The value of b is:{}",b);
    //3. Boolean types
    let c:bool= true; //bool is a boolean type
    println!("The value of c is:{}",c);           
    //4. Character types
    let d:char= 'A'; //char is a character type
    println!("The value of d is:{}",d);
    //5. signed integer types
    let e:i32= -100; //i32 is a signed 32-bit integer
    println!("The value of e is:{}",e);

    //COMPOUND TYPES
    //1. Tuple types
    let f:(&str , i32 ,bool)=("Harsh" ,25 , true); //tuple is a compound type that can hold multiple values of different types
    println!(" {} age is  {} and this is {}" , f.0 , f.1 , f.2);

    //2. Array types
    let g:[i32 ;5]=[10 ,20,30,40,50];
    println!("The value of g is: {:?}",g); //{:?} is used to print the array in debug format
    println!("Value at  index 3 of array g is :{}",g[3]);



}
