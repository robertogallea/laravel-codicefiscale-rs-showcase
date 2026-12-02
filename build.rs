fn main() {
    // Cargo does not notice a new migration file on its own.
    println!("cargo::rerun-if-changed=database/migrations");
}
