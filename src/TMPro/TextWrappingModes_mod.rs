use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TextWrappingModes")]
cordl_type! {
    #[il2cpp("TMPro", "TextWrappingModes")]
    enum TextWrappingModes: i32 {
        NoWrap = 0i32,
        Normal = 1i32,
        PreserveWhitespace = 2i32,
        PreserveWhitespaceNoWrap = 3i32,
    }
}
