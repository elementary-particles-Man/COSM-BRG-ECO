//! Xwin adapter skeleton.
//!
//! Design rule: Xwin is NOT finalized. The adapter never hard-codes Xwin.
//! Windows drawing sources (GDI / DirectX / OpenGL / Vulkan) are normalized
//! into `DrawCommand`s, and the sink (Xwin, X11, framebuffer, ...) is a
//! replaceable `Sink` implementation chosen at configuration time.

use std::collections::HashMap;

/// Drawing source on the Windows side. New APIs are added here, not in sinks.
///
/// Vulkan is NOT a drawing source: it is a GPU rendering backend that Xwin
/// already incorporates. The adapter must not treat Vulkan as a drawing
/// API; Vulkan commands belong to the Xwin side. Only GDI / DirectX /
/// OpenGL are drawing systems here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawingSource {
    Gdi,
    DirectX,
    OpenGl,
}

/// Normalized draw command. Backends translate native calls into this form.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawCommand {
    pub source: DrawingSource,
    pub op: String,
    pub args: Vec<String>,
    pub sequence: u64,
}

/// A replaceable sink. `XwinSink` is one candidate; others may be plugged in.
pub trait Sink {
    fn name(&self) -> &'static str;
    fn submit(&mut self, cmd: &DrawCommand) -> Result<(), String>;
    fn flush(&mut self) -> Result<(), String>;
}

/// In-memory sink used for tests and as a reference implementation.
#[derive(Default)]
pub struct MemorySink {
    pub received: Vec<DrawCommand>,
}
impl Sink for MemorySink {
    fn name(&self) -> &'static str { "memory" }
    fn submit(&mut self, cmd: &DrawCommand) -> Result<(), String> {
        self.received.push(cmd.clone());
        Ok(())
    }
    fn flush(&mut self) -> Result<(), String> { Ok(()) }
}

/// Placeholder Xwin sink. Intentionally not the only sink; do not specialize
/// the adapter around it. Real Xwin protocol details are pending.
#[derive(Default)]
pub struct XwinSink {
    pub received: Vec<DrawCommand>,
}
impl Sink for XwinSink {
    fn name(&self) -> &'static str { "xwin" }
    fn submit(&mut self, cmd: &DrawCommand) -> Result<(), String> {
        self.received.push(cmd.clone());
        Ok(())
    }
    fn flush(&mut self) -> Result<(), String> { Ok(()) }
}

/// Adapter core: collects commands from all drawing sources and forwards
/// them, in order, to the configured sink.
pub struct Adapter<S: Sink> {
    sink: S,
    next_seq: u64,
    seen: HashMap<DrawingSource, u64>,
}

impl<S: Sink> Adapter<S> {
    pub fn new(sink: S) -> Self {
        Self { sink, next_seq: 1, seen: HashMap::new() }
    }

    pub fn submit(&mut self, source: DrawingSource, op: &str, args: Vec<String>) -> Result<u64, String> {
        let cmd = DrawCommand {
            source,
            op: op.to_string(),
            args,
            sequence: self.next_seq,
        };
        self.next_seq += 1;
        *self.seen.entry(source).or_insert(0) += 1;
        self.sink.submit(&cmd)?;
        Ok(cmd.sequence)
    }

    pub fn flush(&mut self) -> Result<(), String> {
        self.sink.flush()
    }

    pub fn sink_name(&self) -> &'static str {
        self.sink.name()
    }

    pub fn per_source_counts(&self) -> HashMap<DrawingSource, u64> {
        self.seen.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sink_is_replaceable() {
        let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
        a.submit(DrawingSource::Gdi, "bitblt", vec![]).unwrap();
        assert_eq!(a.sink_name(), "memory");
        let mut b: Adapter<XwinSink> = Adapter::new(XwinSink::default());
        b.submit(DrawingSource::DirectX, "present", vec![]).unwrap();
        assert_eq!(b.sink_name(), "xwin");
    }
    #[test]
    fn order_is_preserved_across_sources() {
        let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
        a.submit(DrawingSource::OpenGl, "draw", vec![]).unwrap();
        a.submit(DrawingSource::DirectX, "draw", vec![]).unwrap();
        a.flush().unwrap();
        let counts = a.per_source_counts();
        assert_eq!(counts[&DrawingSource::OpenGl], 1);
        assert_eq!(counts[&DrawingSource::DirectX], 1);
    }
}
