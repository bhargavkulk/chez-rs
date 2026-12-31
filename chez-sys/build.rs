use std::env;
use std::path::PathBuf;
use std::process::Command;

fn fallback_clone_repository() {
    let target = env::var("TARGET").unwrap();
    let (machine, macos) = match target.as_str() {
        "aarch64-apple-darwin" => ("arm64osx", true),
        "x86_64-apple-darwin" => ("a6osx", true),
        target if target.starts_with("x86_64-unknown-linux-") => ("a6le", false),
        _ => panic!("unsupported Chez Scheme target: {target}"),
    };
    if !macos {
        pkg_config::Config::new()
            .statik(true)
            .probe("uuid")
            .inspect_err(|_| {
                println!("cargo:warning=Static version of kernel library uuid must be installed");
            })
            .unwrap();
    }

    let cargo_output = PathBuf::from(env::var("OUT_DIR").unwrap());
    let version = "v10.4.1";
    let chez_source_path = cargo_output.join(format!("ChezScheme-{version}"));
    if !chez_source_path.exists() {
        Command::new("git")
            .args(["clone", "--depth", "1", "--branch", version])
            .arg("https://github.com/cisco/ChezScheme.git")
            .arg(&chez_source_path)
            .status()
            .expect("Failed to copy Chez Scheme source files");
    }
    Command::new("./configure")
        .current_dir(&chez_source_path)
        .arg("--disable-curses")
        .arg("--disable-x11")
        .arg(format!("-m={machine}"))
        .arg("--libkernel")
        .status()
        .expect("Configuration failed!");
    Command::new("make")
        .current_dir(&chez_source_path)
        .status()
        .expect("Building failed!");
    let chez_output = chez_source_path.join(machine);
    let chez_kernel = chez_output.join("boot").join(machine);
    let chez_lz4_lib = chez_output.join("lz4/lib");
    let chez_z_lib = chez_output.join("zlib");
    Command::new("cp")
        .current_dir(&chez_kernel)
        .arg("-L")
        .arg("petite.boot")
        .arg("scheme.boot")
        .arg(&cargo_output)
        .status()
        .expect("Failed to copy boot files");
    println!(
        "cargo:rustc-env=PETITE_BOOT_PATH={}",
        cargo_output.join("petite.boot").display()
    );
    println!(
        "cargo:rustc-env=SCHEME_BOOT_PATH={}",
        cargo_output.join("scheme.boot").display()
    );
    println!("cargo:rustc-link-search={}", chez_kernel.display());
    println!("cargo:rustc-link-lib=static=kernel");
    println!("cargo:rustc-link-search={}", chez_lz4_lib.display());
    println!("cargo:rustc-link-lib=static=lz4");
    println!("cargo:rustc-link-search={}", chez_z_lib.display());
    println!("cargo:rustc-link-lib=static=z");
    println!(
        "cargo:rustc-link-lib={}",
        if macos { "iconv" } else { "uuid" }
    );
    println!("cargo:include={}", chez_output.display());
}

fn main() {
    // TODO: try to build a dynamic library from dev dependencies on system

    fallback_clone_repository();
}
