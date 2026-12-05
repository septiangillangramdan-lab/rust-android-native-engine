use ndk::native_window::NativeWindow;
use raw_window_handle::{
    AndroidDisplayHandle,
    AndroidNdkWindowHandle,
    RawDisplayHandle,
    RawWindowHandle,
};
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

struct GpuRenderer {
    // Surface harus dihancurkan sebelum window dan instance.
    surface: wgpu::Surface<'static>,
    window: NativeWindow,
    instance: wgpu::Instance,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
}

static RENDERER: OnceLock<Mutex<Option<GpuRenderer>>> = OnceLock::new();

fn storage() -> &'static Mutex<Option<GpuRenderer>> {
    RENDERER.get_or_init(|| Mutex::new(None))
}

pub fn initialize(
    window: NativeWindow,
    width: u32,
    height: u32,
) -> Result<(), String> {
    pollster::block_on(async_initialize(window, width, height))
}

async fn async_initialize(
    window: NativeWindow,
    width: u32,
    height: u32,
) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("Invalid surface dimensions".into());
    }

    println!("[GPU] Creating wgpu instance");

    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::VULKAN | wgpu::Backends::GL;

    let instance = wgpu::Instance::new(descriptor);

    let raw_window = AndroidNdkWindowHandle::new(
        window.ptr().cast::<c_void>(),
    );

    let raw_display = AndroidDisplayHandle::new();

    let surface = unsafe {
        instance.create_surface_unsafe(
            wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(
                    RawDisplayHandle::Android(raw_display),
                ),
                raw_window_handle: RawWindowHandle::AndroidNdk(raw_window),
            },
        )
    }
    .map_err(|e| format!("Surface creation failed: {e}"))?;

    println!("[GPU] Android surface created");

    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            ..Default::default()
        })
        .await
        .map_err(|e| format!("GPU adapter unavailable: {e}"))?;

    println!("[GPU] Adapter selected");

    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default())
        .await
        .map_err(|e| format!("GPU device creation failed: {e}"))?;

    println!("[GPU] Device ready");

    let config = surface
        .get_default_config(&adapter, width, height)
        .ok_or("No compatible surface configuration")?;

    surface.configure(&device, &config);

    let renderer = GpuRenderer {
        surface,
        window,
        instance,
        device,
        queue,
        config,
    };

    let mut state = storage().lock().unwrap_or_else(|e| e.into_inner());
    *state = Some(renderer);

    println!("[GPU] Renderer initialized successfully");

    Ok(())
}

pub fn resize(width: u32, height: u32) {
    if width == 0 || height == 0 {
        return;
    }

    let mut state = storage().lock().unwrap_or_else(|e| e.into_inner());

    if let Some(renderer) = state.as_mut() {
        renderer.config.width = width;
        renderer.config.height = height;

        renderer.surface.configure(
            &renderer.device,
            &renderer.config,
        );

        println!("[GPU] Renderer resized: {} x {}", width, height);
    }
}

pub fn render() {
    let state = storage().lock().unwrap_or_else(|e| e.into_inner());

    let Some(renderer) = state.as_ref() else {
        return;
    };

    let output = match renderer.surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(frame)
        | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,

        wgpu::CurrentSurfaceTexture::Lost
        | wgpu::CurrentSurfaceTexture::Outdated => {
            renderer.surface.configure(
                &renderer.device,
                &renderer.config,
            );
            return;
        }

        _ => return,
    };

    let view = output.texture.create_view(
        &wgpu::TextureViewDescriptor::default(),
    );

    let mut encoder = renderer.device.create_command_encoder(
        &wgpu::CommandEncoderDescriptor {
            label: Some("Warnet Simulator Frame"),
        },
    );

    {
        let _pass = encoder.begin_render_pass(
            &wgpu::RenderPassDescriptor {
                label: Some("Main Render Pass"),
                color_attachments: &[Some(
                    wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(
                                wgpu::Color {
                                    r: 0.055,
                                    g: 0.075,
                                    b: 0.12,
                                    a: 1.0,
                                },
                            ),
                            store: wgpu::StoreOp::Store,
                        },
                    },
                )],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            },
        );
    }

    renderer.queue.submit(Some(encoder.finish()));
    drop(output);
}

pub fn shutdown() {
    let mut state = storage().lock().unwrap_or_else(|e| e.into_inner());
    *state = None;
    println!("[GPU] Renderer shutdown");
}
