//! `cargo silkscreen bundle <package> --au`: the plugin as an Audio Unit
//! (`AUv2`, macOS only), from free-audio's clap-wrapper
//! ([design/building-and-shipping.md]).
//!
//! As for a VST3 ([`crate::vst3`]), the plugin's library is linked into
//! clap-wrapper's module as a `staticlib`, so the `.component` is
//! self-contained. clap-wrapper fetches Apple's `AudioUnitSDK` at the
//! version its tag pins (1.1.0, Apache-2.0). The `CMake` build is kept under
//! `<target>/silkscreen-au/`.
//!
//! The plugin's manifest gives its identity as an Audio Unit
//! ([`AudioUnit`]). `--validate` runs Apple's `auval` on the installed
//! component.
//!
//! [design/building-and-shipping.md]: https://github.com/Vulpus-Labs/silkscreen/blob/main/design/building-and-shipping.md

use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use crate::files::{copy_tree, remove, write};
use crate::metadata::{AudioUnit, Clap, Package, Workspace};
use crate::wrapper::{self, cmake};

/// The `CMake` project that links the plugin into clap-wrapper's `AUv2`,
/// after what every format's project begins with.
fn cmake_lists() -> String {
    format!("{}{TARGET}", wrapper::CMAKE_PRELUDE)
}

const TARGET: &str = r#"
add_library(plugin_au MODULE module.cpp)
# The manufacturer's code stands in for its name, which the tool writes
# into the finished Info.plist.
target_add_auv2_wrapper(TARGET plugin_au
    OUTPUT_NAME "${AU_NAME}"
    BUNDLE_IDENTIFIER "${AU_BUNDLE_ID}"
    BUNDLE_VERSION "${AU_VERSION}"
    MANUFACTURER_NAME "${AU_MANUFACTURER_CODE}"
    MANUFACTURER_CODE "${AU_MANUFACTURER_CODE}"
    SUBTYPE_CODE "${AU_SUBTYPE_CODE}"
    INSTRUMENT_TYPE "${AU_TYPE}")
# The plugin's clap_entry is linked in, not loaded from a .clap.
target_compile_definitions(clap-wrapper-shared-detail PRIVATE STATICALLY_LINKED_CLAP_ENTRY=1)
target_link_libraries(plugin_au PRIVATE "${RUST_LIB}" ${native})

# clap-wrapper runs a helper to write the Info.plist and the entry points.
# It links clap-wrapper-shared-detail, which now wants a clap_entry and
# the macOS support code, but told everything above it never loads the
# plugin: an empty entry will do.
target_sources(plugin_au-build-helper PRIVATE
    helper_entry.cpp "${CLAP_WRAPPER_DIR}/src/detail/os/macos.mm")
target_link_libraries(plugin_au-build-helper PRIVATE "-framework AppKit")
"#;

const HELPER_ENTRY: &str = r#"// clap-wrapper's build helper links this and never calls it.
#include <clap/clap.h>
extern "C" const clap_plugin_entry_t clap_entry = {CLAP_VERSION, nullptr, nullptr, nullptr};
"#;

/// `clap`'s identity as an Audio Unit, or what to add to `p`'s manifest.
pub fn identity<'a>(p: &Package, clap: &'a Clap) -> Result<&'a AudioUnit, String> {
    clap.au.as_ref().ok_or_else(|| {
        format!(
            "--au needs {}'s identity as an Audio Unit: add `au = {{ manufacturer = \"...\", manufacturer-code = \"...\", subtype-code = \"...\" }}` to [package.metadata.silkscreen.clap] in its Cargo.toml",
            p.name
        )
    })
}

