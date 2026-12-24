//! Xwin adapter skeleton.
//!
//! All Windows drawing systems (GDI / DirectX / OpenGL) are unified into
//! Vulkan commands. The adapter translates every native draw call into a
//! `VulkanCommand`, and the sink (Xwin, which already incorporates Vulkan)
//! receives only Vulkan. Xwin is not finalized: the sink is replaceable.

pub mod xwin;
pub mod hosts;
pub mod theme;

use std::collections::HashMap;

/// Native Windows drawing API being unified. Vulkan is the target, not a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NativeDrawingApi {
    Gdi,
    DirectX,
    Direct2D,
    DirectWrite,
    GdiPlus,
    OpenGl,
}

/// Unified Vulkan command. Every native draw call is translated into this.
#[derive(Debug, Clone, PartialEq)]
pub struct VulkanCommand {
    /// Original native API, kept only for provenance / debugging.
    pub origin: NativeDrawingApi,
    /// Vulkan operation (e.g. "vkQueuePresentKHR", "vkCmdDraw").
    pub vk_op: String,
    pub args: Vec<String>,
    pub sequence: u64,
}

/// A replaceable Vulkan sink. `XwinSink` is one candidate.
pub trait VulkanSink {
    fn name(&self) -> &'static str;
    fn submit(&mut self, cmd: &VulkanCommand) -> Result<(), String>;
    fn flush(&mut self) -> Result<(), String>;
}

#[derive(Default)]
pub struct MemorySink {
    pub received: Vec<VulkanCommand>,
}
impl VulkanSink for MemorySink {
    fn name(&self) -> &'static str { "memory" }
    fn submit(&mut self, cmd: &VulkanCommand) -> Result<(), String> {
        self.received.push(cmd.clone());
        Ok(())
    }
    fn flush(&mut self) -> Result<(), String> { Ok(()) }
}

/// Counting sink for stress tests: discards payloads, keeps only counts,
/// so 10^7+ iterations do not exhaust RAM.
#[derive(Default)]
pub struct CountSink {
    pub count: u64,
    pub last_sequence: u64,
}
impl VulkanSink for CountSink {
    fn name(&self) -> &'static str { "count" }
    fn submit(&mut self, cmd: &VulkanCommand) -> Result<(), String> {
        self.count += 1;
        self.last_sequence = cmd.sequence;
        Ok(())
    }
    fn flush(&mut self) -> Result<(), String> { Ok(()) }
}

#[derive(Default)]
pub struct XwinSink {
    pub received: Vec<VulkanCommand>,
}
impl VulkanSink for XwinSink {
    fn name(&self) -> &'static str { "xwin" }
    fn submit(&mut self, cmd: &VulkanCommand) -> Result<(), String> {
        self.received.push(cmd.clone());
        Ok(())
    }
    fn flush(&mut self) -> Result<(), String> { Ok(()) }
}

/// Allowed native operations per API. Anything outside this table is rejected
/// (nonsense input must not be silently mapped to a Vulkan command).
pub fn allowed_ops(api: NativeDrawingApi) -> &'static [&'static str] {
    match api {
        NativeDrawingApi::Gdi => &["BitBlt", "DrawText", "LineTo"],
        NativeDrawingApi::DirectX => &["Present", "DrawIndexed"],
        NativeDrawingApi::Direct2D => &["DrawImage", "FillGeometry"],
        NativeDrawingApi::DirectWrite => &["DrawText"],
        NativeDrawingApi::GdiPlus => &["DrawImage", "DrawString"],
        NativeDrawingApi::OpenGl => &["glDrawArrays", "glDrawElements"],
    }
}

