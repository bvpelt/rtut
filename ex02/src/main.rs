// main.rs
use clap::Parser;
use std::env;
use std::io::{self, Write};

/// A simple file processor — this doc comment becomes the help text
#[derive(Parser, Debug)]
#[command(name = "processor", version, about)]
struct Args {
    /// Input file to process
    #[arg(short, long)]
    input: String,

    /// Output file (defaults to stdout)
    #[arg(short, long)]
    output: Option<String>,

    /// Enable verbose logging
    #[arg(short, long, default_value_t = false)]
    verbose: bool,

    /// Number of worker threads
    #[arg(short = 'j', long, default_value_t = 4)]
    threads: usize,
}

fn main() {
    println!("Hello, World!");

    console_input();

    command_line_args();

    show_env_variable();

    show_env_variables();

    show_clap_args();
}

fn console_input() {
    // Reading a line of input
    print!("Enter your name: ");
    io::stdout().flush().unwrap(); // flush because print! doesn't auto-flush

    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    let name = name.trim(); // remove trailing newline
    println!("Hello, {name}!");

    // Parsing input
    print!("Enter a int number: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");
    match input.trim().parse::<i32>() {
        Ok(number) => println!("You entered: {number}"),
        Err(_) => println!("That's not a valid number."),
    }

    // Parsing input
    print!("Enter a real number: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");
    match input.trim().parse::<f64>() {
        Ok(number) => println!("You entered: {number}"),
        Err(_) => println!("That's not a valid number."),
    }
}

fn command_line_args() {
    let args: Vec<String> = env::args().collect();
    //  args[0] = program name (like C#'s Assembly name)
    //  args[1..] = actual arguments

    if args.len() < 2 {
        eprintln!("Invalid input!");
        eprintln!("Usage: {} <filename>", args[0]); // eprintln! → stderr
        std::process::exit(1);
    }
    // let filename = &args[1];
    //println!("Argument {filename}");

    for (i, arg) in args.iter().enumerate() {
        println!("Argument {i}: {arg}");
    }
}

fn show_env_variable() {
    let db_url = env::var("DATABASE_URL").unwrap_or_else(|_| "localhost".to_string());
    println!("DATABASE_URL: {db_url}");
}

fn show_env_variables() {
    println!("Environment Variables:");
    for (key, value) in env::vars() {
        println!("{key}: {value}");
    }
}

fn show_clap_args() {
    let args = Args::parse(); // auto-parses, validates, generates --help

    if args.verbose {
        println!("Input:   {}", args.input);
        println!("Output:  {:?}", args.output);
        println!("Threads: {}", args.threads);
    }
}
