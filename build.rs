use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    slint_build::compile("ui/themes.slint").unwrap();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        resources();
    }
}

/// Icona e versione dentro il programma per Windows.
fn resources() {
    println!("cargo:rerun-if-changed=packaging/palmix-themes.ico");
    let (version, out) = (env::var("CARGO_PKG_VERSION").unwrap(), PathBuf::from(env::var("OUT_DIR").unwrap()));
    let numbers = version.replace('.', ",") + ",0";
    let text = format!(
        r#"1 ICON "packaging/palmix-themes.ico"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
{{ BLOCK "StringFileInfo" {{ BLOCK "040904b0" {{
     VALUE "ProductName", "PalMix Themes"
     VALUE "FileDescription", "PalMix Themes"
     VALUE "FileVersion", "{version}"
     VALUE "ProductVersion", "{version}"
     VALUE "OriginalFilename", "PalMix-Themes.exe"
     VALUE "LegalCopyright", "GPL-3.0"
   }} }}
   BLOCK "VarFileInfo" {{ VALUE "Translation", 0x409, 1200 }} }}
"#
    );
    let (rc, object) = (out.join("themes.rc"), out.join("themes.o"));
    fs::write(&rc, text).unwrap();
    let done = Command::new("x86_64-w64-mingw32-windres").arg(&rc).arg(&object).status().expect("windres");
    assert!(done.success());
    println!("cargo:rustc-link-arg-bins={}", object.display());
}
