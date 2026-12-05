mod android_surface;
mod renderer;

use jni::objects::JObject;
use jni::sys::{jint, jstring};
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
            println!("[ANDROID] Native Surface connected");
        }
        None => {
            println!("[ANDROID] NativeWindow unavailable");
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
    if width > 0 && height > 0 {
        android_surface::resize_surface(
            width as u32,
            height as u32,
        );
    }
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceReady(
    _env: JNIEnv,
    _activity: JObject,
) -> bool {
    android_surface::is_surface_ready()
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeStartRenderer(
    mut env: JNIEnv,
    _activity: JObject,
    width: jint,
    height: jint,
) -> jstring {
    let result = if width <= 0 || height <= 0 {
        Err("Invalid screen resolution".to_string())
    } else {
        match android_surface::take_window() {
            Some(window) => {
                renderer::initialize(
                    window,
                    width as u32,
                    height as u32,
                )
            }
            None => Err("NativeWindow not available".to_string()),
        }
    };

    let message = match result {
        Ok(message) => {
            println!("[ENGINE] {}", message);
            message
        }
        Err(error) => {
            println!("[GPU ERROR] {}", error);
            format!("GPU RENDERING FAILED\n{}", error)
        }
    };

    env.new_string(message)
        .map(|value| value.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeSurfaceDestroyed(
    _env: JNIEnv,
    _activity: JObject,
) {
    renderer::shutdown();
    android_surface::clear_surface();

    println!("[ENGINE] Renderer shutdown");
}

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeRenderFrame(
    _env: JNIEnv,
    _activity: JObject,
    angle: jni::sys::jfloat,
) {
    if let Err(error) = renderer::render(angle) {
        println!("[RENDER ERROR] {}", error);
    }
}
