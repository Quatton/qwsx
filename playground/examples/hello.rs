fn main() {
    println!("Hello, WebAssembly!");

    let args: Vec<String> = std::env::args().collect();
    println!("Received {} arguments", args.len());
}
