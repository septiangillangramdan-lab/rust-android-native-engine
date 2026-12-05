use ndk::native_window::NativeWindow;
use raw_window_handle::{
    AndroidDisplayHandle,
    AndroidNdkWindowHandle,
    RawDisplayHandle,
    RawWindowHandle,
};
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::{Mutex, OnceLock};
use wgpu::util::DeviceExt;

const SHADER: &str = r#"
struct Uniforms {
    angle: f32,
    aspect: f32,
    padding: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    let a = uniforms.angle;
    let c = cos(a);
    let s = sin(a);

    // Rotasi sumbu Y
    let x1 = input.position.x * c + input.position.z * s;
    let z1 = -input.position.x * s + input.position.z * c;

    // Rotasi sumbu X
    let ax = a * 0.65;
    let cx = cos(ax);
    let sx = sin(ax);

    let y2 = input.position.y * cx - z1 * sx;
    let z2 = input.position.y * sx + z1 * cx;

    // Perspektif kamera
    let depth = z2 + 4.5;

    var output: VertexOutput;
    output.position = vec4<f32>(
        x1 * 1.8 / (depth * uniforms.aspect),
        y2 * 1.8 / depth,
        (depth - 0.1) / 19.9,
        1.0
    );

    output.color = input.color;
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(input.color, 1.0);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    angle: f32,
    aspect: f32,
    padding: [f32; 2],
}

const VERTICES: [Vertex; 8] = [
    Vertex { position: [-1.0, -1.0,  1.0], color: [1.0, 0.2, 0.2] },
    Vertex { position: [ 1.0, -1.0,  1.0], color: [1.0, 0.7, 0.1] },
    Vertex { position: [ 1.0,  1.0,  1.0], color: [0.2, 1.0, 0.3] },
    Vertex { position: [-1.0,  1.0,  1.0], color: [0.2, 0.8, 1.0] },
    Vertex { position: [-1.0, -1.0, -1.0], color: [0.8, 0.2, 1.0] },
    Vertex { position: [ 1.0, -1.0, -1.0], color: [1.0, 0.3, 0.7] },
    Vertex { position: [ 1.0,  1.0, -1.0], color: [0.3, 0.5, 1.0] },
    Vertex { position: [-1.0,  1.0, -1.0], color: [0.2, 1.0, 0.8] },
];

const INDICES: [u16; 36] = [
    0, 1, 2,  0, 2, 3,
    5, 4, 7,  5, 7, 6,
    4, 0, 3,  4, 3, 7,
    1, 5, 6,  1, 6, 2,
    3, 2, 6,  3, 6, 7,
    4, 5, 1,  4, 1, 0,
];

pub struct GpuRenderer {
    // Surface harus dihancurkan sebelum window dan instance.
    surface: wgpu::Surface<'static>,
    _window: NativeWindow,
    _instance: wgpu::Instance,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    depth_view: wgpu::TextureView,
    index_count: u32,
    aspect: f32,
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

    let display_handle =
        RawDisplayHandle::Android(AndroidDisplayHandle::new());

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

    let config = surface
        .get_default_config(&adapter, width, height)
        .ok_or("Surface configuration unavailable")?;

    surface.configure(&device, &config);

