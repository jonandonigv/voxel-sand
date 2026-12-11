use std::sync::Arc;

use bytemuck::Zeroable;
use glam::{Mat4, Vec3, Vec4};
use crate::camera::Camera;
use wgpu::util::DeviceExt;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, Buffer, BufferBindingType, BufferDescriptor, BufferUsages,
    ColorTargetState, ColorWrites, DepthStencilState, Device, FragmentState, MultisampleState,
    PipelineLayoutDescriptor, PrimitiveState, Queue, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, ShaderModuleDescriptor, ShaderSource,
    Surface, SurfaceConfiguration, Texture, TextureDescriptor, TextureDimension, TextureFormat,
    TextureUsages, TextureView, TextureViewDescriptor, VertexBufferLayout, VertexFormat, VertexStepMode,
    VertexState, BufferSize,
};

use crate::buffer::{self, Instance};
use crate::mesh::{INDICES, VERTICES};
use crate::shader::SHADER;

/// Renderer coordinating the instanced-cube pipeline.
pub struct Renderer {
    window: Arc<dyn winit::window::Window>,
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    bind_group: BindGroup,
    uniform_buffer: Buffer,
    mesh_vertex_buffer: Buffer,
    mesh_index_buffer: Buffer,
    index_count: u32,
    instance_buffer: Buffer,
    instance_capacity: usize,
    instance_count: usize,
    camera: Camera,
    depth_texture: Texture,
    depth_view: TextureView,
}

impl Renderer {
    pub fn new(window: Arc<dyn winit::window::Window>) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone()).expect("surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .expect("adapter");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("device");

        let size = window.surface_size();
        let width = size.width.max(1);
        let height = size.height.max(1);
        let mut config = surface
            .get_default_config(&adapter, width, height)
            .expect("config");
        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&device, &config);

        let camera = Camera::default();

        // Shader module.
        let shader_module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("voxel-shader"),
            source: ShaderSource::Wgsl(SHADER.into()),
        });

        // Uniform buffer (view-proj).
        let view_proj = camera.build_view_projection_matrix();
        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("uniform-buffer"),
            contents: bytemuck::cast_slice(&[view_proj.to_cols_array_2d()]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        // Bind group layout.
        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("bind-group-layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: BufferSize::new(64),
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("bind-group"),
            layout: &bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        // Pipeline layout.
        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("pipeline-layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        // Mesh buffers.
        let mesh_vertex_buffer = buffer::create_vertex_buffer(&device, &VERTICES[..]);
        let mesh_index_buffer = buffer::create_index_buffer(&device, &INDICES[..]);
        let index_count = INDICES.len() as u32;

        // Instance buffer: start with a static grid of cubes.
        let instances = static_grid();
        let instance_capacity = instances.len().max(1);
        let instance_buffer = buffer::create_instance_buffer(&device, &instances);

        // Depth texture.
        let (depth_texture, depth_view) = create_depth_texture(&device, &config);

        // Pipeline.
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("voxel-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader_module,
                entry_point: Some("vs_main"),
                buffers: &[Some(VertexBufferLayout {
                        array_stride: std::mem::size_of::<crate::mesh::Vertex>() as u64,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute {
                                offset: 0,
                                shader_location: 0,
                                format: VertexFormat::Float32x3,
                            },
                            wgpu::VertexAttribute {
                                offset: 12,
                                shader_location: 1,
                                format: VertexFormat::Float32x3,
                            },
                        ],
                    }),
                    Some(VertexBufferLayout {
                        array_stride: buffer::INSTANCE_SIZE as u64,
                        step_mode: VertexStepMode::Instance,
                        attributes: &[
                            wgpu::VertexAttribute {
                                offset: 0,
                                shader_location: 2,
                                format: VertexFormat::Float32x3,
                            },
                            wgpu::VertexAttribute {
                                offset: 12,
                                shader_location: 3,
                                format: VertexFormat::Float32x4,
                            },
                        ],
                    }),
                ],
                compilation_options: Default::default(),
            },
            fragment: Some(FragmentState {
                module: &shader_module,
                entry_point: Some("fs_main"),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        Self {
            window,
            surface,
            device,
            queue,
            config,
            pipeline,
            bind_group,
            uniform_buffer,
            mesh_vertex_buffer,
            mesh_index_buffer,
            index_count,
            instance_buffer,
            instance_capacity,
            instance_count: instances.len(),
            camera,
            depth_texture,
            depth_view,
        }
    }

    pub fn window(&self) -> &Arc<dyn winit::window::Window> {
        &self.window
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        let (dt, dv) = create_depth_texture(&self.device, &self.config);
        self.depth_texture = dt;
        self.depth_view = dv;

        self.camera.aspect = width as f32 / height as f32;
        let view_proj = self.camera.build_view_projection_matrix();
        self.queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[view_proj.to_cols_array_2d()]));
    }

    pub fn set_instances(&mut self, instances: &[Instance]) {
        if instances.len() > self.instance_capacity {
            self.instance_capacity = instances.len().max(1);
            self.instance_buffer = buffer::empty_instance_buffer(&self.device, self.instance_capacity);
        }
        if !instances.is_empty() {
            self.queue
                .write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(instances));
        }
        self.instance_count = instances.len();
    }

    pub fn set_camera(&mut self, camera: &Camera) {
        self.camera = *camera;
        let view_proj = camera.build_view_projection_matrix();

        self.queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[view_proj.to_cols_array_2d()]));
    }

    pub fn screen_to_world_ray(&self, px: f64, py: f64) -> (glam::Vec3, glam::Vec3) {
        let width = self.config.width.max(1) as f32;
        let height = self.config.height.max(1) as f32;
        let vp = self.camera.build_view_projection_matrix().to_cols_array_2d();
        let m = glam::Mat4::from_cols_array_2d(&vp);
        let inv = m.inverse();
        let ndc_x = (2.0 * px as f32 / width) - 1.0;
        let ndc_y = 1.0 - (2.0 * py as f32 / height);
        let near = inv * glam::Vec4::new(ndc_x, ndc_y, 0.0, 1.0);
        let far = inv * glam::Vec4::new(ndc_x, ndc_y, 1.0, 1.0);
        let near = near / near.w;
        let far = far / far.w;
        let origin = near.truncate();
        let dir = (far - near).truncate();
        (origin, dir)
    }

    pub fn instance_count(&self) -> u32 {
        self.instance_count as u32
    }

    pub fn render(&mut self) {
        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            _ => return,
        };
        let view = output.texture.create_view(&TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("render"),
        });

        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("voxel-pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.12,
                            g: 0.12,
                            b: 0.12,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.set_vertex_buffer(0, self.mesh_vertex_buffer.slice(..));
            pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
            pass.set_index_buffer(self.mesh_index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            if self.instance_count() > 0 {
                pass.draw_indexed(0..self.index_count, 0, 0..self.instance_count());
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);
    }
}

