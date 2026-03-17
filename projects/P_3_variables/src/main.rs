fn main() {
let x = 5;
let x = x+1;
println!("Value of X {x}");
{
    let x=x*x;
    
    println!("Value of X Multiplyed by X\n{}",x);
}
println!("Value of X {x}");
}
