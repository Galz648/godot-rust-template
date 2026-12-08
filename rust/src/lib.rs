use godot::prelude::*;

struct MyExtension;
mod healthBar;
mod player;
#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}
