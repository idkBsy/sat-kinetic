// SUMMARY: Cargo build script to statically link the Nucleus layer.

fn main() {
    println!("cargo:rustc-link-search=native=target/release");
    println!("cargo:rustc-link-lib=static=nucleus");
    
    // Explicit ROCm linkage (commented out for emulation mode without physical hardware)
    // println!("cargo:rustc-link-search=native=/opt/rocm/lib");
    // println!("cargo:rustc-link-lib=dylib=rocfft");
    // println!("cargo:rustc-link-lib=dylib=hip_hcc"); 
}