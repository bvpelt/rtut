use ex03::exercise;
use std::any::Any;
use std::fs::File;

fn main() {
    println!("Hello, world!");

    variable_declaration();

    show_counter();

    variable_sizes().expect("Failed to get variable sizes");

    string_variables();

    show_output();

    show_traits();

    show_numeric_conversions();

    show_string_conversion();

    show_up_down_casting();

    exercise();
}

fn variable_declaration() {
    // Rust - Variables are immutable by default
    let count = 0; // Immutable by default
    // count = 5;            // ❌ Compile error: cannot assign twice to immutable variable
    println!("Count: {count}");

    let mut count = 0; // Explicitly mutable
    count = 5; // ✅ Works
    println!("Count: {count}");

    const BUFFER_SIZE: usize = 1024; // Compile-time constant
    println!("Buffer size: {BUFFER_SIZE}");
}

#[derive(Debug, Clone)]
pub struct Counter {
    value: i32, // Private by default
}

impl Counter {
    pub fn new() -> Counter {
        Counter { value: 0 }
    }

    pub fn increment(&mut self) {
        // &mut needed for mutation
        self.value += 1;
    }

    pub fn get_value(&self) -> i32 {
        self.value
    }
}

fn show_counter() {
    println!("Counter example:");
    let mut counter = Counter::new();
    counter.increment();
    println!("Counter value: {}", counter.get_value());
    println!("Counter value: {:?}", counter);
}

fn variable_sizes() -> std::io::Result<()> {
    println!("Variable sizes:");
    let array_index: usize = 0; // Like size_t in C
    println!("Array index: {array_index}");
    let file = File::open("src/main.rs")?; // Open het bestand
    let metadata = file.metadata()?; // Haal metadata op
    let file_size: u64 = metadata.len(); // Grootte als u64
    println!("File size: {file_size}");

    // Rust - automatic type inference
    let name = "John"; // &str (string slice)
    let count = 12; // i32 (default integer)
    let price = 19.99; // f64 (default float)

    // Explicit type annotations
    let count: u32 = 42; // shadowing, previous declaration of count is shadowed
    let price: f32 = 29.99; // shadowing, previous declaration of count is shadowed

    println!("Name: {name}, Count: {count}, Price: {price}");

    let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // Stack array, fixed size
    let mut list: Vec<i32> = Vec::new(); // Heap vector, dynamic size

    for number in numbers.iter() {
        println!("Number: {number}");
    }

    list.push(10);
    list.push(20);
    list.push(30);
    println!("List size: {}, content: {:?}", list.len(), list);
    Ok(())
}

// Function that accepts any string type
fn greet(name: &str) {
    // Accepts both String and &str
    println!("Hello, {}!", name);
}

// Function that returns owned string
fn create_greeting(name: &str) -> String {
    format!("Hello, {}!", name) // format! macro returns String
}

fn string_variables() {
    println!("String variables:");
    // 1. &str (string slice) - like ReadOnlySpan<char> in C#
    let name: &str = "John"; // String literal (immutable, borrowed)

    // 2. String - like StringBuilder or mutable string
    let mut greeting = String::new(); // Empty string
    greeting.push_str("Hello, "); // Append
    greeting.push_str(name); // Append
    println!("Greeting 1: {greeting}");

    // Or create directly
    greeting = String::from("Hello, Karel"); // greeting is mutable, so we can reassign
    println!("Greeting 2: {greeting}");

    greeting = "Hello, Peter".to_string(); // greeting is mutable, so we can reassign Convert &str to String
    println!("Greeting 3: {greeting}");

    let literal = "John"; // &str
    let owned = String::from("Jane"); // String

    greet(literal); // Works
    greet(&owned); // Works (borrow String as &str)
    greet("Bob"); // Works

    let name: String = create_greeting("Karel");
    println!("Greeting 4: {name}");

    // &str is like ReadOnlySpan<char> - a view into string data
    // String is like a char[] that you own and can modify

    let borrowed: &str = "I don't own this data";
    let owned: String = String::from("I own this data");
    println!("Borrowed: {borrowed}, Owned: {owned}");

    // Convert between them
    let owned_copy: String = borrowed.to_string(); // Copy to owned
    let borrowed_view: &str = &owned; // Borrow from owned
    println!("Owned copy: {owned_copy}, Borrowed view: {borrowed_view}");
}

fn show_output() {
    println!("Output examples:");
    // Rust output — all macros (note the !)
    print!("no newline"); // → stdout, no newline
    println!("--- with newline"); // → stdout + newline
    eprint!("to stderr"); // → stderr, no newline  
    eprintln!("--- to stderr with newline"); // → stderr + newline

    // String formatting (like $"" interpolation)
    let name = "Alice";
    let age = 30;
    println!("{name} is {age} years old"); // Inline variable capture (Rust 1.58+)
    println!("{} is {} years old", name, age); // Positional arguments

    // format! returns a String instead of printing
    let msg = format!("{name} is {age} years old");
    println!("Formatted message: {msg}");

    let price: f32 = 29.99;
    let count: u32 = 42;
    let value: i32 = 123;
    let hex: u8 = 0xFF;
    let bits: u8 = 0b1010;

    // Rust format specifiers
    println!("{price:.2}"); // 2 decimal places:  29.99
    println!("{count:05}"); // Zero-padded, width 5: 00042
    println!("{value:>10}"); // Right-aligned, width 10
    println!("{value:<10}"); // Left-aligned, width 10
    println!("{value:^10}"); // Center-aligned, width 10
    println!("{hex:#X}"); // Hex with prefix: 0xFF
    println!("{hex:08X}"); // Hex zero-padded: 000000FF
    println!("{bits:#010b}"); // Binary with prefix: 0b00001010
    println!("{big}", big = 1_000_000); // Named parameter
}

