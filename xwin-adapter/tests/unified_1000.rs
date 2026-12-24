use xwin_adapter::{Adapter, MemorySink, NativeDrawingApi, to_vulkan_command};

#[test]
fn unified_0000_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0000".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0001_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0001".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0002_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0002".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0003_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0003".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0004_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0004".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0005_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0005".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0006_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0006".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0007_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0007".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0008_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0008".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0009_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0009".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0010_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0010".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0011_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0011".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0012_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0012".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0013_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0013".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0014_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0014".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0015_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0015".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0016_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0016".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0017_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0017".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0018_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0018".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0019_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0019".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0020_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0020".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0021_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0021".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0022_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0022".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0023_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0023".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0024_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0024".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0025_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0025".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0026_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0026".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0027_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0027".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0028_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0028".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0029_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0029".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0030_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0030".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0031_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0031".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0032_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0032".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0033_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0033".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0034_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0034".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0035_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0035".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0036_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0036".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0037_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0037".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0038_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0038".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0039_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0039".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0040_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0040".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0041_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0041".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0042_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0042".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0043_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0043".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0044_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0044".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0045_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0045".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0046_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0046".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0047_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0047".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0048_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0048".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0049_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0049".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0050_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0050".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0051_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0051".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0052_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0052".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0053_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0053".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0054_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0054".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0055_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0055".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0056_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0056".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0057_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0057".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0058_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0058".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0059_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0059".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0060_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0060".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0061_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0061".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0062_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0062".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0063_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0063".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0064_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0064".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0065_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0065".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0066_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0066".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0067_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0067".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0068_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0068".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0069_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0069".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0070_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0070".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0071_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0071".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0072_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0072".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0073_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0073".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0074_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0074".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0075_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0075".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0076_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0076".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0077_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0077".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0078_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0078".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0079_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0079".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0080_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0080".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0081_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0081".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0082_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0082".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0083_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0083".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0084_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0084".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0085_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0085".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0086_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0086".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0087_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0087".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0088_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0088".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0089_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0089".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0090_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0090".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0091_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0091".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0092_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0092".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0093_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0093".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0094_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0094".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0095_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0095".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0096_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0096".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0097_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0097".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0098_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0098".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0099_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0099".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0100_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0100".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0101_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0101".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0102_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0102".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0103_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0103".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0104_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0104".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0105_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0105".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0106_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0106".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0107_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0107".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0108_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0108".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0109_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0109".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0110_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0110".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0111_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0111".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0112_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0112".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0113_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0113".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0114_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0114".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0115_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0115".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0116_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0116".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0117_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0117".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0118_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0118".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0119_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0119".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0120_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0120".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0121_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0121".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0122_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0122".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0123_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0123".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0124_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0124".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0125_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0125".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0126_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0126".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0127_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0127".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0128_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0128".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0129_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0129".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0130_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0130".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0131_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0131".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0132_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0132".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0133_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0133".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0134_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0134".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0135_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0135".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0136_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0136".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0137_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0137".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0138_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0138".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0139_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0139".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0140_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0140".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0141_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0141".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0142_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0142".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0143_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0143".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0144_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0144".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0145_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0145".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0146_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0146".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0147_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0147".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0148_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0148".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0149_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0149".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0150_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0150".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0151_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0151".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0152_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0152".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0153_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0153".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0154_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0154".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0155_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0155".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0156_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0156".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0157_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0157".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0158_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0158".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0159_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0159".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0160_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0160".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0161_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0161".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0162_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0162".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0163_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0163".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0164_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0164".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0165_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0165".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0166_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0166".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0167_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0167".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0168_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0168".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0169_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0169".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0170_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0170".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0171_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0171".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0172_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0172".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0173_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0173".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0174_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0174".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0175_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0175".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0176_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0176".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0177_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0177".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0178_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0178".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0179_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0179".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0180_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0180".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0181_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0181".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0182_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0182".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0183_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0183".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0184_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0184".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0185_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0185".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0186_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0186".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0187_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0187".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0188_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0188".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0189_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0189".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0190_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0190".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0191_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0191".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0192_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0192".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0193_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0193".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0194_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0194".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0195_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0195".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0196_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0196".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0197_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0197".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0198_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0198".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0199_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0199".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0200_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0200".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0201_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0201".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0202_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0202".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0203_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0203".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0204_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0204".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0205_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0205".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0206_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0206".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0207_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0207".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0208_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0208".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0209_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0209".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0210_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0210".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0211_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0211".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0212_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0212".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0213_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0213".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0214_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0214".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0215_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0215".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0216_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0216".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0217_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0217".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0218_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0218".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0219_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0219".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0220_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0220".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0221_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0221".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0222_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0222".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0223_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0223".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0224_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0224".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0225_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0225".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0226_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0226".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0227_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0227".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0228_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0228".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0229_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0229".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0230_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0230".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0231_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0231".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0232_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0232".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0233_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0233".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0234_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0234".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0235_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0235".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0236_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0236".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0237_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0237".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0238_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0238".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0239_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0239".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0240_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0240".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0241_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0241".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0242_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0242".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0243_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0243".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0244_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0244".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0245_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0245".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0246_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0246".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0247_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0247".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0248_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0248".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0249_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0249".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0250_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0250".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0251_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0251".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0252_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0252".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0253_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0253".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0254_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0254".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0255_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0255".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0256_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0256".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0257_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0257".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0258_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0258".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0259_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0259".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0260_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0260".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0261_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0261".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0262_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0262".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0263_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0263".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0264_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0264".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0265_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0265".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0266_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0266".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0267_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0267".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0268_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0268".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0269_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0269".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0270_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0270".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0271_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0271".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0272_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0272".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0273_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0273".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0274_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0274".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0275_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0275".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0276_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0276".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0277_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0277".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0278_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0278".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0279_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0279".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0280_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0280".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0281_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0281".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0282_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0282".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0283_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0283".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0284_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0284".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0285_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0285".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0286_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0286".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0287_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0287".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0288_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0288".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0289_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0289".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0290_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0290".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0291_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0291".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0292_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0292".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0293_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0293".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0294_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0294".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0295_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0295".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0296_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0296".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0297_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0297".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0298_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0298".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0299_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0299".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0300_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0300".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0301_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0301".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0302_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0302".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0303_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0303".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0304_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0304".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0305_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0305".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0306_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0306".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0307_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0307".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0308_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0308".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0309_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0309".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0310_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0310".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0311_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0311".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0312_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0312".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0313_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0313".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0314_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0314".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0315_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0315".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0316_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0316".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0317_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0317".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0318_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0318".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0319_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0319".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0320_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0320".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0321_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0321".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0322_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0322".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0323_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0323".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0324_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0324".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0325_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0325".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0326_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0326".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0327_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0327".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0328_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0328".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0329_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0329".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0330_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0330".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0331_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0331".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0332_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0332".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0333_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0333".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0334_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0334".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0335_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0335".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0336_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0336".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0337_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0337".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0338_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0338".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0339_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0339".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0340_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0340".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0341_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0341".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0342_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0342".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0343_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0343".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0344_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0344".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0345_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0345".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0346_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0346".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0347_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0347".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0348_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0348".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0349_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0349".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0350_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0350".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0351_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0351".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0352_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0352".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0353_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0353".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0354_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0354".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0355_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0355".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0356_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0356".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0357_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0357".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0358_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0358".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0359_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0359".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0360_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0360".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0361_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0361".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0362_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0362".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0363_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0363".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0364_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0364".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0365_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0365".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0366_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0366".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0367_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0367".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0368_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0368".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0369_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0369".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0370_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0370".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0371_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0371".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0372_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0372".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0373_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0373".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0374_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0374".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0375_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0375".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0376_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0376".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0377_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0377".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0378_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0378".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0379_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0379".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0380_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0380".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0381_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0381".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0382_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0382".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0383_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0383".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0384_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0384".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0385_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0385".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0386_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0386".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0387_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0387".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0388_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0388".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0389_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0389".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0390_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0390".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0391_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0391".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0392_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0392".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0393_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0393".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0394_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0394".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0395_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0395".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0396_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0396".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0397_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0397".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0398_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0398".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0399_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0399".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0400_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0400".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0401_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0401".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0402_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0402".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0403_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0403".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0404_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0404".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0405_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0405".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0406_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0406".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0407_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0407".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0408_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0408".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0409_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0409".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0410_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0410".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0411_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0411".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0412_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0412".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0413_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0413".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0414_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0414".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0415_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0415".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0416_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0416".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0417_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0417".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0418_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0418".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0419_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0419".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0420_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0420".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0421_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0421".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0422_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0422".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0423_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0423".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0424_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0424".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0425_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0425".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0426_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0426".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0427_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0427".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0428_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0428".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0429_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0429".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0430_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0430".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0431_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0431".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0432_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0432".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0433_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0433".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0434_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0434".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0435_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0435".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0436_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0436".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0437_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0437".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0438_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0438".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0439_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0439".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0440_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0440".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0441_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0441".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0442_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0442".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0443_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0443".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0444_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0444".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0445_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0445".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0446_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0446".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0447_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0447".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0448_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0448".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0449_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0449".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0450_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0450".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0451_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0451".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0452_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0452".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0453_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0453".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0454_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0454".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0455_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0455".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0456_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0456".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0457_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0457".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0458_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0458".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0459_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0459".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0460_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0460".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0461_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0461".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0462_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0462".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0463_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0463".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0464_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0464".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0465_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0465".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0466_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0466".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0467_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0467".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0468_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0468".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0469_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0469".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0470_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0470".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0471_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0471".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0472_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0472".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0473_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0473".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0474_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0474".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0475_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0475".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0476_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0476".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0477_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0477".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0478_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0478".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0479_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0479".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0480_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0480".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0481_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0481".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0482_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0482".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0483_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0483".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0484_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0484".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0485_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0485".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0486_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0486".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0487_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0487".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0488_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0488".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0489_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0489".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0490_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0490".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0491_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0491".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0492_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0492".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0493_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0493".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0494_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0494".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0495_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0495".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0496_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0496".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0497_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0497".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0498_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0498".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0499_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0499".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0500_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0500".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0501_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0501".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0502_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0502".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0503_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0503".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0504_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0504".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0505_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0505".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0506_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0506".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0507_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0507".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0508_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0508".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0509_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0509".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0510_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0510".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0511_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0511".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0512_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0512".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0513_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0513".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0514_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0514".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0515_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0515".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0516_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0516".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0517_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0517".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0518_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0518".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0519_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0519".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0520_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0520".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0521_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0521".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0522_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0522".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0523_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0523".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0524_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0524".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0525_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0525".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0526_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0526".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0527_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0527".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0528_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0528".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0529_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0529".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0530_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0530".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0531_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0531".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0532_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0532".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0533_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0533".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0534_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0534".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0535_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0535".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0536_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0536".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0537_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0537".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0538_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0538".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0539_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0539".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0540_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0540".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0541_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0541".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0542_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0542".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0543_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0543".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0544_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0544".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0545_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0545".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0546_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0546".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0547_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0547".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0548_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0548".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0549_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0549".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0550_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0550".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0551_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0551".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0552_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0552".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0553_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0553".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0554_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0554".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0555_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0555".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0556_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0556".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0557_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0557".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0558_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0558".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0559_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0559".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0560_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0560".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0561_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0561".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0562_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0562".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0563_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0563".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0564_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0564".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0565_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0565".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0566_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0566".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0567_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0567".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0568_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0568".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0569_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0569".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0570_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0570".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0571_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0571".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0572_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0572".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0573_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0573".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0574_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0574".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0575_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0575".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0576_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0576".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0577_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0577".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0578_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0578".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0579_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0579".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0580_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0580".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0581_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0581".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0582_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0582".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0583_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0583".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0584_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0584".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0585_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0585".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0586_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0586".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0587_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0587".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0588_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0588".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0589_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0589".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0590_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0590".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0591_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0591".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0592_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0592".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0593_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0593".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0594_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0594".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0595_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0595".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0596_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0596".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0597_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0597".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0598_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0598".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0599_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0599".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0600_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0600".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0601_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0601".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0602_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0602".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0603_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0603".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0604_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0604".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0605_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0605".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0606_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0606".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0607_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0607".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0608_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0608".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0609_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0609".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0610_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0610".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0611_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0611".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0612_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0612".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0613_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0613".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0614_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0614".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0615_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0615".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0616_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0616".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0617_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0617".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0618_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0618".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0619_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0619".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0620_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0620".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0621_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0621".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0622_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0622".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0623_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0623".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0624_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0624".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0625_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0625".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0626_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0626".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0627_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0627".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0628_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0628".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0629_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0629".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0630_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0630".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0631_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0631".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0632_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0632".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0633_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0633".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0634_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0634".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0635_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0635".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0636_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0636".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0637_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0637".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0638_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0638".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0639_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0639".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0640_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0640".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0641_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0641".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0642_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0642".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0643_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0643".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0644_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0644".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0645_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0645".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0646_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0646".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0647_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0647".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0648_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0648".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0649_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0649".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0650_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0650".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0651_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0651".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0652_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0652".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0653_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0653".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0654_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0654".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0655_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0655".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0656_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0656".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0657_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0657".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0658_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0658".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0659_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0659".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0660_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0660".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0661_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0661".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0662_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0662".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0663_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0663".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0664_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0664".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0665_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0665".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0666_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0666".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0667_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0667".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0668_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0668".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0669_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0669".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0670_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0670".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0671_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0671".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0672_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0672".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0673_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0673".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0674_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0674".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0675_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0675".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0676_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0676".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0677_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0677".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0678_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0678".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0679_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0679".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0680_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0680".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0681_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0681".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0682_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0682".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0683_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0683".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0684_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0684".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0685_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0685".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0686_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0686".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0687_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0687".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0688_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0688".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0689_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0689".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0690_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0690".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0691_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0691".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0692_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0692".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0693_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0693".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0694_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0694".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0695_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0695".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0696_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0696".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0697_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0697".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0698_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0698".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0699_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0699".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0700_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0700".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0701_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0701".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0702_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0702".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0703_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0703".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0704_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0704".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0705_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0705".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0706_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0706".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0707_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0707".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0708_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0708".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0709_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0709".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0710_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0710".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0711_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0711".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0712_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0712".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0713_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0713".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0714_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0714".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0715_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0715".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0716_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0716".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0717_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0717".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0718_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0718".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0719_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0719".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0720_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0720".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0721_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0721".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0722_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0722".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0723_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0723".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0724_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0724".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0725_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0725".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0726_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0726".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0727_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0727".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0728_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0728".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0729_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0729".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0730_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0730".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0731_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0731".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0732_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0732".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0733_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0733".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0734_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0734".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0735_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0735".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0736_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0736".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0737_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0737".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0738_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0738".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0739_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0739".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0740_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0740".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0741_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0741".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0742_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0742".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0743_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0743".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0744_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0744".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0745_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0745".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0746_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0746".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0747_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0747".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0748_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0748".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0749_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0749".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0750_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0750".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0751_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0751".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0752_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0752".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0753_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0753".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0754_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0754".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0755_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0755".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0756_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0756".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0757_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0757".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0758_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0758".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0759_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0759".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0760_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0760".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0761_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0761".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0762_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0762".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0763_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0763".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0764_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0764".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0765_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0765".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0766_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0766".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0767_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0767".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0768_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0768".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0769_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0769".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0770_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0770".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0771_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0771".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0772_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0772".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0773_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0773".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0774_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0774".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0775_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0775".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0776_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0776".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0777_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0777".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0778_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0778".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0779_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0779".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0780_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0780".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0781_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0781".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0782_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0782".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0783_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0783".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0784_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0784".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0785_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0785".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0786_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0786".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0787_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0787".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0788_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0788".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0789_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0789".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0790_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0790".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0791_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0791".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0792_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0792".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0793_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0793".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0794_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0794".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0795_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0795".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0796_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0796".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0797_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0797".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0798_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0798".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0799_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0799".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0800_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0800".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0801_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0801".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0802_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0802".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0803_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0803".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0804_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0804".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0805_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0805".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0806_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0806".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0807_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0807".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0808_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0808".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0809_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0809".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0810_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0810".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0811_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0811".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0812_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0812".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0813_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0813".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0814_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0814".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0815_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0815".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0816_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0816".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0817_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0817".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0818_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0818".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0819_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0819".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0820_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0820".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0821_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0821".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0822_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0822".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0823_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0823".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0824_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0824".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0825_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0825".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0826_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0826".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0827_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0827".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0828_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0828".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0829_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0829".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0830_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0830".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0831_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0831".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0832_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0832".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0833_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0833".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0834_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0834".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0835_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0835".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0836_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0836".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0837_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0837".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0838_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0838".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0839_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0839".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0840_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0840".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0841_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0841".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0842_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0842".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0843_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0843".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0844_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0844".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0845_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0845".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0846_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0846".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0847_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0847".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0848_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0848".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0849_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0849".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0850_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0850".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0851_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0851".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0852_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0852".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0853_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0853".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0854_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0854".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0855_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0855".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0856_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0856".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0857_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0857".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0858_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0858".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0859_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0859".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0860_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0860".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0861_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0861".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0862_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0862".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0863_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0863".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0864_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0864".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0865_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0865".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0866_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0866".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0867_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0867".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0868_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0868".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0869_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0869".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0870_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0870".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0871_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0871".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0872_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0872".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0873_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0873".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0874_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0874".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0875_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0875".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0876_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0876".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0877_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0877".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0878_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0878".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0879_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0879".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0880_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0880".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0881_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0881".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0882_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0882".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0883_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0883".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0884_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0884".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0885_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0885".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0886_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0886".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0887_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0887".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0888_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0888".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0889_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0889".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0890_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0890".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0891_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0891".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0892_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0892".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0893_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0893".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0894_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0894".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0895_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0895".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0896_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0896".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0897_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0897".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0898_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0898".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0899_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0899".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0900_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0900".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0901_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0901".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0902_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0902".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0903_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0903".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0904_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0904".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0905_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0905".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0906_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0906".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0907_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0907".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0908_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0908".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0909_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0909".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0910_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0910".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0911_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0911".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0912_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0912".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0913_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0913".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0914_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0914".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0915_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0915".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0916_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0916".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0917_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0917".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0918_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0918".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0919_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0919".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0920_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0920".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0921_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0921".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0922_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0922".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0923_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0923".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0924_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0924".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0925_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0925".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0926_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0926".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0927_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0927".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0928_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0928".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0929_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0929".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0930_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0930".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0931_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0931".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0932_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0932".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0933_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0933".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0934_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0934".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0935_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0935".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0936_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0936".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0937_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0937".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0938_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0938".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0939_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0939".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0940_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0940".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0941_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0941".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0942_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0942".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0943_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0943".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0944_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0944".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0945_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0945".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0946_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0946".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0947_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0947".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0948_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0948".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0949_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0949".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0950_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0950".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0951_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0951".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0952_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0952".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0953_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0953".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0954_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0954".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0955_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0955".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0956_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0956".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0957_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0957".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0958_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0958".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0959_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0959".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0960_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0960".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0961_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0961".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0962_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0962".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0963_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0963".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0964_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0964".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0965_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0965".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0966_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0966".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0967_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0967".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0968_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0968".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0969_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0969".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0970_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0970".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0971_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0971".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0972_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0972".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0973_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0973".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0974_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0974".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0975_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0975".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0976_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0976".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0977_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0977".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0978_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0978".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0979_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0979".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0980_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0980".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0981_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0981".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0982_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0982".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0983_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0983".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0984_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0984".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0985_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0985".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0986_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0986".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0987_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0987".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0988_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0988".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0989_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0989".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0990_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0990".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0991_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0991".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0992_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0992".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0993_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0993".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0994_gdiplus_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0994".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::GdiPlus], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0995_opengl_gldrawarrays() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0995".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::OpenGl], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0996_gdi_bitblt() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0996".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt"), "vkCmdBlitImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Gdi], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0997_directx_present() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0997".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present"), "vkQueuePresentKHR");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectX], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0998_direct2d_drawimage() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0998".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage"), "vkCmdCopyImage");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::Direct2D], 1);
    a.flush().unwrap();
}
#[test]
fn unified_0999_directwrite_drawtext() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0999".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText"), "vkCmdDraw");
    assert_eq!(a.per_api_counts()[&NativeDrawingApi::DirectWrite], 1);
    a.flush().unwrap();
}
