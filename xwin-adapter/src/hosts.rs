//! Xwin is not a final form. It is an extensible host that can carry
//! X11, Wayland, and Windows native surfaces. New protocols are added here
//! without changing the unified Vulkan translation layer.

use crate::{VulkanCommand, XwinEngine};

/// Supported host protocols. Adding a protocol is a new enum variant
/// plus a new `HostBackend` implementation; the adapter core is untouched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HostProtocol {
    X11,
    Wayland,
    Windows,
}

pub trait HostBackend {
    fn protocol(&self) -> HostProtocol;
    fn present(&mut self, cmd: &VulkanCommand) -> Result<(), String>;
    fn create_surface(&mut self, id: u64, w: u32, h: u32) -> Result<(), String>;
    fn destroy_surface(&mut self, id: u64) -> Result<(), String>;
}

#[derive(Default)]
pub struct X11Backend {
    pub surfaces: std::collections::HashSet<u64>,
}
impl HostBackend for X11Backend {
    fn protocol(&self) -> HostProtocol { HostProtocol::X11 }
    fn present(&mut self, cmd: &VulkanCommand) -> Result<(), String> {
        if cmd.vk_op.is_empty() { return Err("empty vk_op".into()); }
        Ok(())
    }
    fn create_surface(&mut self, id: u64, w: u32, h: u32) -> Result<(), String> {
        if w == 0 || h == 0 { return Err("zero-size surface".into()); }
        self.surfaces.insert(id);
        Ok(())
    }
    fn destroy_surface(&mut self, id: u64) -> Result<(), String> {
        self.surfaces.remove(&id).then(|| ()).ok_or_else(|| "unknown surface".to_string())
    }
}

#[derive(Default)]
pub struct WaylandBackend {
    pub surfaces: std::collections::HashSet<u64>,
}
impl HostBackend for WaylandBackend {
    fn protocol(&self) -> HostProtocol { HostProtocol::Wayland }
    fn present(&mut self, cmd: &VulkanCommand) -> Result<(), String> {
        if cmd.vk_op.is_empty() { return Err("empty vk_op".into()); }
        Ok(())
    }
    fn create_surface(&mut self, id: u64, w: u32, h: u32) -> Result<(), String> {
        if w == 0 || h == 0 { return Err("zero-size surface".into()); }
        self.surfaces.insert(id);
        Ok(())
    }
    fn destroy_surface(&mut self, id: u64) -> Result<(), String> {
        self.surfaces.remove(&id).then(|| ()).ok_or_else(|| "unknown surface".to_string())
    }
}

#[derive(Default)]
pub struct WindowsBackend {
    pub windows: std::collections::HashSet<u64>,
}
impl HostBackend for WindowsBackend {
    fn protocol(&self) -> HostProtocol { HostProtocol::Windows }
    fn present(&mut self, cmd: &VulkanCommand) -> Result<(), String> {
        if cmd.vk_op.is_empty() { return Err("empty vk_op".into()); }
        Ok(())
    }
    fn create_surface(&mut self, id: u64, w: u32, h: u32) -> Result<(), String> {
        if w == 0 || h == 0 { return Err("zero-size window".into()); }
        self.windows.insert(id);
        Ok(())
    }
    fn destroy_surface(&mut self, id: u64) -> Result<(), String> {
        self.windows.remove(&id).then(|| ()).ok_or_else(|| "unknown window".to_string())
    }
}

/// Host router: dispatch Vulkan commands to whichever backend is selected.
/// The router is the extension point — new protocols plug in here.
pub struct HostRouter<B: HostBackend> {
    backend: B,
}

impl<B: HostBackend> HostRouter<B> {
    pub fn new(backend: B) -> Self { Self { backend } }
    pub fn protocol(&self) -> HostProtocol { self.backend.protocol() }
    pub fn present(&mut self, cmd: &VulkanCommand) -> Result<(), String> {
        self.backend.present(cmd)
    }
    pub fn create_surface(&mut self, id: u64, w: u32, h: u32) -> Result<(), String> {
        self.backend.create_surface(id, w, h)
    }
    pub fn destroy_surface(&mut self, id: u64) -> Result<(), String> {
        self.backend.destroy_surface(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_three_hosts_accept_vulkan() {
        let cmd = crate::VulkanCommand {
            origin: crate::NativeDrawingApi::Gdi,
            vk_op: "vkCmdDraw".into(),
            args: vec![],
            sequence: 1,
        };
        for proto in [HostProtocol::X11, HostProtocol::Wayland, HostProtocol::Windows] {
            match proto {
                HostProtocol::X11 => {
                    let mut r = HostRouter::new(X11Backend::default());
                    assert_eq!(r.protocol(), HostProtocol::X11);
                    r.create_surface(1, 100, 100).unwrap();
                    r.present(&cmd).unwrap();
                    r.destroy_surface(1).unwrap();
                }
                HostProtocol::Wayland => {
                    let mut r = HostRouter::new(WaylandBackend::default());
                    assert_eq!(r.protocol(), HostProtocol::Wayland);
                    r.create_surface(1, 100, 100).unwrap();
                    r.present(&cmd).unwrap();
                    r.destroy_surface(1).unwrap();
                }
                HostProtocol::Windows => {
                    let mut r = HostRouter::new(WindowsBackend::default());
                    assert_eq!(r.protocol(), HostProtocol::Windows);
                    r.create_surface(1, 100, 100).unwrap();
                    r.present(&cmd).unwrap();
                    r.destroy_surface(1).unwrap();
                }
            }
        }
    }
    #[test]
    fn zero_size_rejected_on_every_host() {
        assert!(X11Backend::default().create_surface(1, 0, 100).is_err());
        assert!(WaylandBackend::default().create_surface(1, 100, 0).is_err());
        assert!(WindowsBackend::default().create_surface(1, 0, 0).is_err());
    }
}
