//! Xwin-side integration.
//!
//! Xwin (the X11 DDX for Windows) currently renders via GDI shadow /
//! DirectDraw. To let X-window take over all GUI, Xwin itself must be
//! modified: replace the GDI shadow engine with a Vulkan present engine,
//! and route every native draw call through the unified Vulkan adapter.
//!
//! This module is the Rust-side contract for that modification. It does not
//! link to the C X.Org server; the C side (hw/xwin/) must be patched to call
//! into this interface (or an equivalent FFI boundary).

use crate::{NativeDrawingApi, VulkanCommand, VulkanSink};

/// Xwin-side engine: presents Vulkan commands as X11 output.
/// The C XWin DDX calls `present()` instead of its GDI BitBlt path.
pub trait XwinEngine {
    fn name(&self) -> &'static str;
    fn present(&mut self, cmd: &VulkanCommand) -> Result<(), String>;
    fn create_window(&mut self, id: u64, x: i32, y: i32, w: u32, h: u32) -> Result<(), String>;
    fn destroy_window(&mut self, id: u64) -> Result<(), String>;
}

/// Vulkan-present engine: the modified Xwin rendering path.
/// Replaces the GDI shadow framebuffer with Vulkan presentation.
#[derive(Default)]
pub struct VulkanPresentEngine {
    pub presented: Vec<VulkanCommand>,
    pub windows: std::collections::HashMap<u64, (i32, i32, u32, u32)>,
}

impl XwinEngine for VulkanPresentEngine {
    fn name(&self) -> &'static str { "vulkan-present" }
    fn present(&mut self, cmd: &VulkanCommand) -> Result<(), String> {
        self.presented.push(cmd.clone());
        Ok(())
    }
    fn create_window(&mut self, id: u64, x: i32, y: i32, w: u32, h: u32) -> Result<(), String> {
        if w == 0 || h == 0 {
            return Err("zero-size window".into());
        }
        if self.windows.contains_key(&id) {
            return Err("duplicate window id".into());
        }
        self.windows.insert(id, (x, y, w, h));
        Ok(())
    }
    fn destroy_window(&mut self, id: u64) -> Result<(), String> {
        self.windows.remove(&id).ok_or_else(|| "unknown window".to_string())?;
        Ok(())
    }
}

/// Adapter for Xwin: unifies all native drawing APIs into Vulkan and
/// presents them through an XwinEngine.
pub struct XwinAdapter<E: XwinEngine> {
    engine: E,
    seq: u64,
}

impl<E: XwinEngine> XwinAdapter<E> {
    pub fn new(engine: E) -> Self {
        Self { engine, seq: 1 }
    }

    pub fn draw(&mut self, api: NativeDrawingApi, native_op: &str, args: Vec<String>) -> Result<u64, String> {
        let vk_op = crate::to_vulkan_command(api, native_op)?;
        let cmd = VulkanCommand {
            origin: api,
            vk_op: vk_op.to_string(),
            args,
            sequence: self.seq,
        };
        self.seq += 1;
        self.engine.present(&cmd)?;
        Ok(cmd.sequence)
    }

    pub fn create_window(&mut self, id: u64, x: i32, y: i32, w: u32, h: u32) -> Result<(), String> {
        self.engine.create_window(id, x, y, w, h)
    }

    pub fn destroy_window(&mut self, id: u64) -> Result<(), String> {
        self.engine.destroy_window(id)
    }

    pub fn engine_name(&self) -> &'static str {
        self.engine.name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xwin_engine_rejects_bad_window() {
        let mut e = VulkanPresentEngine::default();
        assert!(e.create_window(1, 0, 0, 0, 100).is_err());
        assert!(e.create_window(1, 0, 0, 100, 100).is_ok());
        assert!(e.create_window(1, 0, 0, 100, 100).is_err());
        assert!(e.destroy_window(1).is_ok());
        assert!(e.destroy_window(1).is_err());
    }
    #[test]
    fn adapter_presents_only_vulkan() {
        let mut a = XwinAdapter::new(VulkanPresentEngine::default());
        a.draw(NativeDrawingApi::Gdi, "BitBlt", vec![]).unwrap();
        a.draw(NativeDrawingApi::DirectX, "Present", vec![]).unwrap();
        assert!(a.draw(NativeDrawingApi::Gdi, "Present", vec![]).is_err());
        assert_eq!(a.engine_name(), "vulkan-present");
    }
}