/// Build `p` as `<target>/bundled/<bundle>.component`, for `targets` (two
/// make a universal binary; none builds for the host).
pub fn bundle(
    ws: &Workspace,
    p: &Package,
    clap: &Clap,
    au: &AudioUnit,
    debug: bool,
    targets: &[&str],
) -> Result<PathBuf, String> {
    let project = ws.target_dir.join("silkscreen-au").join(&p.name);
    let build = project.join("build");
    let made = build.join(format!("{}.component", clap.bundle));
    remove(&made)?;
    let mut configure =
        wrapper::configure(ws, p, "--au", debug, targets, &project, &cmake_lists())?;
    write(&project.join("helper_entry.cpp"), HELPER_ENTRY)?;
    configure
        .arg(format!("-DAU_NAME={}", clap.bundle))
        .arg(format!("-DAU_BUNDLE_ID={}.au", clap.id))
        .arg(format!("-DAU_VERSION={}", p.version))
        .arg(format!("-DAU_MANUFACTURER_CODE={}", au.manufacturer_code))
        .arg(format!("-DAU_SUBTYPE_CODE={}", au.subtype_code))
        .arg(format!("-DAU_TYPE={}", au.kind));
    cmake(&mut configure, "configuring the Audio Unit wrapper")?;
    cmake(
        Command::new("cmake").arg("--build").arg(&build).args([
            "--config",
            "Release",
            "--parallel",
        ]),
        "building the Audio Unit wrapper",
    )?;

    if !made.exists() {
        return Err(format!(
            "clap-wrapper built no {}; the CMake output above says why",
            made.display()
        ));
    }
    let dest = ws
        .target_dir
        .join("bundled")
        .join(format!("{}.component", clap.bundle));
    remove(&dest)?;
    copy_tree(&made, &dest, &|_| true)?;
    let plist = dest.join("Contents/Info.plist");
    let text = std::fs::read_to_string(&plist).map_err(|e| format!("{}: {e}", plist.display()))?;
    write(&plist, &named(&text, clap, au)?)?;
    Ok(dest)
}

/// `plist` with the names hosts show: clap-wrapper's helper makes them
/// from the bundle's file name, and doesn't escape them.
fn named(plist: &str, clap: &Clap, au: &AudioUnit) -> Result<String, String> {
    let mut plist = plist.to_owned();
    for (from, to) in [
        (
            format!("{}: {}", au.manufacturer_code, clap.bundle),
            format!("{}: {}", au.manufacturer, clap.name),
        ),
        (
            format!("{} CLAP to AU Wrapper", clap.bundle),
            clap.name.clone(),
        ),
    ] {
        let from = format!("<string>{from}</string>");
        if !plist.contains(&from) {
            return Err(format!(
                "clap-wrapper's Info.plist has no {from} to name the plugin in"
            ));
        }
        plist = plist.replace(&from, &format!("<string>{}</string>", escape(&to)));
    }
    Ok(plist)
}

/// `text` as XML character data.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Run `auval` on the installed component.
pub fn validate(au: &AudioUnit) -> Result<(), String> {
    // macOS takes a moment to notice a newly installed component.
    const TRIES: u32 = 10;
    let mut tries = 0;
    loop {
        let out = Command::new("auval")
            .args(["-v", &au.kind, &au.subtype_code, &au.manufacturer_code])
            .output()
            .map_err(|e| format!("running auval: {e}"))?;
        let text = String::from_utf8_lossy(&out.stdout);
        tries += 1;
        if !out.status.success() && text.contains("didn't find the component") && tries < TRIES {
            std::thread::sleep(Duration::from_secs(1));
            continue;
        }
        print!("{text}");
        eprint!("{}", String::from_utf8_lossy(&out.stderr));
        return if out.status.success() {
            Ok(())
        } else {
            Err(format!(
                "auval failed {} {} {} ({})",
                au.kind, au.subtype_code, au.manufacturer_code, out.status
            ))
        };
    }
}

/// The user's Audio Unit folder.
pub fn install_dir() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Audio/Plug-Ins/Components"))
        .ok_or_else(|| "HOME not set".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plist_names_the_manufacturer_and_plugin_escaped() {
        let au = AudioUnit {
            manufacturer: "Knobs & Co".into(),
            manufacturer_code: "KnCo".into(),
            subtype_code: "gain".into(),
            kind: "aufx".into(),
        };
        let clap = Clap {
            bundle: "MyGain".into(),
            id: "com.example.gain".into(),
            name: "My Gain".into(),
            au: None,
        };
        let plist = "<string>MyGain</string><string>KnCo: MyGain</string><string>MyGain CLAP to AU Wrapper</string>";
        assert_eq!(
            named(plist, &clap, &au).unwrap(),
            "<string>MyGain</string><string>Knobs &amp; Co: My Gain</string><string>My Gain</string>"
        );
        assert!(named("<plist/>", &clap, &au).is_err());
    }

    #[test]
    fn the_cmake_project_links_the_entry_statically() {
        let lists = cmake_lists();
        assert!(lists.contains("STATICALLY_LINKED_CLAP_ENTRY=1"));
        assert!(lists.contains("target_sources(plugin_au-build-helper"));
    }
}
