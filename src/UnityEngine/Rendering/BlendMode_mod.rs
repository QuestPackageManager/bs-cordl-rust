use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BlendMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BlendMode")]
    enum BlendMode: i32 {
        Zero = 0i32,
        One = 1i32,
        DstColor = 2i32,
        SrcColor = 3i32,
        OneMinusDstColor = 4i32,
        SrcAlpha = 5i32,
        OneMinusSrcColor = 6i32,
        DstAlpha = 7i32,
        OneMinusDstAlpha = 8i32,
        SrcAlphaSaturate = 9i32,
        OneMinusSrcAlpha = 10i32,
    }
}
