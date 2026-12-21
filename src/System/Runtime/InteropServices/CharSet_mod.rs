use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+CharSet")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "CharSet")]
    enum CharSet: i32 {
        Ansi = 2i32,
        Auto = 4i32,
        None = 1i32,
        Unicode = 3i32,
    }
}
