use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main(){

    loop{
    println!("Guess the number!");
    
    let secret_number:u128 =rand::thread_rng().gen_range(1..=10);
    
    println!("The Secret Code will be {secret_number}");
    println!("Please enter the Guess.");

    let mut guess= String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("This is the error at entry point");

    // let guess:u128 = guess.trim().parse().expect("Please Type a Non-Negative Number!");
    let guess:u128 = match guess.trim().parse(){
        Ok(num) => num,
        Err(e) => {
        println!("Please enter Non-Negative Number Example 0-9 \nError Type : - {e}");
        continue
        },
    };

    println!("This is just a {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too Small!  Try again"),
        Ordering::Greater => println!("Too Big"),
        Ordering::Equal => {
            println!("You Win✌");
            break;
        },
        }
    }
}