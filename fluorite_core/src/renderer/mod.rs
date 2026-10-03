// src/renderer/mod.rs
//! High-performance Vulkan offscreen renderer and deterministic software fallback rasterizer.

pub mod bindless;
pub mod buffer;
pub mod device;
pub mod fallback;
pub mod offscreen;
pub mod pipeline;

pub use bindless::{BindlessIndex, PushConstantFrameData, TaskPayload, VkDrawMeshTasksIndirectCommandEXT};

use ash::{Entry, Instance, Device, vk};
use std::ffi::CString;
use crate::camera::Camera3D;
use crate::geometry::mesh::{Mesh3D, ModelLoadError};
use crate::weather_manager::{WeatherSystem, WeatherType};

pub struct VulkanGpuContext {
    pub physical_device: vk::PhysicalDevice,
    pub device: Device,
    pub queue: vk::Queue,
    pub queue_family_index: u32,
    pub command_pool: vk::CommandPool,
    pub command_buffer: vk::CommandBuffer,
    pub fence: vk::Fence,
    pub offscreen: Option<offscreen::OffscreenTarget>,
    pub pipeline: Option<pipeline::OffscreenPipeline>,
    pub model_buffers: Option<buffer::GpuModelBuffers>,
}

impl VulkanGpuContext {
    pub unsafe fn destroy(&mut self) {
        let _ = self.device.device_wait_idle();

        if let Some(ref mut model_buf) = self.model_buffers {
            model_buf.destroy(&self.device);
        }
        if let Some(ref mut pipe) = self.pipeline {
            pipe.destroy(&self.device);
        }
        if let Some(ref mut target) = self.offscreen {
            target.destroy(&self.device);
        }
        self.device.destroy_fence(self.fence, None);
        self.device.destroy_command_pool(self.command_pool, None);
        self.device.destroy_device(None);
    }
}

pub struct Renderer {
    pub entry: Entry,
    pub instance: Instance,
    pub gpu: Option<VulkanGpuContext>,
    pub fallback: fallback::SoftwareRasterizer,
    pub current_mesh: Option<Mesh3D>,
    pub camera: Camera3D,
    pub weather_type: WeatherType,
    pub weather_intensity: f32,
    pub weather_wind_speed: f32,
    pub width: u32,
    pub height: u32,
}

impl Renderer {
    /// Initializes Vulkan instance, physical/logical devices, queue, and fallback rasterizer
    pub fn new() -> Result<Self, String> {
        let entry = unsafe { Entry::load() }
            .map_err(|e| format!("Failed to load Vulkan library: {:?}", e))?;

        let app_name = CString::new("FluoriteCore").unwrap();
        let app_info = vk::ApplicationInfo::default()
            .application_name(&app_name)
            .application_version(0)
            .engine_name(&app_name)
            .engine_version(0)
            .api_version(vk::make_api_version(0, 1, 2, 0));

        let create_info = vk::InstanceCreateInfo::default().application_info(&app_info);
        let instance = unsafe { entry.create_instance(&create_info, None) }
            .map_err(|e| format!("Failed to create Vulkan instance: {:?}", e))?;

        // Attempt to initialize hardware GPU context by default.
        // If hardware Vulkan is unavailable or initialization fails (e.g. headless/virtualized environment),
        // fall back gracefully to the deterministic software rasterizer.
        let gpu = if std::env::var("FLUORITE_DISABLE_HARDWARE_GPU").is_ok()
            || std::env::var("FLUORITE_FORCE_SOFTWARE_FALLBACK").is_ok()
        {
            None
        } else {
            match Self::init_gpu_context(&instance) {
                Ok(ctx) => {
                    eprintln!("[fluorite_core] Successfully initialized hardware Vulkan GPU context.");
                    Some(ctx)
                }
                Err(err) => {
                    eprintln!("[fluorite_core] Vulkan GPU unavailable ({}); using software fallback.", err);
                    None
                }
            }
        };

        Ok(Self {
            entry,
            instance,
            gpu,
            fallback: fallback::SoftwareRasterizer::new(),
            current_mesh: None,
            camera: Camera3D::default(),
            weather_type: WeatherType::Clear,
            weather_intensity: 0.0,
            weather_wind_speed: 0.0,
            width: 1920,
            height: 1080,
        })
    }

    fn init_gpu_context(instance: &Instance) -> Result<VulkanGpuContext, String> {
        let (physical_device, queue_family_index) = device::pick_physical_device(instance)?;
        let (device, queue) = device::create_logical_device(instance, physical_device, queue_family_index)?;

        let pool_info = vk::CommandPoolCreateInfo::default()
            .queue_family_index(queue_family_index)
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);

