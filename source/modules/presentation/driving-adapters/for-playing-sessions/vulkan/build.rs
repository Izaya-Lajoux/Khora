//! Compiles the shaders of shaders/ from GLSL to SPIR-V with glslang, the reference front end of
//! Khronos (ADR 0040), into the output directory of the build, where src/layout.rs includes them:
//! <https://doc.rust-lang.org/cargo/reference/build-scripts.html>. The development shell provides
//! glslang (nix/development.nix); the build script runs on the machine that builds, whatever the
//! target, so a build for Windows compiles them the same way.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// The shaders, by the name of their file in shaders/: each becomes `<name>.spv`.
const SHADERS: [&str; 2] = ["drawing.vert", "drawing.frag"];

/// The version of Vulkan that the SPIR-V targets: 1.0, the version that the adapter asks of the
/// device, so that any driver of Vulkan runs the shaders.
const TARGET_ENVIRONMENT: &str = "vulkan1.0";

fn main() -> ExitCode {
    let Some(output) = std::env::var_os("OUT_DIR").map(PathBuf::from) else {
        eprintln!("error: Cargo set no OUT_DIR for the build script");
        return ExitCode::FAILURE;
    };
    let mut failed = false;
    for shader in SHADERS {
        let source = Path::new("shaders").join(shader);
        // Cargo runs the script again when a shader changes, and only then:
        // https://doc.rust-lang.org/cargo/reference/build-scripts.html#rerun-if-changed
        println!("cargo::rerun-if-changed={}", source.display());
        let module = output.join(format!("{shader}.spv"));
        // -V: SPIR-V for Vulkan; --target-env: the version of Vulkan, and so of SPIR-V:
        // https://github.com/KhronosGroup/glslang#command-line-interface
        // Its output is captured: Cargo reads the standard output of the script as instructions.
        let compiled = Command::new("glslang")
            .args(["-V", "--target-env", TARGET_ENVIRONMENT, "-o"])
            .arg(&module)
            .arg(&source)
            .output();
        match compiled {
            Ok(result) if result.status.success() => {}
            Ok(result) => {
                eprintln!(
                    "error: glslang failed on {} ({}):\n{}{}",
                    source.display(),
                    result.status,
                    String::from_utf8_lossy(&result.stdout),
                    String::from_utf8_lossy(&result.stderr)
                );
                failed = true;
            }
            Err(error) => {
                eprintln!(
                    "error: glslang compiles the shaders, and it did not start ({error}): build in \
                     the development shell, which provides it (nix/development.nix)"
                );
                return ExitCode::FAILURE;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
