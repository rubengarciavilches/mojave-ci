//! The fixes row "shaders on the software renderer": its switch, which the typed shader set-up
//! reads (`engine_typed::shader::software_renderer`).

use engine_core::Engine;
use engine_typed::shader::software_renderer::ROW;

/// Turns the row on for `e`'s run.
pub fn install(e: &mut Engine) {
    let _ = (e, &ROW);
}
