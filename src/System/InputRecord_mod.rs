use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+InputRecord")]
cordl_type! {
    #[il2cpp("System", "InputRecord", feature = "System+InputRecord")]
    struct InputRecord {
        fields {
            pub EventType: i16,
            pub KeyDown: bool,
            pub RepeatCount: i16,
            pub VirtualKeyCode: i16,
            pub VirtualScanCode: i16,
            pub Character: __il::Il2CppChar,
            pub ControlKeyState: i32,
            pub pad1: i32,
            pub pad2: bool,
        }
    }
}
