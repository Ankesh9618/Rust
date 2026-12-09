use std::io;
use std::io::Write;

fn main() {

    println!("Welcome to the Todo List for Professionals.");
    println!("[please keep the programe running in order to retain your list history]");

    println!("\nHere are the options to choose from: ");

    

    loop {
        println!("1. Add item to list\n2. Display all items in the list\n3. Mark an item as completed\n4. Remove all completed items from the list\n5. Exit\n");
        print!("Please make a choice of action:   ");
        io::stdout().flush().unwrap();

        let mut choice_str= String::new();
        io::stdin().read_line(&mut choice_str).expect("failed to readline");

        let choice : i32 = choice_str.trim().parse().unwrap();

        match choice {
            1 => println!("add"),
            2 => println!("dis"),
            3 => println!("compl"),
            4 => println!("clear"),
            5 => {
                println!("exit"); 
                break;
            },
            _ => println!("Please enter a valid choice"),
        }
    }
    println!("Thank you for choosing our services");

    // let mut x = 0;

    // let mut y = String::new();
    // print!("Enter a number: ");
    //     io::stdout().flush().unwrap();


    // io::stdin().read_line(&mut y).expect("failed to readline");

    // let mut z : i32= y.trim_end().parse().unwrap();
    // let end = loop{
    //     x += 1 ;
    //     if x ==3 {
    //         break "this is end of loop";
    //     }
    //     z += x;
    //     println!("this is a loop: x {} y {} z {}",x,y.trim(),z);
    // };

    // println!("{}",end);
}