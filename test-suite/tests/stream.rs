//! Record two frames without a window or a graphics driver.
use d3d9_stream::{Backend, Cmd, Data, Reply, Stream};
use std::fs::{self, File};
use std::path::Path;
use std::process::Command;

struct Discard;

impl Backend for Discard {
    fn execute(&mut self, _: Cmd<Data<'_>>) -> Reply {
        Reply::None
    }
}

fn record(path: &Path, count: u32) {
    let mut stream = Stream::direct(Box::new(Discard));
    stream
        .record_to(Box::new(File::create(path).unwrap()))
        .unwrap();
    for frame in 1..=2 {
        stream.submit(Cmd::DrawPrimitive {
            device: 0x2000_0010,
            kind: 4,
            start: 0,
            count,
        });
        stream.submit(Cmd::Present {
            device: 0x2000_0010,
            source: None,
            dest: None,
            window: 0,
            dirty: false,
            model: 0,
            frame,
        });
    }
    stream.finish_recording();
}

#[test]
fn the_tools_read_a_recording_and_find_a_changed_draw() {
    let dir = std::env::temp_dir().join(format!("mci-stream-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let a = dir.join("a");
    let b = dir.join("b");
    record(&a, 2);
    record(&b, 3);

    for tool in [
        env!("CARGO_BIN_EXE_merge_census"),
        env!("CARGO_BIN_EXE_record_census"),
    ] {
        let out = Command::new(tool)
            .arg(&a)
            .args(["0", "2"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("window 0..2: 2 frames"));
    }
    let compare = |other: &Path| {
        Command::new(env!("CARGO_BIN_EXE_record_compare"))
            .arg(&a)
            .arg(other)
            .output()
            .unwrap()
    };
    assert!(compare(&a).status.success());
    let changed = compare(&b);
    assert_eq!(changed.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&changed.stdout).contains("command 0 differs"));
    File::options()
        .write(true)
        .open(&b)
        .unwrap()
        .set_len(1)
        .unwrap();
    assert_eq!(compare(&b).status.code(), Some(2));
    fs::remove_dir_all(dir).unwrap();
}
