# Gives the rfd file dialog library an Android backend. Run from the WordCraft checkout after `cargo fetch`.
import re
import shutil
import subprocess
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

# winit's Android backend never reports Ctrl, Shift or Alt, so keyboard shortcuts do nothing. Report them.
winit = Path("vendor-android/winit")
subprocess.run(["git", "clone", "-q", "https://github.com/storytold/winit", str(winit)], check=True)
text = manifest.read_text()
[rev] = re.findall(r'^winit = \{ git = "[^"]*", rev = "([0-9a-f]+)" \}$', text, re.M)
subprocess.run(["git", "-C", str(winit), "checkout", "-q", rev], check=True)
text = re.sub(r'^winit = \{ git = .*$', 'winit = { path = "vendor-android/winit" }', text, flags=re.M)
manifest.write_text(text.replace('exclude = ["vendor-android/rfd"]', 'exclude = ["vendor-android/rfd", "vendor-android/winit"]'))
backend = winit / "src/platform_impl/android/mod.rs"
code = backend.read_text()
anchor = "                        let key_char = keycodes::character_map_and_combine_key("
assert code.count(anchor) == 1
report = """                        let meta = key.meta_state();
                        let mut held = crate::keyboard::ModifiersState::empty();
                        held.set(crate::keyboard::ModifiersState::SHIFT, meta.shift_on());
                        held.set(crate::keyboard::ModifiersState::CONTROL, meta.ctrl_on());
                        held.set(crate::keyboard::ModifiersState::ALT, meta.alt_on());
                        held.set(crate::keyboard::ModifiersState::SUPER, meta.meta_on());
                        callback(
                            event::Event::WindowEvent {
                                window_id: window::WindowId(WindowId),
                                event: event::WindowEvent::ModifiersChanged(held.into()),
                            },
                            self.window_target(),
                        );

"""
backend.write_text(code.replace(anchor, report + anchor))
