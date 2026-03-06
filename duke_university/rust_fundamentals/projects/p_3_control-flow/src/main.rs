use std::io;

fn input(value:  &mut String, message:&str){
println!("{}",message);
io::stdin()
    .read_line(value)
    .expect("Please Enter Proper value");
    value.truncate(value.trim_end().len()); //remove endling
}

fn main() {
    
    let mut name = String::new();
    
    let prompt: &str="Please enter your Name";
    
    input(&mut name,prompt);

    let proceed=true;

    if proceed {
        println!("Proceeding!");
        println!("👋 Hi {name}")
              }

    let prompt: &str="Please Enter your marks";

    let mut marks= String::new();
    
    println!("What is the new value : - {}",marks);

    input(&mut marks, prompt);
    
    let marks: u32 = marks.parse().expect("Please Enter Non-Negative Numbers Only");

    // if marks> 95 {
    //     println!("A+");
    // }else if marks >80 {
    //     println!("A");
    // }else if marks >70 {
    //     println!("B");
    // }else if marks >60 {
    //     println!("C");
    // }else if marks >50 {
    //     println!("D");
    // }else if marks >35 {
    //     println!("E");
    // }else{
    //     println!("Fail");
    // }

    // We can also store this into variable
    let result = if marks> 95 {
        "A+"
    }else if marks >80 {
        "A"
    }else if marks >70 {
        "B"
    }else if marks >60 {
        "C"
    }else if marks >50 {
        "D"
    }else if marks >35 {
        "E"
    }else{
        "Fail"
    };

    println!("Result: {}",result);
}
