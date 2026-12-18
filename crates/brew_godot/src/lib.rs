use godot::prelude::*;

struct BrewExtension;

#[gdextension]
unsafe impl ExtensionLibrary for BrewExtension {}

mod player;
