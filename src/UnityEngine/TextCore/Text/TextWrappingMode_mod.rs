use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextWrappingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextWrappingMode")]
    enum TextWrappingMode: i32 {
        NoWrap = 0i32,
        Normal = 1i32,
        PreserveWhitespace = 2i32,
        PreserveWhitespaceNoWrap = 3i32,
    }
}
