use std::fmt::format;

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


   println!("sum :{}",add(5,10));


   //-----------------Control Flow in Rust-----------------
   //1. if-else statement
    let number= 6;
    if number%4==0 {
        println!("number is divisible by 4");
    } else if number%3==0 {
        println!("number is divisible by 3");
    } else if number%2==0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4,3,2");
    }
    //single line if else statement
    let  result :&str = if(number%2==0) {"even"} else {"odd"};
    println!("number is {}",result);

    //2. loop statement
    //In Rust, the loop statement is used to create an infinite loop. The loop will continue to execute until it is explicitly broken out of using the break statement.
    let mut count=0;
   let ans:i32= loop {
        count+=1;
        if count==5 {
            break count *2; 
        }
    };
    println!("The value of ans is:{}",ans);    


    //3. while statement
    let mut number=3;
    while number!=0 {
        number-=1;
        println!("{}!",number);     
    } 

    //4. for statement
    let a=[10,20,30,40,50];
    for element in a {
        println!("the value of element is:{}",element);
    }
    //for statement with range
    for num in 1..4{
        println!("the value of num is:{}",num);
    }

    //--Ownership and Borrowing in Rust--
    //In Rust, ownership is a set of rules that governs how a Rust program manages memory
    let s1=String::from("hello");
    let s2=s1; //s1 is moved to s2, so s1 is no longer valid
    //println!("s1 is:{}",s1); //this will give an error because s1 is no longer valid
    //at a time, only one variable can own a value. When the owner goes out of scope, the value will be dropped.
    println!("s2 is:{}",s2);
    //To fix this, we can use the clone method to create a deep copy of the value.
    let s3=s2.clone();
    println!("s2 ={} ,s3 = {}",s2,s3);

    //----References and Borrowing in Rust----
    //In Rust, references allow you to refer to some value without taking ownership of it.
    let mut s4=String::from("hello");
    let len=calculate_length(&s4); //&s4 is a reference to s
    println!("The length of '{}' is {}.", s4, len);


    //----Mutable References in Rust----
    //In Rust, mutable references allow you to change the value of a variable through a reference
    let s5= &mut s4;
    let s6=&mut s4 ;
    //we cannot have multiple mutable references to a variable in the same scope. This is because it can lead to data races, where two or more references try to change the value of a variable at the same time.
    //Its beneficial because it prevents data races at compile time, which can lead to undefined behavior and hard-to-find bugs.
    //for example in real world, if we have a bank account and two people are trying to withdraw money from the same account at the same time, it can lead to a data race and cause the account to go into negative balance. But if we have only one mutable reference to the account, then only one person can withdraw money at a time, which prevents data races.
    //as compared to java, where we can have multiple mutable references to a variable in the same scope, which can lead to data races and undefined behavior.
  //  println!("{}  ,{}",s5,s6);
    println!("The value of s6 is:{}",s6);
 //Differnce between  let mut s4=String::from("hello");  and let mut s4="hello" is 
  let user1= User{
    username:String::from("Harsh") ,
    age:25,
    isActive:true
  }; 
  println!("username is: {} , age is: {} , isActive is: {}",user1.username,user1.age,user1.isActive);

  //impl block is used to define methods for a struct. Methods are functions that are associated with a struct and can be called on instances of that struct.
  println!("user1 description: {}",user1.describe());
  impl User {
    fn describe(&self) ->String{
        format!("{}  is {} years old and  is  {}" ,self.username , self.age ,self.isActive)

    }
  }

  //-----------------Enum in Rust-----------------
enum Message{
    Text(String),
    Move{x:i32,y:i32},
    MoveBox(i32 ,i32)
}

let messageText=Message::Text(String::from("Harsh"));
let messageMove=Message::Move{x:10, y:20};
let messageMoveBox=Message::MoveBox(30,40);
match messageMove{
    Message::Text(text)=>{
        println!("Message is: {}",text);
    }
    Message::Move{x,y}=>{
        println!("Message is: Move to ({},{})",x,y);
    
    }
    Message::MoveBox(x,y)=>{
        println!("Message is: MoveBox to ({},{})",x,y);
    }
}
let hello = String::from("Anjali");
let   isName: Option<&str> = validate_name(&hello);
println!("isName is: {:?}",isName);
}
fn add(x:i32 , y:i32)->i32  {
    return x+y;
}

fn calculate_length(s:&String)->usize { //&String is a reference to a String
    return s.len();
}


// Option in funcgtion return type
fn validate_name(name: &String)->Option<&str>{
    if name=="Anjali"{
        println!("Voyager..");
        return Some("Voyager Detected")
    }
    else{
      None
    }
}




struct  User{
    username:String , 
    age:i32,
    isActive: bool
}