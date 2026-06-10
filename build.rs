fn main() {
    // Homebrew on Intel Macs installs libs to /usr/local/lib,
    // which is not always in the default linker search path.
    println!("cargo:rustc-link-search=/usr/local/lib");
}