    let shader = device.create_shader_module(
        wgpu::ShaderModuleDescriptor {
            label: Some("Warnet 3D Cube Shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        }
    );

    let aspect = width as f32 / height as f32;

    let initial_uniforms = Uniforms {
        angle: 0.0,
        aspect,
        padding: [0.0; 2],
    };

    let uniform_buffer = device.create_buffer_init(
        &wgpu::util::BufferInitDescriptor {
            label: Some("Cube Uniform Buffer"),
            contents: bytemuck::bytes_of(&initial_uniforms),
            usage: wgpu::BufferUsages::UNIFORM
                | wgpu::BufferUsages::COPY_DST,
        }
    );

    let bind_group_layout =
        device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("Cube Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            }
        );

    let bind_group = device.create_bind_group(
        &wgpu::BindGroupDescriptor {
            label: Some("Cube Bind Group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        }
    );

    let pipeline_layout = device.create_pipeline_layout(
        &wgpu::PipelineLayoutDescriptor {
            label: Some("Cube Pipeline Layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        }
    );

    const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![
            0 => Float32x3,
            1 => Float32x3
        ];

    let vertex_layout = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATTRIBUTES,
    };

    let pipeline = device.create_render_pipeline(
        &wgpu::RenderPipelineDescriptor {
            label: Some("Warnet 3D Cube Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(vertex_layout)],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        }
    );

    let vertex_buffer = device.create_buffer_init(
        &wgpu::util::BufferInitDescriptor {
            label: Some("Cube Vertex Buffer"),
            contents: bytemuck::cast_slice(&VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        }
    );

    let index_buffer = device.create_buffer_init(
        &wgpu::util::BufferInitDescriptor {
            label: Some("Cube Index Buffer"),
            contents: bytemuck::cast_slice(&INDICES),
            usage: wgpu::BufferUsages::INDEX,
        }
    );

    let depth_texture = device.create_texture(
        &wgpu::TextureDescriptor {
            label: Some("Cube Depth Texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        }
    );

    let depth_view = depth_texture.create_view(
        &wgpu::TextureViewDescriptor::default()
    );

    let renderer = GpuRenderer {
        surface,
        _window: window,
        _instance: instance,
        device,
        queue,
        pipeline,
        vertex_buffer,
        index_buffer,
        uniform_buffer,
        bind_group,
        depth_view,
        index_count: INDICES.len() as u32,
        aspect,
    };

    {
        let mut state = storage()
            .lock()
            .unwrap_or_else(|e| e.into_inner());

        *state = Some(renderer);
    }

    render(0.0)?;

    Ok(format!(
        "GPU RENDERING: SUCCESS\nGPU: {}\nBACKEND: {:?}\n3D CUBE: READY",
        info.name,
        info.backend
    ))
}

pub fn render(angle: f32) -> Result<(), String> {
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

    let uniforms = Uniforms {
        angle,
        aspect: renderer.aspect,
        padding: [0.0; 2],
    };

    renderer.queue.write_buffer(
        &renderer.uniform_buffer,
        0,
        bytemuck::bytes_of(&uniforms),
    );

    let view = output.texture.create_view(
        &wgpu::TextureViewDescriptor::default()
    );

    let mut encoder = renderer.device.create_command_encoder(
        &wgpu::CommandEncoderDescriptor {
            label: Some("Warnet 3D Cube Encoder"),
        }
    );

    {
        let mut pass = encoder.begin_render_pass(
            &wgpu::RenderPassDescriptor {
                label: Some("Warnet 3D Cube Pass"),
                color_attachments: &[Some(
                    wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(
                                wgpu::Color {
                                    r: 0.025,
                                    g: 0.035,
                                    b: 0.09,
                                    a: 1.0,
                                }
                            ),
                            store: wgpu::StoreOp::Store,
                        },
                    }
                )],
                depth_stencil_attachment: Some(
                    wgpu::RenderPassDepthStencilAttachment {
                        view: &renderer.depth_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }
                ),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            }
        );

        pass.set_pipeline(&renderer.pipeline);
        pass.set_bind_group(0, &renderer.bind_group, &[]);
        pass.set_vertex_buffer(
            0,
            renderer.vertex_buffer.slice(..)
        );
        pass.set_index_buffer(
            renderer.index_buffer.slice(..),
            wgpu::IndexFormat::Uint16
        );
        pass.draw_indexed(
            0..renderer.index_count,
            0,
            0..1
        );
    }

    renderer.queue.submit(Some(encoder.finish()));
    renderer.queue.present(output);

    Ok(())
}

pub fn shutdown() {
    let mut state = storage()
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    *state = None;
}
