use itertools::Itertools;

// Rust - Same expressiveness, zero runtime overhead
struct DataProcessor {
    data: Vec<i32>,
}

impl DataProcessor {
    fn process_large_dataset(&mut self) {
        // Zero-cost abstractions
        for i in 0..10_000_000 {
            self.data.push(i * 2); // No GC pressure
        }
        // Deterministic performance
    }
}
// Runtime: Consistent (~30ms)
// Memory: ~40MB (exact allocation)
// Predictability: High (no GC)

// Rust - Compile-time safety with zero runtime cost
struct SafeOperations;

impl SafeOperations {
    // Compile-time null safety, no runtime checks
    fn process_array(array: &[i32]) -> Option<String> {
        array.first().map(|x| x.to_string())
        // No null references possible
        // Bounds checking optimized away when provably safe
    }

    fn process_concurrently() {
        use std::sync::{Arc, Mutex};
        use std::thread;

        let data = Arc::new(Mutex::new(Vec::new()));

        // Data races prevented at compile time
        let handles: Vec<_> = (0..5000)
            .map(|i| {
                let data = Arc::clone(&data);
                thread::spawn(move || {
                    data.lock().unwrap().push(i);
                })
            })
            .collect();

        let mut handle_count = 0;
        let maxhandles = handles.capacity();
        for handle in handles {
            handle.join().unwrap();
            handle_count += 1;
        }
        println!(
            "Processed {} items concurrently, max handles: {}",
            handle_count, maxhandles
        );
    }
}

// Rust - Null safety guaranteed at compile time

struct Profile {
    display_name: Option<String>,
}

struct User {
    name: String,
    profile: Option<Profile>,
}
struct UserService;

impl UserService {
    fn get_user_display_name(user: &User) -> Option<String> {
        user.profile
            .as_ref()?
            .display_name
            .as_ref()
            .map(|name| name.to_uppercase())
        // Compiler forces you to handle None case
        // Impossible to have null pointer exceptions
    }

    fn get_display_name_safe(user: Option<&User>) -> String {
        user.and_then(|u| u.profile.as_ref())
            .and_then(|p| p.display_name.as_ref())
            .map(|name| name.to_uppercase())
            .unwrap_or_else(|| "Unknown".to_string())
        // Explicit handling, no surprises
    }
}

