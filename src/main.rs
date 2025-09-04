use std::io::{stdout, Write};
use dialoguer::Input;
use console::Term;

fn main() {
    let term = Term::stdout();
    term.write_line("Hello World!");
    print!("名前を入力: ");
    stdout().flush().unwrap();
    let input = term.read_line().unwrap_or_else(|n| panic!("error: {}", n));
    println!("入力値は: {}", input.trim());
    //println!("print: {}",input);
    //println!("Hello, world!");
    ////let buffer: String = read_buffer();
    //let input = Input::new()
    //    .with_prompt("You")
    //    .interact_text()
    //    .unwrap_or_else(|_| "quit".to_string());
    //println!("Hello {}", input);
}

//fn read_buffer() -> String {
//    let mut buffer = String::new();
//    io::stdin().read_line(&mut buffer).expect("Failed to read line.");
//    buffer.trim().to_string()
//}
