#[path = "platform/desktop/audio.rs"]
mod audio;
mod engine;
#[path = "lab/experiments.rs"]
mod experiments;
#[path = "core/graphics.rs"]
mod graphics;
#[path = "core/input.rs"]
mod input;
mod project;
#[path = "core/rendergraph.rs"]
mod rendergraph;
#[path = "core/runtime.rs"]
mod runtime;
#[path = "core/scene.rs"]
mod scene;
mod scripting;
#[path = "lab/ui.rs"]
mod ui;
#[path = "platform/desktop/window.rs"]
mod window;

fn main() {
    if let Err(error) = engine::run() {
        eprintln!("Numeria: {error}");
        std::process::exit(1);
    }
}
