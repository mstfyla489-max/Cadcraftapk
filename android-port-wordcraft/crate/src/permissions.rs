//! Asks the user for access to the tablet's files, so documents and pictures can be opened and saved.
use jni::objects::{JObject, JValue};
use jni::{JNIEnv, JavaVM};
use winit::platform::android::activity::AndroidApp;

pub fn request(app: &AndroidApp) {
    // SAFETY: android-activity hands out the process's Java VM and the live activity object.
    let vm = match unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) } {
        Ok(vm) => vm,
        Err(e) => return log::warn!("no Java VM: {e}"),
    };
    let mut env = match vm.attach_current_thread() {
        Ok(env) => env,
        Err(e) => return log::warn!("can't attach to Java: {e}"),
    };
    // SAFETY: the pointer is the activity's global reference, valid while the app runs.
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    if let Err(e) = ask(&mut env, &activity) {
        let _ = env.exception_clear();
        log::warn!("asking for file access failed: {e}");
    }
}

fn ask(env: &mut JNIEnv, activity: &JObject) -> jni::errors::Result<()> {
    let sdk = env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?.i()?;
    if sdk >= 30 {
        // Android 11 and later: "All files access", switched on in a system screen.
        if env.call_static_method("android/os/Environment", "isExternalStorageManager", "()Z", &[])?.z()? {
            return Ok(());
        }
        let action = env.new_string("android.settings.MANAGE_APP_ALL_FILES_ACCESS_PERMISSION")?;
        let package: JObject = env.call_method(activity, "getPackageName", "()Ljava/lang/String;", &[])?.l()?;
        let scheme = env.new_string("package")?;
        let uri = env
            .call_static_method(
                "android/net/Uri",
                "fromParts",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Landroid/net/Uri;",
                &[JValue::Object(&scheme), JValue::Object(&package), JValue::Object(&JObject::null())],
            )?
            .l()?;
        let intent = env.new_object(
            "android/content/Intent",
            "(Ljava/lang/String;Landroid/net/Uri;)V",
            &[JValue::Object(&action), JValue::Object(&uri)],
        )?;
        env.call_method(activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
    } else {
        let write = env.new_string("android.permission.WRITE_EXTERNAL_STORAGE")?;
        let names = env.new_object_array(1, "java/lang/String", &write)?;
        env.call_method(activity, "requestPermissions", "([Ljava/lang/String;I)V", &[JValue::Object(&names), JValue::Int(1)])?;
    }
    Ok(())
}
