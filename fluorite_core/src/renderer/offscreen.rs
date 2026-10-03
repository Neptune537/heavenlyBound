// src/renderer/offscreen.rs
//! Offscreen render target, depth buffer, render pass, framebuffer, and host staging buffer readout.

use ash::{Device, Instance, vk};
use crate::renderer::device::{find_depth_format, find_memory_type};

pub struct OffscreenTarget {
    pub color_image: vk::Image,
    pub color_memory: vk::DeviceMemory,
    pub color_view: vk::ImageView,
    pub color_format: vk::Format,

    pub depth_image: vk::Image,
    pub depth_memory: vk::DeviceMemory,
    pub depth_view: vk::ImageView,
    pub depth_format: vk::Format,

    pub render_pass: vk::RenderPass,
    pub framebuffer: vk::Framebuffer,

    pub staging_buffer: vk::Buffer,
    pub staging_memory: vk::DeviceMemory,
    pub staging_size: vk::DeviceSize,

    pub width: u32,
    pub height: u32,
}

impl OffscreenTarget {
    pub fn new(
        device: &Device,
        instance: &Instance,
        physical_device: vk::PhysicalDevice,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        let mem_props = unsafe { instance.get_physical_device_memory_properties(physical_device) };
        let color_format = vk::Format::R8G8B8A8_UNORM;
        let depth_format = find_depth_format(instance, physical_device);

        // 1. Create Render Pass
        let color_attachment = vk::AttachmentDescription::default()
            .format(color_format)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL);

        let depth_attachment = vk::AttachmentDescription::default()
            .format(depth_format)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::DONT_CARE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

