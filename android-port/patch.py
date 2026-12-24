# Source changes CADCraft needs to compile for Android. Run from the CADCraft checkout.
from pathlib import Path

def sub(path, old, new):
    p = Path(path)
    s = p.read_text()
    assert s.count(old) == 1, f"{path}: expected one match for {old!r}"
    p.write_text(s.replace(old, new))

# Android has no arboard backend.
line = 'arboard = { workspace = true, features = ["image-data"] }\n'
sub("crates/ui-egui/Cargo.toml", line, "")
with open("crates/ui-egui/Cargo.toml", "a") as f:
    f.write("\n[target.'cfg(not(any(target_arch = \"wasm32\", target_os = \"android\")))'.dependencies]\n" + line)
sub("crates/ui-egui/src/clipboard.rs",
    '#[cfg(not(target_arch = "wasm32"))]\nfn system_picture()',
    '#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]\nfn system_picture()')
sub("crates/ui-egui/src/clipboard.rs",
    '#[cfg(target_arch = "wasm32")]\nfn system_picture()',
    '#[cfg(any(target_arch = "wasm32", target_os = "android"))]\nfn system_picture()')
