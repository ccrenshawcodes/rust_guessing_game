//  std = standard library; io = input output.
//  we're using the input/output library from the standard library.
use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new(); //creates a new, empty instance of String

        //  uses the Standard Input (Stdin) function from the io library
        io::stdin()
            //  read_line is a method on stdin.
            //  it takes what the user types and appends it to its argument string
            //  the & is a "reference"
            .read_line(&mut guess)
            //  read_line returns a "result" enum value;
            //  "expect" is a method on "result"'s value.
            //  "expect" will return the text in its argument if Result = "Err"
            //  and will return the value that "Ok" is holding if Result = "Ok"
            //  In a real program, we would put code into "expect"'s argument to handle errors.
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        //  cmp compares two values:
        //  it's appended to the first, and takes the second as an arg
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
