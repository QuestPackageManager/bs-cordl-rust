use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+FontEngineUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "FontEngineUtilities", feature = "UnityEngine+TextCore+LowLevel+FontEngineUtilities")]
    struct FontEngineUtilities, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn MaxValue(a: i32, b: i32, c: i32) -> i32;
        }
    }
}
