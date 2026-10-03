// src/renderer/buffer.rs
//! GPU buffer allocation and vertex/index data uploading for 3D meshes.

use ash::vk;
use crate::geometry::Mesh3D;

pub struct GpuBuffer {
    pub buffer: vk::Buffer,
    pub memory: vk::DeviceMemory,
    pub size: vk::DeviceSize,
}

impl GpuBuffer {
    pub unsafe fn destroy(&self, device: &ash::Device) {
        device.destroy_buffer(self.buffer, None);
        device.free_memory(self.memory, None);
    }
}

pub struct GpuModelBuffers {
    pub vertex_buffer: GpuBuffer,
    pub index_buffer: GpuBuffer,
    pub index_count: u32,
    pub vertex_count: u32,
}

impl GpuModelBuffers {
    pub unsafe fn destroy(&self, device: &ash::Device) {
        self.vertex_buffer.destroy(device);
        self.index_buffer.destroy(device);
    }
}

pub fn create_buffer(
    device: &ash::Device,
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    size: vk::DeviceSize,
    usage: vk::BufferUsageFlags,
    properties: vk::MemoryPropertyFlags,
) -> Result<GpuBuffer, String> {
    let create_info = vk::BufferCreateInfo::default()
        .size(size)
        .usage(usage)
        .sharing_mode(vk::SharingMode::EXCLUSIVE);

    let buffer = unsafe { device.create_buffer(&create_info, None) }
        .map_err(|e| format!("Failed to create buffer: {:?}", e))?;

    let mem_reqs = unsafe { device.get_buffer_memory_requirements(buffer) };
    let mem_props = unsafe { instance.get_physical_device_memory_properties(physical_device) };

    let memory_type_index = crate::renderer::device::find_memory_type(
        &mem_props,
        mem_reqs.memory_type_bits,
        properties,
    ).ok_or_else(|| "Failed to find matching memory type for buffer".to_string())?;

    let alloc_info = vk::MemoryAllocateInfo::default()
        .allocation_size(mem_reqs.size)
        .memory_type_index(memory_type_index);

    let memory = unsafe { device.allocate_memory(&alloc_info, None) }
        .map_err(|e| format!("Failed to allocate device memory: {:?}", e))?;

    unsafe { device.bind_buffer_memory(buffer, memory, 0) }
        .map_err(|e| format!("Failed to bind buffer memory: {:?}", e))?;

    Ok(GpuBuffer { buffer, memory, size: mem_reqs.size })
}

pub fn upload_mesh(
    device: &ash::Device,
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    mesh: &Mesh3D,
) -> Result<GpuModelBuffers, String> {
    if mesh.vertices.is_empty() {
        return Err("Cannot upload empty mesh to GPU".to_string());
    }

    // 1. Allocate & upload vertex buffer (48 bytes per vertex)
    let vertex_bytes: &[u8] = bytemuck::cast_slice(&mesh.vertices);
    let vertex_size = vertex_bytes.len() as vk::DeviceSize;
    let vertex_buffer = create_buffer(
        device,
        instance,
        physical_device,
        vertex_size,
        vk::BufferUsageFlags::VERTEX_BUFFER,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;

    unsafe {
        let ptr = device.map_memory(vertex_buffer.memory, 0, vertex_size, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("Failed to map vertex buffer: {:?}", e))?;
        std::ptr::copy_nonoverlapping(vertex_bytes.as_ptr(), ptr as *mut u8, vertex_bytes.len());
        device.unmap_memory(vertex_buffer.memory);
    }

    // 2. Allocate & upload index buffer (4 bytes per index)
    let indices: Vec<u32> = if mesh.indices.is_empty() {
        (0..mesh.vertices.len() as u32).collect()
    } else {
        mesh.indices.clone()
    };

    let index_bytes: &[u8] = bytemuck::cast_slice(&indices);
    let index_size = index_bytes.len() as vk::DeviceSize;
    let index_buffer = create_buffer(
        device,
        instance,
        physical_device,
        index_size,
        vk::BufferUsageFlags::INDEX_BUFFER,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;

    unsafe {
        let ptr = device.map_memory(index_buffer.memory, 0, index_size, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("Failed to map index buffer: {:?}", e))?;
        std::ptr::copy_nonoverlapping(index_bytes.as_ptr(), ptr as *mut u8, index_bytes.len());
        device.unmap_memory(index_buffer.memory);
    }

    Ok(GpuModelBuffers {
        vertex_buffer,
        index_buffer,
        index_count: indices.len() as u32,
        vertex_count: mesh.vertices.len() as u32,
    })
}
