use jni::objects::JObject;
use jni::sys::jint;
use jni::JNIEnv;
use ndk::native_window::NativeWindow;

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceCreated(
    env: JNIEnv,
    _activity: JObject,
    surface: JObject,
) {
    let window = unsafe {
        NativeWindow::from_surface(
            env.get_raw(),
            surface.as_raw(),
        )
    };

    match window {
        Some(window) => {
            println!("[SURFACE] NativeWindow CREATED");
            println!("[SURFACE] Pointer: {:?}", window.ptr());
            drop(window);
        }
        None => {
            println!("[SURFACE ERROR] Cannot obtain NativeWindow");
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceChanged(
    _env: JNIEnv,
    _activity: JObject,
    width: jint,
    height: jint,
) {
    println!("[SURFACE] RESIZED: {} x {}", width, height);
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceDestroyed(
    _env: JNIEnv,
    _activity: JObject,
) {
    println!("[SURFACE] DESTROYED");
}