fn show_traits() {
    println!("Trait examples:");

    #[derive(Debug)] // Auto-generates Debug output
    struct Point {
        x: f64,
        y: f64,
    }

    let p = Point { x: 1.5, y: 2.7 };

    println!("{:?}", p); // Point { x: 1.5, y: 2.7 }   — compact debug
    println!("{:#?}", p); // Point {                     — pretty debug
    //     x: 1.5,
    //     y: 2.7,
    // }
    // println!("{}", p);  // ❌ ERROR: Point doesn't implement Display

    // Implement Display for user-facing output:
    use std::fmt;

    impl fmt::Display for Point {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "({}, {})", self.x, self.y)
        }
    }

    println!("{}", p); // (1.5, 2.7)  — user-friendly
}

fn show_numeric_conversions() {
    println!("Numeric conversion examples:");

    // Rust — ALL numeric conversions are explicit
    let small: i32 = 42;
    println!("Small: {small}");
    let big: i64 = small as i64; // Widening: explicit with 'as'
    println!("Big: {big}");
    let d: f64 = small as f64; // Int to float: explicit
    println!("D: {d}");
    let truncated: i32 = 3.14_f64 as i32; // Narrowing: 3 (truncates)
    println!("Truncated: {truncated}");
    let b: u8 = 300_u16 as u8; // Overflow: wraps to 44 (like C# unchecked) 300%256 = 44
    println!("B: {b}");

    // Safe conversion with TryFrom
    use std::convert::TryFrom;
    let safe: Result<u8, _> = u8::try_from(300_u16); // Err — out of range
    println!("Safe: {safe:?}");
    let ok: Result<u8, _> = u8::try_from(42_u16); // Ok(42)
    println!("Ok: {ok:?}");

    // String parsing — returns Result, not bool + out param
    let parsed: Result<i32, _> = "42".parse::<i32>(); // Ok(42)
    println!("Parsed: {parsed:?}");
    let bad: Result<i32, _> = "abc".parse::<i32>(); // Err(ParseIntError)
    println!("Bad: {bad:?}");

    // With turbofish syntax:
    let n = "42".parse::<f64>().unwrap(); // 42.0
    println!("N: {n}");

    let m: f64 = "42.0.0".parse::<f64>().unwrap_or_else(|_| -9.9999e99); // 0
    println!("M: {m}");
}

fn show_string_conversion() {
    println!("String conversion examples:");

    // Rust — to_string() via Display, parse() via FromStr
    let n: i32 = 42;
    println!("N: {n}");
    let s: String = n.to_string(); // "42" (uses Display trait)
    println!("S: {s}");
    let formatted = format!("{n:X}"); // "2A"
    println!("Formatted: {formatted}");
    let formatted = format!("0b{n:b}");
    println!("Formatted: {formatted}");
    let back: i32 = s.parse().unwrap(); // 42 or panics
    println!("Back: {back}");
    let result: Result<i32, _> = s.parse(); // Ok(42) — safe version
    println!("Result: {result:?}");

    // &str ↔ String conversions (most common conversion in Rust)
    let owned: String = "hello".to_string(); // &str → String
    println!("Owned: {owned}");
    let owned2: String = String::from("hello"); // &str → String (equivalent)
    println!("Owned2: {owned2}");
    let borrowed: &str = &owned; // String → &str (free, just a borrow)
    println!("Borrowed: {borrowed}");
}

// 1. Trait for polymorphism (must include `Any` for downcasting)
trait Animal: Any {
    fn make_sound(&self);
}

// 2. Concrete types
struct Dog;
struct Cat;

impl Animal for Dog {
    fn make_sound(&self) {
        println!("Woof!");
    }
}

impl Animal for Cat {
    fn make_sound(&self) {
        println!("Meow!");
    }
}
fn show_up_down_casting() {
    println!("Upcasting and downcasting examples:");

    // Upcasting: Dog -> Box<dyn Animal>
    let animal: Box<dyn Animal> = Box::new(Dog);
    animal.make_sound();

    // Downcasting with Any
    let animal_any: Box<dyn Any> = Box::new(Dog);
    //if let Some(dog) = animal_any.downcast_ref::<Dog>() {
    if let Some(Dog) = animal_any.downcast_ref::<Dog>() {
        println!("Successfully downcast to Dog");
    }

    // Enum approach (recommended)
    enum AnimalEnum {
        Dog(Dog),
        Cat(Cat),
    }

    let animal_enum = AnimalEnum::Dog(Dog);
    match animal_enum {
        AnimalEnum::Dog(_) => println!("It's a dog!"),
        AnimalEnum::Cat(_) => println!("It's a cat!"),
    }
}
