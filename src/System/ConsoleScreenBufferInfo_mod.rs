use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ConsoleScreenBufferInfo")]
cordl_type! {
    #[il2cpp("System", "ConsoleScreenBufferInfo", feature = "System+ConsoleScreenBufferInfo")]
    struct ConsoleScreenBufferInfo {
        fields {
            pub Size: crate::System::Coord,
            pub CursorPosition: crate::System::Coord,
            pub Attribute: i16,
            pub Window: crate::System::SmallRect,
            pub MaxWindowSize: crate::System::Coord,
        }
    }
}
