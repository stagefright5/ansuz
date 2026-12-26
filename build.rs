fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/../Resources/vlc");
    println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/../Frameworks");
    if let Ok(dir) = std::env::var("CARGO_MANIFEST_DIR") {
        println!("cargo:rustc-link-arg=-Wl,-rpath,{dir}/vendor/vlc");
    }
    println!("cargo:rustc-link-arg=-Wl,-rpath,/Applications/VLC.app/Contents/Frameworks");
}
