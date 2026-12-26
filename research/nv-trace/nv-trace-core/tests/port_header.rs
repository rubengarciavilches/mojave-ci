//! A header only, with the first two entries of lists/random-callers.txt.
//! No calls or return values are needed to check the port's framing.
use nv_trace_core::format::Trace;

#[test]
fn the_port_header_keeps_the_function_list_in_order() {
    let text = b"source=port\nformat=1\nlist=lists/random-callers.txt\n\
                 fn=0086e650 frame    p   void Main::OnIdle\n\
                 fn=00aa51a0 thiscall pw  void BSRandom seed (no map name)\n";
    let mut bytes = b"NVTRACE1".to_vec();
    bytes.extend_from_slice(&(text.len() as u32).to_le_bytes());
    bytes.extend_from_slice(text);
    let trace = Trace::parse(&bytes).unwrap();
    assert_eq!(trace.header_values("source").collect::<Vec<_>>(), ["port"]);
    assert_eq!(trace.header_values("format").collect::<Vec<_>>(), ["1"]);
    assert_eq!(
        trace.header_values("list").collect::<Vec<_>>(),
        ["lists/random-callers.txt"]
    );
    assert_eq!(
        trace.header_values("fn").collect::<Vec<_>>(),
        [
            "0086e650 frame    p   void Main::OnIdle",
            "00aa51a0 thiscall pw  void BSRandom seed (no map name)",
        ]
    );

    bytes[8] += 1;
    assert!(matches!(Trace::parse(&bytes), Err(e) if e.contains("header runs past")));
    bytes[8] -= 1;
    bytes[7] = b'2';
    assert!(matches!(Trace::parse(&bytes), Err(e) if e.contains("magic")));
}
