use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ConsoleModifiers")]
cordl_type! {
    #[il2cpp("System", "ConsoleModifiers")]
    enum ConsoleModifiers: i32 {
        Alt = 1i32,
        Control = 4i32,
        Shift = 2i32,
    }
}
