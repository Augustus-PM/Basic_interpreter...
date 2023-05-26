mod ast;
mod interpreter;
mod lexer;
mod parser;

use interpreter::Interpreter;
use parser::Parser;

fn main() {
    let mut input = String::new();
    println!("Enter your code:");
    std::io::stdin().read_line(&mut input).unwrap();

    let mut parser = Parser::new(&input);
    let ast = parser.parse();
    println!("{:?}", ast);

    let mut interpreter = Interpreter::new();
    let result = interpreter.interpret(&ast);
    println!("Result: {}", result);

    println!("Do you want to close the window? (y/n)");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    if input.trim() == "y" {
        std::process::exit(0);
    } 
    if input.trim() == "n" {
        main();
    }
}

