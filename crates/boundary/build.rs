//! A library Python loads leaves Python's own symbols to be found when it is
//! loaded, and on a Mac the linker must be told so. Elsewhere this adds nothing.

fn main() {
    pyo3_build_config::add_extension_module_link_args();
}
