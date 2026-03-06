
fn main(){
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