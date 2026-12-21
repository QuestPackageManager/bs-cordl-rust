use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DepthBits")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DepthBits")]
    enum DepthBits: i32 {
        Depth16 = 16i32,
        Depth24 = 24i32,
        Depth32 = 32i32,
        Depth8 = 8i32,
        None = 0i32,
    }
}
