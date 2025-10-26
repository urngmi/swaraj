use std::env;
use std::fs;
use std::io::{self, Write};
use std::process;

use swaraj::run;

fn print_banner() {
    // Bhagwa orange color (ANSI code: 208 for orange)
    print!("\x1b[38;5;208m");
    println!(r#"
  ███████╗██╗    ██╗ █████╗ ██████╗  █████╗      ██╗
  ██╔════╝██║    ██║██╔══██╗██╔══██╗██╔══██╗     ██║
  ███████╗██║ █╗ ██║███████║██████╔╝███████║     ██║
  ╚════██║██║███╗██║██╔══██║██╔══██╗██╔══██║██   ██║
  ███████║╚███╔███╔╝██║  ██║██║  ██║██║  ██║╚█████╔╝
  ╚══════╝ ╚══╝╚══╝ ╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝ ╚════╝ 
"#);
    print!("\x1b[0m"); // Reset color
    println!("  स्वराज्य (Swaraj) - Marathi Programming Language");
    println!("  Version 0.2.0 | Type 'exit' to quit");
    println!("  ---------------------------------------------------\n");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // No arguments - run REPL
    if args.len() < 2 {
        print_banner();
        run_repl();
        return;
    }

    let command = &args[1];

    match command.as_str() {
        "repl" | "-i" | "--interactive" => {
            print_banner();
            run_repl();
        }
        "-h" | "--help" => {
            print_help(&args[0]);
        }
        "-v" | "--version" => {
            println!("Swaraj (स्वराज्य) v0.2.0");
        }
        _ => {
            run_file(command);
        }
    }
}

fn print_help(program_name: &str) {
    println!("Swaraj (स्वराज्य) - Marathi Programming Language\n");
    println!("USAGE:");
    println!("    {} [OPTIONS] [FILE]\n", program_name);
    println!("OPTIONS:");
    println!("    -h, --help           Show this help message");
    println!("    -v, --version        Show version information");
    println!("    -i, --interactive    Start interactive REPL mode\n");
    println!("EXAMPLES:");
    println!("    {}                   Start REPL mode", program_name);
    println!("    {} program.sw        Run a Swaraj program", program_name);
    println!("    {} -i                Start interactive mode", program_name);
    println!("    {} --version         Show version", program_name);
}

fn run_file(filename: &str) {
    let source = fs::read_to_string(filename).unwrap_or_else(|err| {
        eprintln!("Error reading file '{}': {}", filename, err);
        process::exit(1);
    });

    if let Err(err) = run(source) {
        eprintln!("{}", err);
        process::exit(1);
    }
}

fn run_repl() {
    let mut line_number = 1;

    loop {
        print!("swaraj [{}]> ", line_number);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim();

        // Exit commands
        if input == "baher" || input == "exit" || input == "quit" {
            println!("\n  धन्यवाद! (Dhanyavaad - Thank you!)");
            println!("  Namaste! 🙏\n");
            break;
        }

        if input.is_empty() {
            continue;
        }

        // Help command
        if input == "help" || input == "?" {
            println!("\n  REPL Commands:");
            println!("    exit, quit, baher  - Exit REPL");
            println!("    help, ?            - Show this help");
            println!("    clear              - Clear screen\n");
            println!("  Example code:");
            println!("    samajh x = 42");
            println!("    bol x");
            println!("    prati i madhye 1..5 {{ bol i }}\n");
            continue;
        }

        // Clear command
        if input == "clear" || input == "cls" {
            print!("\x1B[2J\x1B[1;1H");
            print_banner();
            continue;
        }

        match run(input.to_string()) {
            Ok(_) => {}
            Err(err) => eprintln!("  ❌ {}", err),
        }

        line_number += 1;
    }
}
