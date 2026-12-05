mod android_surface;

use jni::objects::JObject;
use jni::sys::{jboolean, jint};
use jni::JNIEnv;
use ndk::native_window::NativeWindow;

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceCreated(
    env: JNIEnv,
    _activity: JObject,
    surface: JObject,
) {
    let window = unsafe {
        NativeWindow::from_surface(env.get_raw(), surface.as_raw())
    };

    match window {
        Some(window) => android_surface::set_surface(window),
        None => println!("[ENGINE] NativeWindow unavailable"),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceChanged(
    _env: JNIEnv,
    _activity: JObject,
    width: jint,
    height: jint,
) {
    if width > 0 && height > 0 {
        android_surface::resize_surface(width as u32, height as u32);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceReady(
    _env: JNIEnv,
    _activity: JObject,
) -> jboolean {
    if android_surface::is_surface_ready() {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceDestroyed(
    _env: JNIEnv,
    _activity: JObject,
) {
    android_surface::clear_surface();
}
