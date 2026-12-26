# MCI test suite

These tools read Direct3D 9 command streams recorded with `NV_D3D9_RECORD`.
The game builds and ships without this folder. The suite has its own Cargo
workspace and lock file.

From the repository root, run

```sh
cargo build --locked --release --manifest-path test-suite/Cargo.toml
cargo test --locked --manifest-path test-suite/Cargo.toml
```

Cargo can warn about unused profiles and the unused wgpu-hal patch.
The suite mirrors the game's settings even for crates it does not yet use.

The programs are in `test-suite/target/release` with Cargo's default target
directory. For example, from that directory run

```sh
./record_compare A.d3d9s B.d3d9s
./record_census A.d3d9s 0 100
./merge_census A.d3d9s 0 100
```

The first finds the first command that differs. The others measure repeated
draws across frames and draws that could be merged within a frame. Each pair
of numbers selects a range of Presents, including the first and excluding the last.
