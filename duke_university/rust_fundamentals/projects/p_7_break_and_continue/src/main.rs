use std::io;

fn input_taker(mut input_type:String,) {
    let mut input:String = String::new();
    
    io::stdin()
    .read_line(&mut input)
    .expect("Invalid Input");

    if input_type != "str"{
    let input:u128 =input.trim().parse().expect("Type Conversion Failed");
    println!("Converted into integer");
    }
    
    return (input);
    
}

fn main(){
    
    // even value finder

    let mut input=String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Input value is not valid");
        
    let input:u128 =input.trim().parse().expect("Type Conversion Failed");

    



}
