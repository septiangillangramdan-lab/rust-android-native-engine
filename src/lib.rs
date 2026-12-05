mod android_surface;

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
            android_surface::set_surface(window);
            println!("[ENGINE] Surface connected to Rust");
        }
        None => {
            println!("[ENGINE ERROR] NativeWindow unavailable");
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
    if width <= 0 || height <= 0 {
        return;
    }

    android_surface::resize_surface(
        width as u32,
        height as u32,
    );

    println!(
        "[ENGINE] Surface ready: {}",
        android_surface::is_surface_ready()
    );
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceDestroyed(
    _env: JNIEnv,
    _activity: JObject,
) {
    android_surface::clear_surface();
    println!("[ENGINE] Surface lifecycle ended");
}
