use godot::prelude::*;

#[macro_use]
mod log;

struct BrewExtension;

#[gdextension]
unsafe impl ExtensionLibrary for BrewExtension {
    fn on_stage_init(stage: InitStage) {
        if stage == InitStage::Scene {
            brew_log!("Game Initialized!");
        }
    }
}
