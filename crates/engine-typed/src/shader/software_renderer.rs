//! Shaders on Microsoft's software renderer (the fixes row "shaders on the software renderer",
//! `bSoftwareRendererShaders` in Fallout.ini's `[nv-rs Fixes]`, `NV_SOFTWARE_RENDERER_SHADERS`; on
//! in the fixes preset, off in vanilla; #1344).
//!
//! **The original's fault.** The shader manager's set-up from the device (`00b4f710`,
//! [`configure_device`](super::manager::configure_device)) picks its profile from the driver name's
//! prefix, `ati`, `nv` or `ig` (`_strnicmp` of 3, 2 and 2 bytes, after the shader version checks),
//! and only there sets `011f94a6` for a device with more than 0xff pixel shader instructions: the
//! byte without which `BSShaderManager::GetShader` (`00b55560`) never makes shader 0x1d. Any other
//! driver keeps level 2 with that byte clear. On Microsoft's software renderer (`d3d10warp.dll`:
//! the real Direct3D 9 without a graphics card, in virtual machines, on Windows on ARM) the first
//! NPC hair (`FaceGenHairNoHat`, whose shader property hands `PrepareGeometry` a replacement wanting
//! shader 0x1d) then gets no shader, and `BSShaderManager::PrepareObject` (`00b579e0`) reads
//! through the null at `00b57aa9`.
//!
//! **The row.** For that driver alone, and only with more than 0xff pixel shader instructions (where
//! the byte comes out set), the set-up takes the exe's `ig` (Intel) branch: the profile, level and
//! vendor the exe gives an Intel driver. Every other name, a missing name, or 0xff instructions or
//! fewer, goes through as in the exe. The check sits in the typed set-up (the shader family), so a
//! run with that family off (`NV_TYPED=shader:off`) keeps the exe's set-up: nothing is registered
//! over `00b4f710`, which would send the whole shader family, the draw thread's, by address.
//!
//! With the row off the set-up asks one flag, and only for a driver name the exe doesn't know.

use engine_core::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;

/// The software renderer's driver name, as Direct3D 9's adapter identifier reports it.
const WARP_DRIVER: &[u8] = b"d3d10warp.dll";
/// The fewest pixel shader instructions for which the exe's branch sets `011f94a6` (`> 0xff`).
const SHADER_1D_INSTRUCTIONS: i32 = 0x100;

/// Whether any run has the row on: the one check while none has.
static ANY: AtomicBool = AtomicBool::new(false);
/// The runs with the row on (the kernel table's address).
static RUNS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Turns the row on or off for `e`'s run (the host's fixes row; tests).
pub fn set_guard(e: &Engine, on: bool) {
    let id = e.kernel.id();
    let mut runs = RUNS.lock().unwrap_or_else(|p| p.into_inner());
    runs.retain(|r| *r != id);
    if on {
        runs.push(id);
    }
    ANY.store(!runs.is_empty(), Relaxed);
}

/// Whether the row is on for `e`'s run.
pub fn guard_on(e: &Engine) -> bool {
    ANY.load(Relaxed)
        && RUNS
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .contains(&e.kernel.id())
}

/// Whether the set-up takes the `ig` branch for `driver`, a name none of the exe's prefixes matched:
/// the row on, more than 0xff pixel shader instructions, and the name `d3d10warp.dll` (any case,
/// read up to its terminator or the first byte that differs).
pub fn warp_as_intel(e: &Engine, driver: u32, max_ps_instructions: i32) -> bool {
    guard_on(e) && max_ps_instructions >= SHADER_1D_INSTRUCTIONS && is_warp(e, driver)
}

fn is_warp(e: &Engine, driver: u32) -> bool {
    let mut at = driver;
    for &expected in WARP_DRIVER {
        if !e.mem.u8(at).eq_ignore_ascii_case(&expected) {
            return false;
        }
        at = at.wrapping_add(1);
    }
    e.mem.u8(at) == 0
}
