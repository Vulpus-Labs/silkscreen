//! `cargo silkscreen bundle <package> --vst3`: the plugin as a VST3, from
//! free-audio's clap-wrapper ([design/building-and-shipping.md]).
//!
//! The plugin package's library is built again as a `staticlib` and linked
//! into clap-wrapper's VST3 module, compiled with
//! `STATICALLY_LINKED_CLAP_ENTRY` so the wrapper takes the plugin's
//! `clap_entry` from the module itself. The `.vst3` is self-contained: it
//! neither needs nor looks for the `.clap`.
//!
//! clap-wrapper comes from git at [`CLAP_WRAPPER_TAG`], and fetches the
//! VST3 and CLAP SDKs at the versions that tag pins (VST3 SDK 3.8.0, MIT;
//! CLAP 1.2.10, MIT). Both are cached under `<target>/silkscreen-vst3/`,
//! with the `CMake` build, so later builds reuse them. Building needs `CMake`,
//! git and a C++ compiler; a missing one fails before anything is built,
//! naming what to install.
//!
//! `--validate` builds Steinberg's validator from the same SDK and runs it
//! on the `.vst3`.
//!
//! [design/building-and-shipping.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/building-and-shipping.md

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::files::{copy_tree, remove};
use crate::metadata::{Clap, Package, Workspace};
use crate::wrapper::{self, cmake, define};

pub use crate::wrapper::CLAP_WRAPPER_TAG;

/// The `CMake` project that links the plugin into clap-wrapper's VST3,
/// after what every format's project begins with.
fn cmake_lists() -> String {
    format!("{}{TARGET}", wrapper::CMAKE_PRELUDE)
}

const TARGET: &str = r#"
add_library(plugin_vst3 MODULE module.cpp)
target_add_vst3_wrapper(TARGET plugin_vst3
    OUTPUT_NAME "${VST3_NAME}"
    BUNDLE_IDENTIFIER "${VST3_BUNDLE_ID}"
    BUNDLE_VERSION "${VST3_VERSION}"
    WINDOWS_FOLDER_VST3 TRUE
    ASSET_OUTPUT_DIRECTORY "${VST3_OUT}")
# The plugin's clap_entry is linked in, not loaded from a .clap.
target_compile_definitions(clap-wrapper-shared-detail PRIVATE STATICALLY_LINKED_CLAP_ENTRY=1)
target_link_libraries(plugin_vst3 PRIVATE "${RUST_LIB}" ${native})

# Where clap-wrapper put the SDK, for the validator.
file(WRITE "${CMAKE_BINARY_DIR}/vst3sdk-root.txt" "${CMAKE_BINARY_DIR}/cpm/vst3sdk")
"#;

/// Build `p` as `<target>/bundled/<bundle>.vst3`, for `targets` (two make
/// a universal macOS binary; none builds for the host).
pub fn bundle(
    ws: &Workspace,
    p: &Package,
    clap: &Clap,
    debug: bool,
    targets: &[&str],
) -> Result<PathBuf, String> {
    let project = ws.target_dir.join("silkscreen-vst3").join(&p.name);
    let build = project.join("build");
    let out = project.join("out");
    remove(&out)?;
    let mut configure =
        wrapper::configure(ws, p, "--vst3", debug, targets, &project, &cmake_lists())?;
    configure
        .arg(format!("-DVST3_NAME={}", clap.bundle))
        .arg(format!("-DVST3_BUNDLE_ID={}.vst3", clap.id))
        .arg(format!("-DVST3_VERSION={}", p.version))
        .arg(define("VST3_OUT", &out));
    cmake(&mut configure, "configuring the VST3 wrapper")?;
    cmake(
        Command::new("cmake").arg("--build").arg(&build).args([
            "--config",
            "Release",
            "--parallel",
        ]),
        "building the VST3 wrapper",
    )?;

    let made = out.join(format!("{}.vst3", clap.bundle));
    if !made.exists() {
        return Err(format!(
            "clap-wrapper built no {}; the CMake output above says why",
            made.display()
        ));
    }
    let dest = ws
        .target_dir
        .join("bundled")
        .join(format!("{}.vst3", clap.bundle));
    remove(&dest)?;
    copy_tree(&made, &dest, &|_| true)?;
    Ok(dest)
}

