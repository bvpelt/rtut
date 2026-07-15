use ex05::exercise;

// Rust - Standalone functions
fn add(a: i32, b: i32) -> i32 {
    a + b // No 'return' needed for final expression
}

fn multiply(a: i32, b: i32) -> i32 {
    return a * b; // Explicit return is also fine
}

// Function with mutable reference
fn increment(value: &mut i32) {
    *value += 1;
}

// Rust - Everything can be an expression
fn get_value(condition: bool) -> i32 {
    if condition {
        42 // Expression (no semicolon)
    } else {
        0 // Expression (no semicolon)
    }
    // The if-else block itself is an expression that returns a value
}

// Or even simpler
fn get_value_ternary(condition: bool) -> i32 {
    if condition {
        42
    } else {
        0
    }
}

// No parameters, no return value (returns unit type ())
fn say_hello() {
    println!("Hello!");
}

// Multiple parameters
fn greet(name: &str, age: u32) {
    println!("{} is {} years old", name, age);
}

// Multiple return values using tuple
fn divide_and_remainder(dividend: i32, divisor: i32) -> (i32, i32) {
    (dividend / divisor, dividend % divisor)
}

fn main() {
    println!("Hello, world!");

    let result = add(5, 3);
    println!("5 + 3 = {}", result);

    let mut x = 10;
    increment(&mut x);
    println!("After increment x: {}", x);

    x = multiply(x, x);
    println!("After multiply x: {}", x);

    x = get_value(x < 100);
    println!("After condition x: {} expect 0", x);

    x = get_value_ternary(x == 0);
    println!("After condition x: {} expect 42", x);

    say_hello();

    greet("Jan", 41);

    let mut y = 0;
    (x, y) = divide_and_remainder(21, 8);
    println!(
        "divide_and_remainder(21, 8) - quotient: {} remainder: {}",
        x, y
    );

    x = 5;
    if x > 10 {
        println!("Big number");
    } else if x > 5 {
        println!("Medium number");
    } else {
        println!("Small number");
    }

    // Rust if as expression (like ternary)
    let mut message = if x > 10 { "Big" } else { "Small" };
    println!("message after expression: {message}");

    x = 12;
    // Multiple conditions
    message = if x > 10 {
        "Big"
    } else if x > 5 {
        "Medium"
    } else {
        "Small"
    };
    println!("message after multiple conditions: {message}");

    // Rust loops
    // Range-based for loop
    println!("for loop");
    for i in 0..5 {
        // 0 to 4 (exclusive end)
        println!("{}", i);
    }

    // Iterate over collection
    println!("iterate over collection");
    let numbers = vec![1, 2, 3, 4, 5];
    for num in numbers {
        // Takes ownership
        println!("{}", num);
    }

    // Iterate over references (more common)
    println!("iterate over references");
    let numbers = vec![1, 2, 3, 4, 5];
    for num in &numbers {
        // Borrows elements
        println!("{}", num);
    }

    // While loop
    println!("while loop");
    let mut count = 0;
    while count < 3 {
        println!("{}", count);
        count += 1;
    }

    // Infinite loop with break
    println!("loop til break");
    let mut counter = 0;
    loop {
        if counter >= 3 {
            break;
        }
        println!("{}", counter);
        counter += 1;
    }

    // Rust loop control
    println!("loop control");
    for i in 0..10 {
        if i == 3 {
            continue;
        }
        if i == 7 {
            break;
        }
        println!("{}", i);
    }

    // Loop labels (for nested loops)
    println!("nested loops");
    'outer: for i in 0..3 {
        'inner: for j in 0..3 {
            if i == 1 && j == 1 {
                break 'outer; // Break out of outer loop
            }
            println!("i: {}, j: {}", i, j);
        }
    }

    exercise();
}
