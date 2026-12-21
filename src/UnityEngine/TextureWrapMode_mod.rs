use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextureWrapMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextureWrapMode")]
    enum TextureWrapMode: i32 {
        Clamp = 1i32,
        Mirror = 2i32,
        MirrorOnce = 3i32,
        Repeat = 0i32,
    }
}
