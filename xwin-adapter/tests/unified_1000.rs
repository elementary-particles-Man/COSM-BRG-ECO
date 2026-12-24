use xwin_adapter::{Adapter, MemorySink, NativeDrawingApi, to_vulkan_command, MAX_ARGS, MAX_ARG_LEN};

#[test]
fn boundary_0000_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0000".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0001_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0002_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0003_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0004_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0005_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0005".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0006_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0007_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0008_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0009_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0010_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0010".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0011_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0012_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0013_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0014_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0015_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0015".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0016_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0017_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0018_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0019_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0020_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0020".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0021_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0022_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0023_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0024_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0025_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0025".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0026_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0027_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0028_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0029_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0030_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0030".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0031_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0032_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0033_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0034_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0035_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0035".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0036_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0037_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0038_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0039_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0040_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0040".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0041_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0042_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0043_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0044_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0045_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0045".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0046_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0047_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0048_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0049_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0050_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0050".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0051_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0052_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0053_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0054_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0055_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0055".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0056_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0057_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0058_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0059_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0060_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0060".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0061_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0062_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0063_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0064_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0065_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0065".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0066_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0067_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0068_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0069_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0070_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0070".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0071_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0072_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0073_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0074_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0075_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0075".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0076_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0077_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0078_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0079_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0080_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0080".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0081_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0082_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0083_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0084_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0085_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0085".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0086_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0087_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0088_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0089_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0090_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0090".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0091_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0092_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0093_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0094_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0095_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0095".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0096_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0097_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0098_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0099_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0100_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0100".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0101_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0102_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0103_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0104_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0105_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0105".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0106_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0107_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0108_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0109_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0110_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0110".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0111_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0112_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0113_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0114_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0115_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0115".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0116_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0117_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0118_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0119_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0120_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0120".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0121_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0122_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0123_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0124_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0125_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0125".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0126_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0127_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0128_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0129_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0130_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0130".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0131_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0132_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0133_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0134_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0135_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0135".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0136_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0137_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0138_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0139_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0140_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0140".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0141_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0142_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0143_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0144_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0145_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0145".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0146_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0147_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0148_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0149_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0150_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0150".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0151_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0152_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0153_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0154_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0155_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0155".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0156_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0157_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0158_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0159_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0160_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0160".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0161_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0162_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0163_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0164_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0165_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0165".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0166_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0167_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0168_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0169_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0170_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0170".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0171_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0172_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0173_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0174_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0175_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0175".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0176_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0177_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0178_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0179_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0180_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0180".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0181_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0182_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0183_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0184_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0185_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0185".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0186_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0187_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0188_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0189_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0190_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0190".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0191_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0192_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0193_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0194_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0195_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0195".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0196_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0197_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0198_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0199_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0200_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0200".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0201_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0202_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0203_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0204_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0205_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0205".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0206_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0207_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0208_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0209_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0210_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0210".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0211_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0212_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0213_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0214_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0215_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0215".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0216_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0217_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0218_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0219_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0220_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0220".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0221_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0222_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0223_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0224_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0225_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0225".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0226_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0227_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0228_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0229_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0230_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0230".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0231_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0232_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0233_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0234_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0235_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0235".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0236_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0237_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0238_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0239_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0240_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0240".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0241_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0242_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0243_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0244_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0245_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0245".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0246_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0247_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0248_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0249_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0250_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0250".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0251_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0252_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0253_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0254_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0255_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0255".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0256_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0257_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0258_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0259_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0260_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0260".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0261_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0262_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0263_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0264_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0265_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0265".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0266_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0267_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0268_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0269_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0270_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0270".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0271_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0272_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0273_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0274_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0275_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0275".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0276_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0277_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0278_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0279_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0280_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0280".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0281_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0282_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0283_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0284_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0285_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0285".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0286_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0287_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0288_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0289_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0290_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0290".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0291_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0292_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0293_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0294_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0295_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0295".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0296_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0297_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0298_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0299_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0300_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0300".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0301_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0302_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0303_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0304_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0305_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0305".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0306_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0307_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0308_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0309_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0310_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0310".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0311_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0312_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0313_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0314_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0315_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0315".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0316_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0317_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0318_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0319_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0320_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0320".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0321_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0322_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0323_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0324_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0325_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0325".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0326_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0327_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0328_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0329_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0330_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0330".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0331_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0332_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0333_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0334_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0335_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0335".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0336_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0337_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0338_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0339_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0340_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0340".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0341_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0342_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0343_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0344_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0345_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0345".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0346_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0347_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0348_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0349_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0350_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0350".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0351_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0352_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0353_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0354_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0355_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0355".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0356_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0357_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0358_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0359_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0360_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0360".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0361_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0362_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0363_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0364_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0365_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0365".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0366_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0367_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0368_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0369_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0370_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0370".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0371_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0372_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0373_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0374_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0375_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0375".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0376_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0377_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0378_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0379_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0380_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0380".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0381_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0382_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0383_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0384_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0385_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0385".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0386_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0387_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0388_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0389_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0390_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0390".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0391_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0392_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0393_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0394_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0395_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0395".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0396_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0397_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0398_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0399_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0400_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0400".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0401_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0402_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0403_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0404_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0405_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0405".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0406_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0407_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0408_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0409_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0410_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0410".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0411_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0412_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0413_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0414_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0415_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0415".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0416_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0417_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0418_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0419_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0420_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0420".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0421_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0422_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0423_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0424_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0425_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0425".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0426_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0427_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0428_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0429_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0430_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0430".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0431_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0432_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0433_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0434_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0435_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0435".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0436_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0437_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0438_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0439_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0440_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0440".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0441_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0442_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0443_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0444_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0445_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0445".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0446_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0447_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0448_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0449_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0450_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0450".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0451_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0452_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0453_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0454_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0455_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0455".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0456_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0457_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0458_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0459_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0460_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0460".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0461_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0462_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0463_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0464_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0465_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0465".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0466_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0467_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0468_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0469_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0470_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0470".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0471_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0472_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0473_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0474_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0475_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0475".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0476_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0477_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0478_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0479_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0480_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0480".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0481_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0482_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0483_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0484_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0485_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0485".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0486_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0487_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0488_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0489_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0490_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0490".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0491_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0492_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0493_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0494_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0495_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0495".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0496_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0497_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0498_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0499_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0500_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0500".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0501_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0502_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0503_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0504_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0505_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0505".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0506_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0507_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0508_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0509_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0510_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0510".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0511_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0512_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0513_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0514_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0515_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0515".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0516_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0517_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0518_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0519_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0520_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0520".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0521_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0522_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0523_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0524_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0525_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0525".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0526_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0527_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0528_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0529_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0530_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0530".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0531_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0532_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0533_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0534_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0535_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0535".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0536_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0537_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0538_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0539_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0540_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0540".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0541_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0542_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0543_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0544_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0545_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0545".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0546_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0547_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0548_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0549_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0550_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0550".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0551_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0552_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0553_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0554_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0555_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0555".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0556_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0557_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0558_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0559_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0560_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0560".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0561_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0562_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0563_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0564_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0565_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0565".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0566_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0567_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0568_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0569_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0570_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0570".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0571_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0572_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0573_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0574_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0575_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0575".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0576_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0577_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0578_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0579_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0580_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0580".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0581_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0582_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0583_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0584_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0585_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0585".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0586_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0587_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0588_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0589_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0590_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0590".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0591_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0592_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0593_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0594_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0595_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0595".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0596_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0597_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0598_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0599_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0600_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0600".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0601_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0602_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0603_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0604_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0605_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0605".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0606_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0607_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0608_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0609_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0610_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0610".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0611_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0612_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0613_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0614_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0615_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0615".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0616_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0617_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0618_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0619_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0620_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0620".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0621_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0622_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0623_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0624_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0625_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0625".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0626_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0627_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0628_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0629_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0630_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0630".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0631_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0632_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0633_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0634_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0635_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0635".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0636_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0637_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0638_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0639_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0640_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0640".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0641_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0642_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0643_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0644_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0645_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0645".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0646_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0647_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0648_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0649_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0650_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0650".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0651_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0652_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0653_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0654_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0655_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0655".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0656_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0657_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0658_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0659_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0660_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0660".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0661_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0662_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0663_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0664_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0665_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0665".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0666_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0667_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0668_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0669_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0670_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0670".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0671_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0672_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0673_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0674_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0675_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0675".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0676_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0677_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0678_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0679_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0680_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0680".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0681_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0682_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0683_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0684_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0685_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0685".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0686_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0687_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0688_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0689_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0690_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0690".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0691_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0692_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0693_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0694_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0695_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0695".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0696_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0697_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0698_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0699_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0700_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0700".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0701_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0702_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0703_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0704_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0705_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0705".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0706_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0707_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0708_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0709_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0710_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0710".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0711_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0712_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0713_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0714_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0715_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0715".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0716_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0717_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0718_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0719_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0720_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0720".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0721_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0722_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0723_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0724_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0725_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0725".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0726_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0727_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0728_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0729_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0730_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0730".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0731_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0732_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0733_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0734_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0735_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0735".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0736_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0737_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0738_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0739_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0740_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0740".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0741_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0742_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0743_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0744_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0745_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0745".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0746_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0747_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0748_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0749_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0750_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0750".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0751_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0752_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0753_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0754_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0755_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0755".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0756_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0757_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0758_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0759_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0760_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0760".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0761_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0762_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0763_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0764_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0765_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0765".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0766_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0767_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0768_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0769_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0770_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0770".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0771_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0772_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0773_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0774_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0775_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0775".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0776_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0777_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0778_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0779_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0780_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0780".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0781_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0782_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0783_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0784_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0785_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0785".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0786_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0787_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0788_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0789_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0790_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0790".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0791_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0792_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0793_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0794_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0795_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0795".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0796_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0797_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0798_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0799_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0800_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0800".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0801_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0802_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0803_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0804_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0805_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0805".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0806_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0807_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0808_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0809_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0810_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0810".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0811_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0812_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0813_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0814_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0815_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0815".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0816_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0817_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0818_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0819_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0820_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0820".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0821_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0822_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0823_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0824_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0825_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0825".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0826_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0827_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0828_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0829_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0830_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0830".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0831_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0832_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0833_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0834_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0835_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0835".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0836_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0837_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0838_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0839_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0840_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0840".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0841_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0842_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0843_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0844_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0845_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0845".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0846_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0847_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0848_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0849_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0850_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0850".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0851_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0852_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0853_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0854_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0855_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0855".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0856_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0857_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0858_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0859_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0860_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0860".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0861_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0862_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0863_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0864_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0865_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0865".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0866_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0867_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0868_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0869_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0870_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0870".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0871_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0872_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0873_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0874_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0875_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0875".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0876_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0877_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0878_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0879_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0880_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0880".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0881_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0882_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0883_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0884_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0885_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0885".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0886_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0887_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0888_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0889_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0890_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0890".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0891_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0892_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0893_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0894_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0895_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0895".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0896_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0897_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0898_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0899_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0900_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0900".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0901_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0902_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0903_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0904_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0905_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0905".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0906_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0907_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0908_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0909_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0910_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0910".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0911_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0912_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0913_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0914_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0915_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0915".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0916_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0917_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0918_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0919_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0920_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0920".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0921_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0922_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0923_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0924_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0925_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0925".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0926_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0927_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0928_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0929_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0930_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0930".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0931_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0932_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0933_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0934_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0935_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0935".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0936_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0937_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0938_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0939_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0940_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0940".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0941_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0942_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0943_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0944_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0945_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0945".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0946_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0947_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0948_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0949_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0950_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0950".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0951_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0952_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0953_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0954_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0955_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0955".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0956_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0957_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0958_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0959_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0960_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0960".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0961_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0962_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0963_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0964_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0965_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0965".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0966_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0967_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0968_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0969_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
#[test]
fn boundary_0970_gdiplus_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec!["arg-0970".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::GdiPlus, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0971_opengl_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0972_gdi_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "").is_err());
}
#[test]
fn boundary_0973_directx_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", ok).is_ok());
}
#[test]
fn boundary_0974_direct2d_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0975_directwrite_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec!["arg-0975".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectWrite, "DrawText").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0976_gdiplus_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0977_opengl_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::OpenGl, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::OpenGl, "").is_err());
}
#[test]
fn boundary_0978_gdi_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", ok).is_ok());
}
#[test]
fn boundary_0979_directx_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectX, "Present", vec![exact]).is_ok());
}
#[test]
fn boundary_0980_direct2d_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Direct2D, "DrawImage", vec!["arg-0980".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Direct2D, "DrawImage").unwrap(), "vkCmdCopyImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0981_directwrite_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0982_gdiplus_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::GdiPlus, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::GdiPlus, "").is_err());
}
#[test]
fn boundary_0983_opengl_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", ok).is_ok());
}
#[test]
fn boundary_0984_gdi_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::Gdi, "BitBlt", vec![exact]).is_ok());
}
#[test]
fn boundary_0985_directx_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::DirectX, "Present", vec!["arg-0985".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::DirectX, "Present").unwrap(), "vkQueuePresentKHR");
    a.flush().unwrap();
}
#[test]
fn boundary_0986_direct2d_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0987_directwrite_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectWrite, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectWrite, "").is_err());
}
#[test]
fn boundary_0988_gdiplus_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0989_opengl_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec![exact]).is_ok());
}
#[test]
fn boundary_0990_gdi_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::Gdi, "BitBlt", vec!["arg-0990".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::Gdi, "BitBlt").unwrap(), "vkCmdBlitImage");
    a.flush().unwrap();
}
#[test]
fn boundary_0991_directx_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0992_direct2d_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Direct2D, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Direct2D, "").is_err());
}
#[test]
fn boundary_0993_directwrite_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", ok).is_ok());
}
#[test]
fn boundary_0994_gdiplus_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::GdiPlus, "DrawImage", vec![exact]).is_ok());
}
#[test]
fn boundary_0995_opengl_kind0() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let seq = a.submit(NativeDrawingApi::OpenGl, "glDrawArrays", vec!["arg-0995".to_string()]).unwrap();
    assert_eq!(seq, 1);
    assert_eq!(to_vulkan_command(NativeDrawingApi::OpenGl, "glDrawArrays").unwrap(), "vkCmdDraw");
    a.flush().unwrap();
}
#[test]
fn boundary_0996_gdi_kind1() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::Gdi, "NonsenseOp", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::Gdi, "NonsenseOp").is_err());
    assert_eq!(a.per_api_counts().len(), 0);
}
#[test]
fn boundary_0997_directx_kind2() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    assert!(a.submit(NativeDrawingApi::DirectX, "", vec![]).is_err());
    assert!(to_vulkan_command(NativeDrawingApi::DirectX, "").is_err());
}
#[test]
fn boundary_0998_direct2d_kind3() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let args: Vec<String> = (0..=MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", args).is_err());
    let ok: Vec<String> = (0..MAX_ARGS).map(|n| n.to_string()).collect();
    assert!(a.submit(NativeDrawingApi::Direct2D, "DrawImage", ok).is_ok());
}
#[test]
fn boundary_0999_directwrite_kind4() {
    let mut a: Adapter<MemorySink> = Adapter::new(MemorySink::default());
    let long = "x".repeat(MAX_ARG_LEN + 1);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![long]).is_err());
    let exact = "y".repeat(MAX_ARG_LEN);
    assert!(a.submit(NativeDrawingApi::DirectWrite, "DrawText", vec![exact]).is_ok());
}