/// Build Steinberg's validator from the SDK the last [`bundle`] of `p`
/// used, and run it on `vst3`.
pub fn validate(ws: &Workspace, p: &Package, vst3: &Path) -> Result<(), String> {
    let project = ws.target_dir.join("silkscreen-vst3").join(&p.name);
    let root_file = project.join("build").join("vst3sdk-root.txt");
    let sdk = std::fs::read_to_string(&root_file)
        .map_err(|e| format!("{}: {e} (build the VST3 first)", root_file.display()))?;
    let build = project.join("validator");
    let mut configure = Command::new("cmake");
    configure
        .arg("-S")
        .arg(sdk.trim())
        .arg("-B")
        .arg(&build)
        .args([
            "-DCMAKE_BUILD_TYPE=Release",
            "-DSMTG_ENABLE_VSTGUI_SUPPORT=OFF",
            "-DSMTG_ENABLE_VST3_PLUGIN_EXAMPLES=OFF",
            "-DSMTG_ENABLE_VST3_HOSTING_EXAMPLES=ON",
            "-DSMTG_RUN_VST_VALIDATOR=OFF",
        ]);
    if cfg!(target_os = "macos") && !xcode_installed() {
        // The SDK's CMake asks xcodebuild for Xcode's version, and refuses
        // to go on without one; the Command Line Tools build it as well.
        configure
            .env("XCODE_VERSION", "16.0")
            .arg("-DXCODE_VERSION=16.0");
    }
    cmake(&mut configure, "configuring the VST3 validator").map_err(|e| {
        if cfg!(target_os = "linux") {
            // The SDK configures its editor host beside the validator.
            format!("{e}. On Linux the SDK's hosting examples also need GTK 3 and gtkmm 3 (`sudo apt install libgtk-3-dev libgtkmm-3.0-dev`)")
        } else {
            e
        }
    })?;
    cmake(
        Command::new("cmake").arg("--build").arg(&build).args([
            "--config",
            "Release",
            "--target",
            "validator",
            "--parallel",
        ]),
        "building the VST3 validator",
    )?;
    let exe = if cfg!(windows) {
        "validator.exe"
    } else {
        "validator"
    };
    let validator = build.join("bin").join("Release").join(exe);
    let status = Command::new(&validator)
        .arg(vst3)
        .status()
        .map_err(|e| format!("running {}: {e}", validator.display()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("the VST3 validator failed {}", vst3.display()))
    }
}

/// The user's VST3 folder on this platform.
pub fn install_dir() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    match std::env::consts::OS {
        "macos" => Ok(home
            .ok_or("HOME not set")?
            .join("Library/Audio/Plug-Ins/VST3")),
        "linux" => Ok(home.ok_or("HOME not set")?.join(".vst3")),
        "windows" => std::env::var_os("LOCALAPPDATA")
            .map(|d| PathBuf::from(d).join("Programs/Common/VST3"))
            .ok_or_else(|| "LOCALAPPDATA not set".into()),
        os => Err(format!("no VST3 install folder known for {os}")),
    }
}

fn xcode_installed() -> bool {
    Command::new("xcodebuild")
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cmake_project_links_the_entry_statically() {
        let lists = cmake_lists();
        assert!(lists.contains("STATICALLY_LINKED_CLAP_ENTRY=1"));
        assert!(lists.contains("WINDOWS_FOLDER_VST3 TRUE"));
        assert!(lists.contains("CMAKE_POSITION_INDEPENDENT_CODE ON"));
        assert!(lists.contains("\"MultiThreadedDLL\""));
    }
}
