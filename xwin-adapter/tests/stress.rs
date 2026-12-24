use xwin_adapter::{Adapter, CountSink, NativeDrawingApi};

#[test]
fn stress_10_million_bursts() {
    // 10,000,000 iterations: all six APIs, valid + rejected interleaved.
    // Rejected submits must not advance the sequence; accepted ones must be
    // strictly ordered. This is the "break it" test at scale.
    let mut a: Adapter<CountSink> = Adapter::new(CountSink::default());
    let mut expected_seq: u64 = 1;
    for i in 0..10_000_000u64 {
        let api = match i % 6 {
            0 => NativeDrawingApi::Gdi,
            1 => NativeDrawingApi::DirectX,
            2 => NativeDrawingApi::Direct2D,
            3 => NativeDrawingApi::DirectWrite,
            4 => NativeDrawingApi::GdiPlus,
            _ => NativeDrawingApi::OpenGl,
        };
        let op = match api {
            NativeDrawingApi::Gdi => "BitBlt",
            NativeDrawingApi::DirectX => "Present",
            NativeDrawingApi::Direct2D => "DrawImage",
            NativeDrawingApi::DirectWrite => "DrawText",
            NativeDrawingApi::GdiPlus => "DrawImage",
            NativeDrawingApi::OpenGl => "glDrawArrays",
        };
        if i % 7 == 3 {
            // Nasty: nonsense op must be rejected and not consume a sequence.
            assert!(a.submit(api, "Frobnicate", vec![]).is_err());
        } else {
            assert_eq!(a.submit(api, op, vec!["x".to_string()]).unwrap(), expected_seq);
            expected_seq += 1;
        }
    }
    a.flush().unwrap();
    // Sink saw exactly the accepted submits; rejected ones never reached it.
    assert_eq!(a.per_api_counts().values().sum::<u64>(), expected_seq - 1);
    assert_eq!(a.sink_name(), "count");
}
