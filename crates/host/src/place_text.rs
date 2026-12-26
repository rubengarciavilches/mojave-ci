/// A grid cell's side in game units.
const CELL_SIZE: f32 = 4096.0;

/// A form as the place names it: its editor id (none: empty) and form id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Named {
    pub editor_id: String,
    pub form_id: u32,
}

/// What `place.txt` says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    /// The player's cell and whether it is an interior; its worldspace (exteriors).
    pub cell: Option<Named>,
    pub interior: bool,
    pub world_space: Option<Named>,
    /// Position (game units) and rotation (radians, x pitch and z heading as the game keeps them).
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub hour: f32,
    pub weather: Option<Named>,
    /// The lighting switches set (name, value) and the renderer's own states.
    pub switches: Vec<(String, String)>,
}

/// The exterior grid cell of a position (as the game's `coc`/`cow` count them).
pub fn grid(position: [f32; 3]) -> (i32, i32) {
    (
        (position[0] / CELL_SIZE).floor() as i32,
        (position[1] / CELL_SIZE).floor() as i32,
    )
}

/// A form's name as plain text: `EDID (0x0001abcd)`, or the id alone.
fn named(n: &Option<Named>) -> String {
    match n {
        None => "none".into(),
        Some(n) if n.editor_id.is_empty() => format!("{:#010x}", n.form_id),
        Some(n) => format!("{} ({:#010x})", n.editor_id, n.form_id),
    }
}

/// `place.txt`'s lines (`\n` ends; the report writes Windows line ends), with the console's own
/// words to stand there again (`cow`/`coc`, `player.setpos`, `player.setangle`, `set gamehour`).
pub fn text(p: &Place) -> String {
    let (gx, gy) = grid(p.position);
    let degrees = p.rotation.map(f32::to_degrees);
    let mut out = String::new();
    if p.interior {
        out += &format!("interior cell: {}\n", named(&p.cell));
    } else {
        out += &format!("worldspace: {}\n", named(&p.world_space));
        out += &format!("cell: {} at grid ({gx}, {gy})\n", named(&p.cell));
    }
    out += &format!(
        "position: {:.0} {:.0} {:.0}\n",
        p.position[0], p.position[1], p.position[2]
    );
    out += &format!(
        "view: pitch {:.1} heading {:.1} (degrees)\n",
        degrees[0], degrees[2]
    );
    out += &format!("game hour: {:.2}\n", p.hour);
    out += &format!("weather: {}\n", named(&p.weather));
    let switches: Vec<String> = p.switches.iter().map(|(k, v)| format!("{k}={v}")).collect();
    out += &format!("lighting: {}\n", switches.join(" "));
    // To stand there again from the console.
    let to = match (&p.interior, &p.cell, &p.world_space) {
        (true, Some(c), _) if !c.editor_id.is_empty() => format!("coc {}", c.editor_id),
        (false, _, Some(w)) if !w.editor_id.is_empty() => format!("cow {} {gx} {gy}", w.editor_id),
        _ => String::new(),
    };
    out += &format!(
        "console: {to}{}player.setpos x {:.0}; player.setpos y {:.0}; player.setpos z {:.0}; \
         player.setangle x {:.1}; player.setangle z {:.1}; set gamehour to {:.2}\n",
        if to.is_empty() { "" } else { "; " },
        p.position[0],
        p.position[1],
        p.position[2],
        degrees[0],
        degrees[2],
        p.hour
    );
    out
}
