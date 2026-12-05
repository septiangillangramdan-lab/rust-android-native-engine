mod android_surface;
mod engine;
mod renderer;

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
            println!("[ANDROID] Surface received by Rust");
        }
        None => {
            println!("[ANDROID] Failed to obtain NativeWindow");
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

    let width = width as u32;
    let height = height as u32;

    android_surface::resize_surface(width, height);

    if let Some(window) = android_surface::take_window() {
        match renderer::initialize(window, width, height) {
            Ok(()) => {
                println!("[ENGINE] GPU renderer ready");
            }
            Err(error) => {
                println!("[GPU ERROR] {}", error);
            }
        }
    } else {
        renderer::resize(width, height);
    }

    renderer::render();
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceDestroyed(
    _env: JNIEnv,
    _activity: JObject,
) {
    renderer::shutdown();
    android_surface::clear_surface();
    println!("[ENGINE] Surface destroyed");
}
