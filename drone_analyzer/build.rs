use std::env;

fn main() {
    // Récupère le chemin absolu exact de ton projet
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    
    // Injecte ce chemin absolu dans le linker
    println!("cargo:rustc-link-search=native={}/lib", manifest_dir);
}