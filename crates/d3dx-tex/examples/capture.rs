use std::io::{Read, Write};
use std::process::{Command, Stdio};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (set, thread) = (a[1].as_str(), a.get(2).is_some());
    let (files, format) = match set {
        "abgr" => (d3dx_tex::synthetic::abgr(), 32u32),
        _ => (d3dx_tex::synthetic::xbgr(), 33),
    };
    let mut c = Command::new("wine");
    c.arg("d3dx-measure.exe").arg("serve").arg("proxy");
    if thread {
        c.arg("thread");
    }
    let mut p = c.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let (mut i, mut o) = (p.stdin.take().unwrap(), p.stdout.take().unwrap());
    let mut send = |kind: u32, d: &[u8]| {
        i.write_all(&kind.to_le_bytes()).unwrap();
        i.write_all(&(d.len() as u32).to_le_bytes()).unwrap();
        i.write_all(d).unwrap();
        i.flush().unwrap();
    };
    let mut word = |o: &mut std::process::ChildStdout| {
        let mut b = [0u8; 4];
        o.read_exact(&mut b).unwrap();
        u32::from_le_bytes(b)
    };
    for device in ["reference", set] {
        let mut caps = d3dx_tex::Caps::default();
        if device == set {
            caps.texture_formats.push(format);
            caps.cube_formats.push(format);
        }
        let mut d = Vec::new();
        for l in [&caps.texture_formats, &caps.cube_formats] {
            d.extend_from_slice(&(l.len() as u32).to_le_bytes());
            l.iter().for_each(|f| d.extend_from_slice(&f.to_le_bytes()));
        }
        send(4, &d);
        assert_eq!(word(&mut o), 0);
        for f in &files {
            send(1 + u32::from(f.cube), &f.data);
            let (hr, levels, faces) = (word(&mut o), word(&mut o), word(&mut o));
            let mut s = Vec::new();
            for _ in 0..levels * faces {
                let (f, w, h, n) = (word(&mut o), word(&mut o), word(&mut o), word(&mut o));
                let mut b = vec![0u8; n as usize];
                o.read_exact(&mut b).unwrap();
                s.push(format!("{f:x},{w},{h},{:016x}", d3dx_tex::synthetic::fnv(&b)));
            }
            println!("{device}\t{}\t{}\t{hr:08x}\t{levels}\t{faces}\t{}", f.name, if f.cube { "cube" } else { "texture" }, s.join(";"));
        }
    }
}
