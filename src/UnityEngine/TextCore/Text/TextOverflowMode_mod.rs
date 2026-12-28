use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextOverflowMode")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextOverflowMode")]
    enum TextOverflowMode: i32 {
        Overflow = 0i32,
        Ellipsis = 1i32,
        Masking = 2i32,
        Truncate = 3i32,
        ScrollRect = 4i32,
        Linked = 6i32,
    }
}
