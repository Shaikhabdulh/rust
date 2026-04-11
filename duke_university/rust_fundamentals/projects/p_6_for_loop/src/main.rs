use std::io::{self, Write};
use std::{thread, vec};
use std::time::Duration;


fn main(){

    let mut input=String::new();
    
    println!("Enter Your Value");
    io::stdin()
        .read_line(&mut input)
        .expect("Input is invalid");
    
    // Type casting or type conversion
    let input:u128 = input.trim().parse().expect("Please Type a Non-Negative Number!");
    // Shadowing and changin the type of input variable and then 
    // first trim means removing enter \n and tab \t
    // then use parse to return new or another type of variable
    // expect to fire error if the user entered wrong value(Developer Controlled Error)
    
    
    // it exclude 20 by default
    for i in 1..input{
        println!("i = {}", i);
    }

    println!("\nThis exclude last digit as for not in our case it is {}\n",input);

    // it will include 10
    for i in 1..=input{
        println!("i = {}", i);
    }
             
    println!{"\nNow in reverse for loop"}

    for i in (0..=input).rev() {
        if i < 1 {
            print!("\x1B[2K\r Boom 🤯");
        } else if i < 3 {
            print!("\x1B[2K\r Count Down : {} Beep 💣", i);
        } else {
            print!("\x1B[2K\r Count Down : {}", i);
        }

        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(100));
    }
    println!(); // move to next line after done

    println!("\nNow We iterate over vectore");
    
    let mut numbers:Vec<u128> = vec![];

    if input>1{
        for i in 1..=input {
            numbers.push(i);
        }
        println!("our vector is = {:?}",numbers);
    }else{
        // let numbers = vec![1,2,3,4,5]; this will create new shadow or new variable which works on this perticuler section or under the scop of "{..}"
        numbers=vec![1,2,3,4,5];
        println!("we are considering default value which is \n Vector = {:?}",numbers);
    }

    for n in numbers{
        println!("Working on each Number : {}",n);
    }

}