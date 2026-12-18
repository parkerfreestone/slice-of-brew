macro_rules! brew_log {
    ($fmt:literal $(, $args:expr)*) => {
        godot::prelude::godot_print!(concat!("[slice-of-brew] ", $fmt) $(, $args)*)
    };
}

macro_rules! brew_error {
    ($fmt:literal $(, $args:expr)*) => {
        godot::prelude::godot_error!(concat!("[slice-of-brew] ", $fmt) $(, $args)*)
    };
}
