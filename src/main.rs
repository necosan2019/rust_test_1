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
}
