use std::io;

fn _sec1(){

    println!("
    What is Shadowing?
    Shadowing occurs when a variable declared in an inner scope has the same name as one in an outer scope,
    causing the inner variable to hide (or \"shadow\") the outer/previous one.    
    ");

    let x = 5;
    println!("x: {}", x);         // 5 

    let x = x + 84;         // Shadows outer x
    println!("x: {}", x);       // 6

    {
        let x = x * 2;     // Inner shadow
        println!("x: {}", x);   // 12
    }                           // Inner x drops
    println!("x: {}", x);       // 6 (outer reaccessible)

    let health= if x>=90 {"good"} else {"bad"}; // on the fly variable declaration strongly type language so make sure to use this care fully.
    
    println!("{}",health);


}



fn main(){
    // sec1()
    // This project we will loop until x>n value.

    
    let mut x=1;

    let mut n:String=String::new();

    println!("Please Enter The Number");
    io::stdin()
        .read_line(&mut n)
        .expect("Value is incorrect");
        
    let n: u128 = loop {
        match n.trim().parse() {
            Ok(num) => break num,
            Err(e) => {
                println!("Please enter Non-Negative Value Example 0-9 \n Error Type: {}", e);
                // Re-read input here in full loop
                n.clear();
                // std::io::stdin().read_line(&mut input).unwrap();
                continue;
            },
        }
    };

    loop{
     println!("x is {}", x);
     x+=1;
     if x>n {
        break;
     }

    }


}