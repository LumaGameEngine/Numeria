pub const ENGINE_TITLE: &str = "Numeria Engine — NGE-V1";
#[allow(dead_code)] // Scene serialization remains available to engine clients.
pub const DEFAULT_SCENE: &str = "projects/default/scenes/main.nge";
pub const DEFAULT_SCRIPT: &str = "projects/default/scripts/main.lua";

pub fn ensure_default_project() -> Result<(), String> {
    use std::{fs, path::Path};
    fs::create_dir_all("projects/default/scenes").map_err(|e| e.to_string())?;
    fs::create_dir_all("projects/default/scripts").map_err(|e| e.to_string())?;
    fs::create_dir_all("projects/default/save").map_err(|e| e.to_string())?;
    let script = Path::new(DEFAULT_SCRIPT);
    if !script.exists() {
        fs::write(script, include_str!("../projects/default/scripts/main.lua"))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
