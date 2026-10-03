// src/vulkan_surface.rs
//! Vulkan Swapchain Surface Embedding across Win32, Android, Linux, Apple, & Flutter External Textures.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceHandleType {
    Win32Hwnd(usize),
    AndroidNativeWindow(*mut std::ffi::c_void),
    X11Window(u64),
    WaylandSurface(*mut std::ffi::c_void),
    CAMetalLayer(*mut std::ffi::c_void),
    FlutterExternalTextureId(i64),
}

unsafe impl Send for SurfaceHandleType {}
unsafe impl Sync for SurfaceHandleType {}

pub struct VulkanSurfaceEmbedder {
    pub surface_type: SurfaceHandleType,
    pub width: u32,
    pub height: u32,
    pub current_timeline_value: u64,
}

impl VulkanSurfaceEmbedder {
    pub fn new(surface_type: SurfaceHandleType, width: u32, height: u32) -> Self {
        Self {
            surface_type,
            width,
            height,
            current_timeline_value: 0,
        }
    }

    /// Advances the GPU timeline semaphore non-blocking frame counter
    pub fn advance_timeline(&mut self) -> u64 {
        self.current_timeline_value += 1;
        self.current_timeline_value
    }

    /// Resizes surface dimensions on window resize
    pub fn resize(&mut self, new_width: u32, new_height: u32) {
        self.width = new_width;
        self.height = new_height;
    }
}