fn default_view_proj(width: u32, height: u32) -> [[f32; 4]; 4] {
    let aspect = width as f32 / height as f32;
    let proj = glam::camera::rh::proj::vulkan::perspective(45.0_f32.to_radians(), aspect, 0.1, 100.0);
    let center = Vec3::new(32.0, 24.0, 32.0);
    let eye = center + Vec3::new(80.0, 80.0, 80.0);
    let f = (center - eye).normalize();
    let s = f.cross(Vec3::Y).normalize();
    let u = s.cross(f);
    let view = Mat4::from_cols(
        Vec4::new(s.x, u.x, -f.x, 0.0),
        Vec4::new(s.y, u.y, -f.y, 0.0),
        Vec4::new(s.z, u.z, -f.z, 0.0),
        Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    );
    (proj * view).to_cols_array_2d()
}

fn static_grid() -> Vec<Instance> {
    let mut instances = Vec::new();
    for x in 0..4 {
        for y in 0..4 {
            for z in 0..4 {
                instances.push(Instance::new(
                    Vec3::new(x as f32, y as f32, z as f32),
                    Vec4::new(0.8, 0.7, 0.2, 1.0),
                ));
            }
        }
    }
    instances
}

fn create_depth_texture(device: &Device, config: &SurfaceConfiguration) -> (Texture, TextureView) {
    let texture = device.create_texture(&TextureDescriptor {
        label: Some("depth-texture"),
        size: wgpu::Extent3d {
            width: config.width,
            height: config.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Depth32Float,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2),
    });
    let view = texture.create_view(&TextureViewDescriptor::default());
    (texture, view)
}

// Re-export for convenience.
pub use crate::buffer::Instance as InstanceData;
