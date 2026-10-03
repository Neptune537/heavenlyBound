// src/renderer/device.rs
//! Vulkan physical device picking, logical device creation, and memory management.

use ash::{Device, Instance, vk};

/// Selects a suitable physical device supporting graphics queue operations
pub fn pick_physical_device(instance: &Instance) -> Result<(vk::PhysicalDevice, u32), String> {
    let physical_devices = unsafe { instance.enumerate_physical_devices() }
        .map_err(|e| format!("Failed to enumerate physical devices: {:?}", e))?;

    if physical_devices.is_empty() {
        return Err("No Vulkan physical devices found on system".to_string());
    }

    let mut best_device = None;
    let mut best_queue_idx = None;
    let mut best_score = -1;

    for &device in &physical_devices {
        let properties = unsafe { instance.get_physical_device_properties(device) };
        let device_name = unsafe { std::ffi::CStr::from_ptr(properties.device_name.as_ptr()) }
            .to_string_lossy()
            .to_lowercase();

        // Skip non-functional virtual/wrapper/CPU drivers in headless or virtualized sessions
        if device_name.contains("d3d12")
            || device_name.contains("llvmpipe")
            || device_name.contains("warp")
            || device_name.contains("mesa")
            || device_name.contains("dozen")
            || device_name.contains("basic render")
            || properties.vendor_id == 0x10005
            || properties.device_type == vk::PhysicalDeviceType::CPU
            || properties.device_type == vk::PhysicalDeviceType::OTHER
        {
            continue;
        }

        // Only select genuine hardware GPUs (discrete or integrated)
        if properties.device_type != vk::PhysicalDeviceType::DISCRETE_GPU
            && properties.device_type != vk::PhysicalDeviceType::INTEGRATED_GPU
        {
            continue;
        }

        let queue_families = unsafe { instance.get_physical_device_queue_family_properties(device) };

        for (idx, family) in queue_families.iter().enumerate() {
            if family.queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                let score = match properties.device_type {
                    vk::PhysicalDeviceType::DISCRETE_GPU => 100,
                    vk::PhysicalDeviceType::INTEGRATED_GPU => 50,
                    _ => 10,
                };
                if score > best_score {
                    best_score = score;
                    best_device = Some(device);
                    best_queue_idx = Some(idx as u32);
                }
                break;
            }
        }
    }

    match (best_device, best_queue_idx) {
        (Some(dev), Some(q_idx)) => Ok((dev, q_idx)),
        _ => Err("No supported hardware Vulkan physical device available".to_string()),
    }
}

/// Creates a Vulkan logical device and retrieves the primary graphics queue
pub fn create_logical_device(
    instance: &Instance,
    physical_device: vk::PhysicalDevice,
    queue_family_index: u32,
) -> Result<(Device, vk::Queue), String> {
    let queue_priorities = [1.0f32];
    let queue_create_info = vk::DeviceQueueCreateInfo::default()
        .queue_family_index(queue_family_index)
        .queue_priorities(&queue_priorities);

    let queue_infos = [queue_create_info];
    let device_create_info = vk::DeviceCreateInfo::default()
        .queue_create_infos(&queue_infos);

    let device = unsafe { instance.create_device(physical_device, &device_create_info, None) }
        .map_err(|e| format!("Failed to create Vulkan logical device: {:?}", e))?;

    let queue = unsafe { device.get_device_queue(queue_family_index, 0) };

    Ok((device, queue))
}

/// Finds a memory type matching the required bit filter and property flags
pub fn find_memory_type(
    mem_props: &vk::PhysicalDeviceMemoryProperties,
    type_filter: u32,
    properties: vk::MemoryPropertyFlags,
) -> Option<u32> {
    for i in 0..mem_props.memory_type_count {
        if (type_filter & (1 << i)) != 0
            && (mem_props.memory_types[i as usize].property_flags & properties) == properties
        {
            return Some(i);
        }
    }
    None
}

/// Queries physical device format support and selects an optimal depth format
pub fn find_depth_format(instance: &Instance, physical_device: vk::PhysicalDevice) -> vk::Format {
    let candidates = [
        vk::Format::D32_SFLOAT,
        vk::Format::D32_SFLOAT_S8_UINT,
        vk::Format::D24_UNORM_S8_UINT,
        vk::Format::D16_UNORM,
    ];

    for &format in &candidates {
        let props = unsafe { instance.get_physical_device_format_properties(physical_device, format) };
        if props.optimal_tiling_features.contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT) {
            return format;
        }
    }

    vk::Format::D32_SFLOAT
}