        let color_ref = vk::AttachmentReference::default()
            .attachment(0)
            .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL);

        let depth_ref = vk::AttachmentReference::default()
            .attachment(1)
            .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

        let color_refs = [color_ref];
        let subpass = vk::SubpassDescription::default()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .color_attachments(&color_refs)
            .depth_stencil_attachment(&depth_ref);

        let dependency = vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS)
            .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS)
            .src_access_mask(vk::AccessFlags::empty())
            .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE);

        let attachments = [color_attachment, depth_attachment];
        let subpasses = [subpass];
        let dependencies = [dependency];

        let render_pass_info = vk::RenderPassCreateInfo::default()
            .attachments(&attachments)
            .subpasses(&subpasses)
            .dependencies(&dependencies);

        let render_pass = unsafe { device.create_render_pass(&render_pass_info, None) }
            .map_err(|e| format!("Failed to create offscreen render pass: {:?}", e))?;

        // 2. Create Color Image (RGBA8888, 4 bytes per pixel)
        let color_image_info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(color_format)
            .extent(vk::Extent3D { width, height, depth: 1 })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED);

        let color_image = unsafe { device.create_image(&color_image_info, None) }
            .map_err(|e| format!("Failed to create color image: {:?}", e))?;

        let color_mem_reqs = unsafe { device.get_image_memory_requirements(color_image) };
        let color_mem_type = find_memory_type(
            &mem_props,
            color_mem_reqs.memory_type_bits,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        ).unwrap_or(0);

        let color_alloc = vk::MemoryAllocateInfo::default()
            .allocation_size(color_mem_reqs.size)
            .memory_type_index(color_mem_type);

        let color_memory = unsafe { device.allocate_memory(&color_alloc, None) }
            .map_err(|e| format!("Failed to allocate color image memory: {:?}", e))?;

        unsafe { device.bind_image_memory(color_image, color_memory, 0) }
            .map_err(|e| format!("Failed to bind color image memory: {:?}", e))?;

        let color_view_info = vk::ImageViewCreateInfo::default()
            .image(color_image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(color_format)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            });

        let color_view = unsafe { device.create_image_view(&color_view_info, None) }
            .map_err(|e| format!("Failed to create color image view: {:?}", e))?;

        // 3. Create Depth Image
        let depth_image_info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(depth_format)
            .extent(vk::Extent3D { width, height, depth: 1 })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED);

        let depth_image = unsafe { device.create_image(&depth_image_info, None) }
            .map_err(|e| format!("Failed to create depth image: {:?}", e))?;

        let depth_mem_reqs = unsafe { device.get_image_memory_requirements(depth_image) };
        let depth_mem_type = find_memory_type(
            &mem_props,
            depth_mem_reqs.memory_type_bits,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        ).unwrap_or(0);

        let depth_alloc = vk::MemoryAllocateInfo::default()
            .allocation_size(depth_mem_reqs.size)
            .memory_type_index(depth_mem_type);

        let depth_memory = unsafe { device.allocate_memory(&depth_alloc, None) }
            .map_err(|e| format!("Failed to allocate depth image memory: {:?}", e))?;

        unsafe { device.bind_image_memory(depth_image, depth_memory, 0) }
            .map_err(|e| format!("Failed to bind depth image memory: {:?}", e))?;

        let depth_view_info = vk::ImageViewCreateInfo::default()
            .image(depth_image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(depth_format)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::DEPTH,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            });

        let depth_view = unsafe { device.create_image_view(&depth_view_info, None) }
            .map_err(|e| format!("Failed to create depth image view: {:?}", e))?;

        // 4. Create Framebuffer
        let fb_attachments = [color_view, depth_view];
        let fb_info = vk::FramebufferCreateInfo::default()
            .render_pass(render_pass)
            .attachments(&fb_attachments)
            .width(width)
            .height(height)
            .layers(1);

        let framebuffer = unsafe { device.create_framebuffer(&fb_info, None) }
            .map_err(|e| format!("Failed to create framebuffer: {:?}", e))?;

        // 5. Create Staging Readout Buffer (width * height * 4 bytes)
        let staging_size = match (width as vk::DeviceSize)
            .checked_mul(height as vk::DeviceSize)
            .and_then(|wh| wh.checked_mul(4))
        {
            Some(s) => s,
            None => return Err("Framebuffer dimensions overflow DeviceSize".to_string()),
        };
        let staging_buf_info = vk::BufferCreateInfo::default()
            .size(staging_size)
            .usage(vk::BufferUsageFlags::TRANSFER_DST)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);

        let staging_buffer = unsafe { device.create_buffer(&staging_buf_info, None) }
            .map_err(|e| format!("Failed to create staging buffer: {:?}", e))?;

        let staging_mem_reqs = unsafe { device.get_buffer_memory_requirements(staging_buffer) };
        let staging_mem_type = find_memory_type(
            &mem_props,
            staging_mem_reqs.memory_type_bits,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        ).ok_or_else(|| "Failed to find host visible coherent memory for staging buffer".to_string())?;

        let staging_alloc = vk::MemoryAllocateInfo::default()
            .allocation_size(staging_mem_reqs.size)
            .memory_type_index(staging_mem_type);

        let staging_memory = unsafe { device.allocate_memory(&staging_alloc, None) }
            .map_err(|e| format!("Failed to allocate staging memory: {:?}", e))?;

        unsafe { device.bind_buffer_memory(staging_buffer, staging_memory, 0) }
            .map_err(|e| format!("Failed to bind staging buffer memory: {:?}", e))?;

        Ok(Self {
            color_image,
            color_memory,
            color_view,
            color_format,
            depth_image,
            depth_memory,
            depth_view,
            depth_format,
            render_pass,
            framebuffer,
            staging_buffer,
            staging_memory,
            staging_size,
            width,
            height,
        })
    }

    /// Records a copy of the rendered color image into the host-visible staging buffer
    pub unsafe fn record_copy_to_staging(&self, device: &Device, cmd: vk::CommandBuffer) {
        let copy_region = vk::BufferImageCopy::default()
            .buffer_offset(0)
            .buffer_row_length(0)
            .buffer_image_height(0)
            .image_subresource(vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            })
            .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
            .image_extent(vk::Extent3D {
                width: self.width,
                height: self.height,
                depth: 1,
            });

        let regions = [copy_region];
        device.cmd_copy_image_to_buffer(
            cmd,
            self.color_image,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            self.staging_buffer,
            &regions,
        );
    }

    /// Reads mapped RGBA bytes from the staging buffer into destination buffer
    pub unsafe fn read_staging_pixels(&self, device: &Device, out_slice: &mut [u8]) -> Result<(), String> {
        let required_len = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|wh| wh.checked_mul(4))
            .unwrap_or(0);
        let byte_len = required_len.min(out_slice.len()).min(self.staging_size as usize);
        let ptr = device.map_memory(self.staging_memory, 0, self.staging_size, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("Failed to map staging memory: {:?}", e))?;

        std::ptr::copy_nonoverlapping(ptr as *const u8, out_slice.as_mut_ptr(), byte_len);
        device.unmap_memory(self.staging_memory);
        Ok(())
    }

    pub unsafe fn destroy(&mut self, device: &Device) {
        device.destroy_framebuffer(self.framebuffer, None);
        device.destroy_image_view(self.color_view, None);
        device.destroy_image_view(self.depth_view, None);
        device.destroy_image(self.color_image, None);
        device.destroy_image(self.depth_image, None);
        device.free_memory(self.color_memory, None);
        device.free_memory(self.depth_memory, None);
        device.destroy_render_pass(self.render_pass, None);
        device.destroy_buffer(self.staging_buffer, None);
        device.free_memory(self.staging_memory, None);
    }
}
