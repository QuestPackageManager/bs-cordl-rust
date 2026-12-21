use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HDREncoding")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HDREncoding")]
    enum HDREncoding: i32 {
        Gamma22 = 4i32,
        Linear = 3i32,
        PQ = 2i32,
        sRGB = 0i32,
    }
}
