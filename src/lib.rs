mod android_surface;

use jni::objects::JObject;
use jni::sys::jstring;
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
    width: i32,
    height: i32,
) {
    if width > 0 && height > 0 {
        android_surface::resize_surface(width as u32, height as u32);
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
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeGpuProbe(
    mut env: JNIEnv,
    _activity: JObject,
) -> jstring {
    println!("[GPU] Starting wgpu adapter probe");

    let result = (|| -> Result<String, String> {
        let instance = wgpu::Instance::new(
            wgpu::InstanceDescriptor {
                backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
                ..wgpu::InstanceDescriptor::new_without_display_handle()
            }
        );

        let adapter = pollster::block_on(
            instance.request_adapter(
                &wgpu::RequestAdapterOptions::default()
            )
        ).map_err(|e| format!("Adapter error: {}", e))?;

        let info = adapter.get_info();

        println!("[GPU] Adapter: {}", info.name);
        println!("[GPU] Backend: {:?}", info.backend);

        let (_device, _queue) = pollster::block_on(
            adapter.request_device(&wgpu::DeviceDescriptor::default())
        ).map_err(|e| format!("Device error: {}", e))?;

        println!("[GPU] Device successfully created");

        Ok(format!(
            "GPU DEVICE: READY\nGPU NAME: {}\nBACKEND: {:?}\nDEVICE: CREATED",
            info.name,
            info.backend
        ))
    })();

    let message = match result {
        Ok(message) => message,
        Err(error) => {
            println!("[GPU ERROR] {}", error);
            format!("GPU INITIALIZATION FAILED\n{}", error)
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
    android_surface::clear_surface();
}