/// Translate a native drawing call into its Vulkan equivalent.
/// Returns Err for unknown / nonsense operations (boundary: only allowlisted ops pass).
pub fn to_vulkan_command(api: NativeDrawingApi, native_op: &str) -> Result<&'static str, String> {
    if native_op.is_empty() {
        return Err("empty native op".into());
    }
    if !allowed_ops(api).contains(&native_op) {
        return Err(format!("unknown native op for {:?}: {}", api, native_op));
    }
    Ok(match (api, native_op) {
        (NativeDrawingApi::Gdi, "BitBlt") => "vkCmdBlitImage",
        (NativeDrawingApi::Gdi, _) => "vkCmdDraw",
        (NativeDrawingApi::DirectX, "Present") => "vkQueuePresentKHR",
        (NativeDrawingApi::DirectX, _) => "vkCmdDrawIndexed",
        (NativeDrawingApi::Direct2D, "DrawImage") => "vkCmdCopyImage",
        (NativeDrawingApi::Direct2D, _) => "vkCmdDraw",
        (NativeDrawingApi::DirectWrite, _) => "vkCmdDraw",
        (NativeDrawingApi::GdiPlus, "DrawImage") => "vkCmdCopyImage",
        (NativeDrawingApi::GdiPlus, _) => "vkCmdDraw",
        (NativeDrawingApi::OpenGl, "glDrawArrays") => "vkCmdDraw",
        (NativeDrawingApi::OpenGl, "glDrawElements") => "vkCmdDrawIndexed",
        _ => unreachable!("allowlist checked above"),
    })
}

/// Boundary limits: max 16 args, max 256 bytes per arg.
pub const MAX_ARGS: usize = 16;
pub const MAX_ARG_LEN: usize = 256;

pub struct Adapter<S: VulkanSink> {
    sink: S,
    next_seq: u64,
    seen: HashMap<NativeDrawingApi, u64>,
}

impl<S: VulkanSink> Adapter<S> {
    pub fn new(sink: S) -> Self {
        Self { sink, next_seq: 1, seen: HashMap::new() }
    }

    pub fn submit(&mut self, api: NativeDrawingApi, native_op: &str, args: Vec<String>) -> Result<u64, String> {
        let vk_op = to_vulkan_command(api, native_op)?;
        if args.len() > MAX_ARGS {
            return Err(format!("too many args: {} > {}", args.len(), MAX_ARGS));
        }
        if args.iter().any(|a| a.len() > MAX_ARG_LEN) {
            return Err("arg too long".into());
        }
        let cmd = VulkanCommand {
            origin: api,
            vk_op: vk_op.to_string(),
            args,
            sequence: self.next_seq,
        };
        self.next_seq += 1;
        *self.seen.entry(api).or_insert(0) += 1;
        self.sink.submit(&cmd)?;
        Ok(cmd.sequence)
    }

    pub fn flush(&mut self) -> Result<(), String> {
        self.sink.flush()
    }

    pub fn sink_name(&self) -> &'static str {
        self.sink.name()
    }

    pub fn per_api_counts(&self) -> HashMap<NativeDrawingApi, u64> {
        self.seen.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_apis_unify_to_vulkan() {
        let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
        a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![]).unwrap();
        a.submit(NativeDrawingApi::DirectX, "Present", vec![]).unwrap();
        a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![]).unwrap();
        a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![]).unwrap();
        a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![]).unwrap();
        a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![]).unwrap();
        a.flush().unwrap();
        let counts = a.per_api_counts();
        assert_eq!(counts[&NativeDrawingApi::Gdi], 1);
        assert_eq!(counts[&NativeDrawingApi::DirectX], 1);
        assert_eq!(counts[&NativeDrawingApi::OpenGl], 1);
        assert_eq!(counts[&NativeDrawingApi::Direct2D], 1);
        assert_eq!(counts[&NativeDrawingApi::DirectWrite], 1);
        assert_eq!(counts[&NativeDrawingApi::GdiPlus], 1);
        assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
        assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
        assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
        assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
        assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
        assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    }
    #[test]
    fn xwin_sink_receives_only_vulkan() {
        let mut a: Adapter<XwinSink> = Adapter::new(XwinSink::default());
        a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![]).unwrap();
        assert_eq!(a.sink_name(), "xwin");
    }
}