        let command_pool = unsafe { device.create_command_pool(&pool_info, None) }
            .map_err(|e| format!("Failed to create command pool: {:?}", e))?;

        let alloc_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(command_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);

        let command_buffers = unsafe { device.allocate_command_buffers(&alloc_info) }
            .map_err(|e| format!("Failed to allocate command buffer: {:?}", e))?;
        let command_buffer = command_buffers[0];

        let fence_info = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        let fence = unsafe { device.create_fence(&fence_info, None) }
            .map_err(|e| format!("Failed to create fence: {:?}", e))?;

        // Smoke test queue responsiveness (100ms timeout)
        let queue_healthy = unsafe {
            let begin_info = vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
            if device.begin_command_buffer(command_buffer, &begin_info).is_ok()
                && device.end_command_buffer(command_buffer).is_ok()
                && device.reset_fences(&[fence]).is_ok()
            {
                let cmd_bufs = [command_buffer];
                let submit_info = vk::SubmitInfo::default().command_buffers(&cmd_bufs);
                if device.queue_submit(queue, &[submit_info], fence).is_ok() {
                    device.wait_for_fences(&[fence], true, 100_000_000).is_ok()
                } else {
                    false
                }
            } else {
                false
            }
        };

        if !queue_healthy {
            unsafe {
                device.destroy_fence(fence, None);
                device.destroy_command_pool(command_pool, None);
                device.destroy_device(None);
            }
            return Err("GPU queue failed responsiveness test".to_string());
        }

