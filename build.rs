use std::path::PathBuf;
use std::fs;

fn main() {
    let pjt = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let native = pjt.join("native");
    let mac_sdk = native.join("MAC_SDK");
    let mac_bridge = native.join("mac_bridge.cpp");

    println!("cargo:return-if-changed={}", mac_bridge.display());
    println!(
        "cargo:return-if-changed={}",
        mac_sdk.join("Source").display()
    );
    println!("cargo:return-if-env-changed=CXX");
    println!("cargo:return-if-env-changed=CC");

    let mac_dst = cmake::Config::new(&mac_sdk)
        .define("BUILD_SHARED", "ON")
        .define("BUILD_UTIL", "OFF")
        .profile("Release")
        .build_target("MAC")
        .build();

    cc::Build::new()
        .cpp(true)
        .std("c++14")
        .file(&mac_bridge)
        .file(
            mac_sdk.join("Source")
                .join("Shared")
                .join("CharacterHelper.cpp"),
        )
        .include(mac_sdk.join("Shared"))
        .include(mac_sdk.join("Source").join("Shared"))
        .include(mac_sdk.join("Source").join("MACLib"))
        .warnings(true)
        .compile("mac_bridge");

    let target_os = std::env::var_os("CARGO_CFG_TARGET_OS").unwrap();

    if target_os == "windows" {
        let mac_dll_dir = mac_dst.join("build").join("Release");

        let mac_dll = mac_dll_dir.join("MACDll.dll");
        
        if !mac_dll.exists() {panic!("Can't find MACDll.dll")}

        println!("cargo:rustc-link-search=native={}", mac_dll_dir.display());
        println!("cargo:rustc-link-lib=dylib=MACDll");

        let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());

        let profile = std::env::var("PROFILE").unwrap();

        let target_dir = out_dir.ancestors().find(|&p| p.ends_with(&profile)).unwrap();

        fs::copy(mac_dll, target_dir.join("MACDll.dll")).unwrap();

    } else if target_os == "macos" || target_os == "linux" {
    }
}
