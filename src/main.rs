mod ast;
mod interpreter;
mod lexer;
mod parser;

use interpreter::Interpreter;
use parser::Parser;
use std::io::Write;

fn run(input: &str, interpreter: &mut Interpreter) -> Result<i32, String> {
    let ast = Parser::new(input)?.parse()?;
    println!("{:?}", ast);
    interpreter.interpret(&ast)
}

fn main() {
    let mut interpreter = Interpreter::new();
    println!("Enter your code (type 'exit' to quit):");

    loop {
        print!("> ");
        std::io::stdout().flush().ok();

        let mut input = String::new();
        match std::io::stdin().read_line(&mut input) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }
        if input == "exit" {
            break;
        }

        match run(input, &mut interpreter) {
            Ok(result) => println!("Result: {}", result),
            Err(error) => eprintln!("Error: {}", error),
        }
    }
}
