use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextOverflowMode")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextOverflowMode")]
    enum TextOverflowMode: i32 {
        Ellipsis = 1i32,
        Linked = 6i32,
        Masking = 2i32,
        Overflow = 0i32,
        Page = 5i32,
        ScrollRect = 4i32,
        Truncate = 3i32,
    }
}