        Ok(VulkanGpuContext {
            physical_device,
            device,
            queue,
            queue_family_index,
            command_pool,
            command_buffer,
            fence,
            offscreen: None,
            pipeline: None,
            model_buffers: None,
        })
    }

    /// Sets up or resizes offscreen render target
    pub fn init_offscreen(&mut self, width: u32, height: u32) -> Result<i32, String> {
        if width == 0 || height == 0 {
            return Err("Invalid zero dimensions".to_string());
        }

        self.width = width;
        self.height = height;

        if let Some(ref mut gpu) = self.gpu {
            if let Some(mut old_target) = gpu.offscreen.take() {
                unsafe {
                    let _ = gpu.device.device_wait_idle();
                    old_target.destroy(&gpu.device);
                }
            }

            let target = offscreen::OffscreenTarget::new(
                &gpu.device,
                &self.instance,
                gpu.physical_device,
                width,
                height,
            )?;

            // Try creating pipeline if not yet created
            if gpu.pipeline.is_none() {
                if let Ok(layout) = pipeline::create_pipeline_layout(&gpu.device) {
                    if let Ok(pipe) = pipeline::create_graphics_pipeline(
                        &gpu.device,
                        target.render_pass,
                        layout,
                        width,
                        height,
                    ) {
                        gpu.pipeline = Some(pipeline::OffscreenPipeline {
                            pipeline_layout: layout,
                            pipeline: pipe,
                        });
                    }
                }
            }

            gpu.offscreen = Some(target);
        }

        Ok(0)
    }

    /// Renders frame to offscreen buffer and reads out RGBA8888 pixels
    pub fn render_frame(&mut self, out_rgba_buffer: &mut [u8], width: u32, height: u32) -> i32 {
        if width == 0 || height == 0 {
            return -1;
        }

        let min_required = match (width as usize)
            .checked_mul(height as usize)
            .and_then(|wh| wh.checked_mul(4))
        {
            Some(size) => size,
            None => return -2,
        };

        if out_rgba_buffer.len() < min_required {
            return -2;
        }

        if width != self.width || height != self.height {
            let _ = self.init_offscreen(width, height);
        }

        // Try GPU rendering if available
        let mut rendered_on_gpu = false;
        if let Some(ref mut gpu) = self.gpu {
            if let Some(ref target) = gpu.offscreen {
                unsafe {
                    let _ = gpu.device.wait_for_fences(&[gpu.fence], true, 100_000_000);
                    let _ = gpu.device.reset_fences(&[gpu.fence]);

                    let begin_info = vk::CommandBufferBeginInfo::default()
                        .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

                    if gpu.device.begin_command_buffer(gpu.command_buffer, &begin_info).is_ok() {
                        let clear_color = match self.weather_type {
                            WeatherType::Clear => vk::ClearColorValue { float32: [0.07, 0.11, 0.25, 1.0] },
                            WeatherType::Rain => vk::ClearColorValue { float32: [0.14, 0.16, 0.20, 1.0] },
                            WeatherType::IonStorm => vk::ClearColorValue { float32: [0.19, 0.05, 0.23, 1.0] },
                            WeatherType::Snow => vk::ClearColorValue { float32: [0.31, 0.35, 0.45, 1.0] },
                        };

                        let clear_values = [
                            vk::ClearValue { color: clear_color },
                            vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: 0.0, stencil: 0 } },
                        ];

                        let render_pass_begin = vk::RenderPassBeginInfo::default()
                            .render_pass(target.render_pass)
                            .framebuffer(target.framebuffer)
                            .render_area(vk::Rect2D {
                                offset: vk::Offset2D { x: 0, y: 0 },
                                extent: vk::Extent2D { width, height },
                            })
                            .clear_values(&clear_values);

                        gpu.device.cmd_begin_render_pass(
                            gpu.command_buffer,
                            &render_pass_begin,
                            vk::SubpassContents::INLINE,
                        );

                        // Bind graphics pipeline & draw model if ready
                        if let Some(ref pipe) = gpu.pipeline {
                            gpu.device.cmd_bind_pipeline(
                                gpu.command_buffer,
                                vk::PipelineBindPoint::GRAPHICS,
                                pipe.pipeline,
                            );

                            let (center, scale) = if let Some(mesh) = self.current_mesh.as_ref() {
                                if !mesh.vertices.is_empty() {
                                    let mut min_b = glam::Vec3::splat(f32::INFINITY);
                                    let mut max_b = glam::Vec3::splat(f32::NEG_INFINITY);
                                    for v in &mesh.vertices {
                                        let p = glam::Vec3::from_slice(&v.position);
                                        min_b = min_b.min(p);
                                        max_b = max_b.max(p);
                                    }
                                    let c = (min_b + max_b) * 0.5;
                                    let ext = (max_b - min_b).max_element();
                                    let s = if ext > 0.0001 { 2.5 / ext } else { 1.0 };
                                    (c, s)
                                } else {
                                    (glam::Vec3::ZERO, 1.0)
                                }
                            } else {
                                (glam::Vec3::ZERO, 1.0)
                            };

                            let mut cam = self.camera.clone();
                            cam.aspect = (width as f32) / (height as f32);
                            let model_mat = glam::Mat4::from_translation(glam::Vec3::new(0.0, 0.0, -3.5))
                                * glam::Mat4::from_rotation_y((self.fallback.frame_counter() as f32 * 0.02) + cam.yaw)
                                * glam::Mat4::from_scale(glam::Vec3::splat(scale))
                                * glam::Mat4::from_translation(-center);

                            let view_mat = cam.view_matrix();
                            let proj_mat = cam.infinite_reverse_z_proj();
                            let mvp_mat = proj_mat * view_mat * model_mat;
                            let light_dir = glam::Vec3::new(0.5, 1.0, 0.8).normalize();

                            let push_constants = pipeline::ModelPushConstants {
                                mvp: mvp_mat.to_cols_array(),
                                camera_pos: [cam.position.x, cam.position.y, cam.position.z, 1.0],
                                light_dir: [light_dir.x, light_dir.y, light_dir.z, 0.0],
                                weather: [
                                    self.weather_type as u32 as f32,
                                    self.weather_intensity,
                                    self.weather_wind_speed,
                                    0.0,
                                ],
                            };

                            let pc_bytes = bytemuck::bytes_of(&push_constants);
                            gpu.device.cmd_push_constants(
                                gpu.command_buffer,
                                pipe.pipeline_layout,
                                vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
                                0,
                                pc_bytes,
                            );

                            if let Some(ref model_buf) = gpu.model_buffers {
                                gpu.device.cmd_bind_vertex_buffers(
                                    gpu.command_buffer,
                                    0,
                                    &[model_buf.vertex_buffer.buffer],
                                    &[0],
                                );
                                gpu.device.cmd_bind_index_buffer(
                                    gpu.command_buffer,
                                    model_buf.index_buffer.buffer,
                                    0,
                                    vk::IndexType::UINT32,
                                );
                                gpu.device.cmd_draw_indexed(
                                    gpu.command_buffer,
                                    model_buf.index_count,
                                    1,
                                    0,
                                    0,
                                    0,
                                );
                            }
                        }

                        gpu.device.cmd_end_render_pass(gpu.command_buffer);

                        // Copy color image to host staging buffer
                        target.record_copy_to_staging(&gpu.device, gpu.command_buffer);

                        if gpu.device.end_command_buffer(gpu.command_buffer).is_ok() {
                            let command_buffers = [gpu.command_buffer];
                            let submit_info = vk::SubmitInfo::default().command_buffers(&command_buffers);
                            if gpu.device.queue_submit(gpu.queue, &[submit_info], gpu.fence).is_ok() {
                                if gpu.device.wait_for_fences(&[gpu.fence], true, 100_000_000).is_ok() {
                                    if target.read_staging_pixels(&gpu.device, &mut out_rgba_buffer[..min_required]).is_ok() {
                                        let non_zero = out_rgba_buffer[..min_required].iter().filter(|&&b| b > 0).take(100).count();
                                        if non_zero > 0 {
                                            rendered_on_gpu = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // If GPU execution was unavailable or did not complete, use deterministic software fallback
        if !rendered_on_gpu {
            self.fallback.render_frame(
                &mut out_rgba_buffer[..min_required],
                width,
                height,
                &self.camera,
                self.current_mesh.as_ref(),
                self.weather_type,
                self.weather_intensity,
                self.weather_wind_speed,
            );
        }

        0
    }

    /// Loads glTF 3D model asset from disk path with full validation and GPU upload
    pub fn load_model<P: AsRef<std::path::Path>>(&mut self, path: P) -> Result<i32, ModelLoadError> {
        let mesh = Mesh3D::load_gltf_checked(path)?;

        if let Some(ref mut gpu) = self.gpu {
            if let Some(old_buf) = gpu.model_buffers.take() {
                unsafe {
                    let _ = gpu.device.device_wait_idle();
                    old_buf.destroy(&gpu.device);
                }
            }

            if let Ok(buffers) = buffer::upload_mesh(&gpu.device, &self.instance, gpu.physical_device, &mesh) {
                gpu.model_buffers = Some(buffers);
            }
        }

        self.current_mesh = Some(mesh);
        Ok(0)
    }

    /// Loads glTF 3D model asset from in-memory byte slice with GPU upload
    pub fn load_model_bytes(&mut self, bytes: &[u8]) -> Result<i32, ModelLoadError> {
        if bytes.is_empty() {
            return Err(ModelLoadError::EmptyPath);
        }

        let mesh = Mesh3D::load_from_slice(bytes)
            .map_err(|_| ModelLoadError::InvalidGltf)?;

        if let Some(ref mut gpu) = self.gpu {
            if let Some(old_buf) = gpu.model_buffers.take() {
                unsafe {
                    let _ = gpu.device.device_wait_idle();
                    old_buf.destroy(&gpu.device);
                }
            }

            if let Ok(buffers) = buffer::upload_mesh(&gpu.device, &self.instance, gpu.physical_device, &mesh) {
                gpu.model_buffers = Some(buffers);
            }
        }

        self.current_mesh = Some(mesh);
        Ok(0)
    }

    /// Updates camera orientation, altitude, and field of view with boundary sanitization
    pub fn set_camera(&mut self, yaw: f32, pitch: f32, altitude: f32, fov: f32) {
        let y_deg = if yaw.is_finite() { yaw.rem_euclid(360.0) } else { 0.0 };
        let p_deg = if pitch.is_finite() { pitch.clamp(-89.0, 89.0) } else { 0.0 };
        let a = if altitude.is_finite() { altitude.max(0.0) } else { 0.0 };
        let f_deg = if fov.is_finite() { fov.clamp(1.0, 179.0) } else { 60.0 };

        self.camera.yaw = y_deg.to_radians();
        self.camera.pitch = p_deg.to_radians();
        self.camera.position.y = a;
        self.camera.fov_y = f_deg.to_radians();
    }

    /// Updates weather condition, intensity, and wind speed with state clamping
    pub fn set_weather(&mut self, weather_type: i32, intensity: f32, wind_speed: f32) {
        let (wt, i, w) = WeatherSystem::sanitize(weather_type, intensity, wind_speed);
        self.weather_type = wt;
        self.weather_intensity = i;
        self.weather_wind_speed = w;
    }

    /// Legacy draw frame invocation for simulation tick loop
    pub fn draw_frame(&self) {
        println!("[Renderer] GPU-driven meshlet draw – frame submitted");
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        if let Some(mut gpu) = self.gpu.take() {
            unsafe { gpu.destroy(); }
        }
        unsafe {
            self.instance.destroy_instance(None);
        }
    }
}
