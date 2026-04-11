use std::io;

// Create Simple Input you data application which just ask input


fn main(){

    let mut input = String::new();

    while input.trim() != "stop" {
        input.clear();
        println!("Please Enter a World (Type 'stop' to exit):");
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read Input");
        println!("You Entered:{}",input);
    }

    println!("GoodBye");
}