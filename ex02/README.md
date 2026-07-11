# Hello World

## Common commands

```bash
# Create new project
cargo new my_project
cargo new my_project --lib  # Create library project

# Build and run
cargo build          # Like 'dotnet build'
cargo run            # Like 'dotnet run'
cargo test           # Like 'dotnet test'

# Package management
cargo add serde      # Add dependency (like 'dotnet add package')
cargo update         # Update dependencies

# Release build
cargo build --release  # Optimized build
cargo run --release    # Run optimized version

# Documentation
cargo doc --open     # Generate and open docs
```

## Example

```bash
$ cargo run -- -i a.a
   Compiling ex02 v0.1.0 (/home/bvpelt/Develop/rtut/ex02)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
     Running `target/debug/ex02 a.a`
Hello, World!
Enter your name: b
Hello, b!
Enter a int number: 3
You entered: 3
Enter a real number: 2.3
You entered: 2.3
Processing a.a
```