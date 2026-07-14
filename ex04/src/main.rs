use ex04::exercise;

#[derive(Debug, Clone)]
struct Person {
    name: String,
    age: u32,
    hobbies: Vec<String>,
}

fn main() {
    println!("Hello, world!");

    let person = Person {
        name: "John".to_string(),
        age: 30,
        hobbies: vec!["reading".to_string()],
    };

    println!("person: {:?}", person);
    // This simply won't compile:
    // person.age = 31;  // ERROR: cannot assign to immutable field
    // person.hobbies.push("gaming".to_string());  // ERROR: cannot borrow as mutable

    // To modify, you must explicitly opt-in with 'mut':
    let mut older_person = person.clone();
    older_person.age = 31; // Now it's clear this is mutation
    println!("older_person: {:?}", older_person);

    // Or use functional update patterns:
    let renamed = Person {
        name: "Jonathan".to_string(),
        ..person // Copies other fields (move semantics apply)
    };

    // The original is guaranteed unchanged (until moved):
    println!("renamed: {:?}", renamed); // Always ["reading"] - immutable

    // Structural sharing with efficient immutable data structures
    use std::rc::Rc;

    #[derive(Debug, Clone)]
    struct EfficientPerson {
        name: String,
        age: u32,
        hobbies: Rc<Vec<String>>, // Shared, immutable reference
    }

    // Creating new versions shares data efficiently
    let person1 = EfficientPerson {
        name: "Alice".to_string(),
        age: 30,
        hobbies: Rc::new(vec!["reading".to_string(), "cycling".to_string()]),
    };

    let person2 = EfficientPerson {
        name: "Bob".to_string(),
        age: 25,
        hobbies: Rc::clone(&person1.hobbies), // Shared reference, no deep copy
    };

    println!("person1: {:?}", person1);
    println!("person2: {:?}", person2);

    exercise();
}
