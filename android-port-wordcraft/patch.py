# Gives the rfd file dialog library an Android backend. Run from the WordCraft checkout after `cargo fetch`.
import shutil
from pathlib import Path

[source] = (Path.home() / ".cargo/registry/src").glob("*/rfd-0.17.2")
target = Path("vendor-android/rfd")
shutil.copytree(source, target)
shutil.copy(Path(__file__).with_name("rfd_android.rs"), target / "src/backend/android.rs")
with open(target / "src/backend.rs", "a") as f:
    f.write('\n#[cfg(target_os = "android")]\nmod android;\n')

manifest = Path("Cargo.toml")
text = manifest.read_text()
line = 'rfd = { path = "vendor-android/rfd" }\n'
if "[patch.crates-io]\n" in text:
    text = text.replace("[patch.crates-io]\n", "[patch.crates-io]\n" + line, 1)
else:
    text += "\n[patch.crates-io]\n" + line
text = text.replace("[workspace]\n", '[workspace]\nexclude = ["vendor-android/rfd"]\n', 1) if "\nexclude" not in text else text
manifest.write_text(text)