// Rust — ADTs + exhaustive matching = compile-time proof
enum Shape {
    Circle { radius: f64 },
    Rectangle { w: f64, h: f64 },
    Triangle { a: f64, b: f64, c: f64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Order {
    id: u32,
    name: String,
    total: i32,
}

#[derive(Debug, Copy, Clone)]
struct OrderSummary {
    id: u32,
    total: i32,
}

fn main() {
    println!("Hello, world!");

    show_data_processor();

    show_safe_operations();

    show_user_service();

    show_area_calculation();

    show_immutable_config();

    show_functional();
}

fn show_data_processor() {
    let mut processor = DataProcessor { data: Vec::new() };
    let timestamp = std::time::Instant::now();
    processor.process_large_dataset();
    let duration = timestamp.elapsed();
    println!("Processing time: {:?}", duration);
}

fn show_safe_operations() {
    let array = [1, 2, 3];
    if let Some(result) = SafeOperations::process_array(&array) {
        println!("First element: {}", result);
    } else {
        println!("Array is empty");
    }

    let timestamp = std::time::Instant::now();
    SafeOperations::process_concurrently();
    let duration = timestamp.elapsed();
    println!("Concurrent processing time: {:?}", duration);

    let array: [i32; 0] = [];
    if let Some(result) = SafeOperations::process_array(&array) {
        println!("First element: {}", result);
    } else {
        println!("Array is empty");
    }
}

fn show_user_service() {
    let user_with_profile = User {
        name: "Alice".to_string(),
        profile: Some(Profile {
            display_name: Some("AliceInWonderland".to_string()),
        }),
    };

    let user_without_profile = User {
        name: "Bob".to_string(),
        profile: None,
    };

    let display_name1 = UserService::get_user_display_name(&user_with_profile);
    println!(
        "User display name (with profile): {:?}",
        display_name1.unwrap_or("None".to_string())
    );

    let display_name2 = UserService::get_user_display_name(&user_without_profile);
    println!(
        "User display name (without profile): {:?}",
        display_name2.unwrap_or("None".to_string())
    );

    let display_name3 = UserService::get_display_name_safe(Some(&user_with_profile));
    println!("Safe display name (with profile): {}", display_name3);

    let display_name4 = UserService::get_display_name_safe(Some(&user_without_profile));
    println!("Safe display name (without profile): {}", display_name4);

    let display_name5 = UserService::get_display_name_safe(None);
    println!("Safe display name (no user): {}", display_name5);
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        Shape::Rectangle { w, h } => w * h,
        // Forget Triangle? ERROR: non-exhaustive pattern
        Shape::Triangle { a, b, c } => {
            let s = (a + b + c) / 2.0;
            (s * (s - a) * (s - b) * (s - c)).sqrt()
        }
    }
}
// Add a new variant → compiler shows you EVERY match that needs updating.

fn show_area_calculation() {
    let circle = Shape::Circle { radius: 5.0 };
    let rectangle = Shape::Rectangle { w: 4.0, h: 6.0 };
    let triangle = Shape::Triangle {
        a: 3.0,
        b: 4.0,
        c: 5.0,
    };

    println!("Area of circle: {}", area(&circle));
    println!("Area of rectangle: {}", area(&rectangle));
    println!("Area of triangle: {}", area(&triangle));
}

// Rust — Immutable by default, mutation is explicit and visible
#[derive(Debug)]
struct Config {
    host: String,
    port: u16,
    allowed_origins: Vec<String>,
}

// "mut" in the signature tells every reader: "this function modifies data"
fn add_origin(config: &mut Config, origin: String) {
    config.allowed_origins.push(origin);
}

fn show_immutable_config() {
    let config = Config {
        host: "localhost".into(),
        port: 8080,
        allowed_origins: vec!["*.example.com".into()],
    };

    // config.allowed_origins.push("*.evil.com".into()); // ERROR: cannot borrow as mutable

    // Mutation requires explicit opt-in:
    let mut config = config;
    config.allowed_origins.push("*.safe.com".into()); // OK — visibly mutable
    println!("Config: {:?}", config);

    add_origin(&mut config, "*.another-safe.com".into()); // OK — visibly mutable
    println!("Changed config: {:?}", config);
}

// Rust — FP is a first-class citizen
fn get_high_value_orders(orders: &[Order]) -> Vec<OrderSummary> {
    orders
        .iter()
        .filter(|o| o.total > 1000) // Zero-cost closure, no heap allocation
        .map(|o| OrderSummary {
            // Type-checked struct
            id: o.id,
            total: o.total,
        })
        .sorted_by(|a, b| b.total.cmp(&a.total)) // itertools
        .collect()
    // No nulls anywhere in the pipeline
    // Closures are monomorphized — zero overhead vs hand-written loops
    // Purity enforced: &[Order] means the function CAN'T modify orders
}

fn show_functional() {
    let orders = vec![
        Order {
            id: 1,
            name: "Order 1".to_string(),
            total: 500,
        },
        Order {
            id: 2,
            name: "Order 2".to_string(),
            total: 1500,
        },
        Order {
            id: 3,
            name: "Order 2".to_string(),
            total: 350,
        },
        Order {
            id: 4,
            name: "Order 3".to_string(),
            total: 2500,
        },
    ];

    let total_orders: Vec<OrderSummary> = orders
        .iter()
        .map(|o| OrderSummary {
            // Type-checked struct
            id: o.id,
            total: o.total,
        })
        .sorted_by(|a, b| b.total.cmp(&a.total)) // itertools
        .collect();

    println!("Total orders sorted by total:");
    for order in &total_orders {
        println!("Order summary: id={}, total={}", order.id, order.total);
    }

    let high_value_orders = get_high_value_orders(&orders);
    println!("High value orders:");
    for order in high_value_orders {
        println!("High value order: id={}, total={}", order.id, order.total);
    }
}
