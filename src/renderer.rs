use ndk::native_window::NativeWindow;
use raw_window_handle::{
    AndroidDisplayHandle,
    AndroidNdkWindowHandle,
    RawDisplayHandle,
    RawWindowHandle,
};
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

pub struct GpuRenderer {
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
) -> Result<String, String> {
    if width == 0 || height == 0 {
        return Err("Invalid surface dimensions".into());
    }

    let instance = wgpu::Instance::new(
        wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        }
    );

    let display_handle = RawDisplayHandle::Android(AndroidDisplayHandle::new());

    let window_handle = RawWindowHandle::AndroidNdk(
        AndroidNdkWindowHandle::new(
            window.ptr().cast::<c_void>()
        )
    );

    let surface = unsafe {
        instance.create_surface_unsafe(
            wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(display_handle),
                raw_window_handle: window_handle,
            }
        )
    }.map_err(|e| format!("Surface creation failed: {e}"))?;

    let adapter = pollster::block_on(
        instance.request_adapter(
            &wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                ..Default::default()
            }
        )
    ).map_err(|e| format!("Adapter error: {e}"))?;

    let info = adapter.get_info();

    let (device, queue) = pollster::block_on(
        adapter.request_device(
            &wgpu::DeviceDescriptor::default()
        )
    ).map_err(|e| format!("Device error: {e}"))?;

    let mut config = surface
        .get_default_config(&adapter, width, height)
        .ok_or("Surface configuration unavailable")?;

    config.width = width;
    config.height = height;

    surface.configure(&device, &config);

    let renderer = GpuRenderer {
        surface,
        window,
        instance,
        device,
        queue,
        config,
    };

    {
        let mut state = storage()
            .lock()
            .unwrap_or_else(|e| e.into_inner());

        *state = Some(renderer);
    }

    render()?;

    Ok(format!(
        "GPU RENDERING: SUCCESS\nGPU: {}\nBACKEND: {:?}\nFIRST FRAME: PRESENTED",
        info.name,
        info.backend
    ))
}

pub fn render() -> Result<(), String> {
    let state = storage()
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    let renderer = state.as_ref()
        .ok_or("Renderer not initialized")?;

    let output = match renderer.surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(frame) => frame,
        wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
        other => return Err(format!("Surface unavailable: {other:?}")),
    };

    let view = output.texture.create_view(
        &wgpu::TextureViewDescriptor::default()
    );

    let mut encoder = renderer.device.create_command_encoder(
        &wgpu::CommandEncoderDescriptor {
            label: Some("Warnet First GPU Frame"),
        }
    );

    {
        let _pass = encoder.begin_render_pass(
            &wgpu::RenderPassDescriptor {
                label: Some("First GPU Color Pass"),
                color_attachments: &[Some(
                    wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(
                                wgpu::Color {
                                    r: 0.08,
                                    g: 0.18,
                                    b: 0.32,
                                    a: 1.0,
                                }
                            ),
                            store: wgpu::StoreOp::Store,
                        },
                    }
                )],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            }
        );
    }

    renderer.queue.submit(
        Some(encoder.finish())
    );

    renderer.queue.present(output);

    Ok(())
}

pub fn shutdown() {
    let mut state = storage()
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    *state = None;
}
