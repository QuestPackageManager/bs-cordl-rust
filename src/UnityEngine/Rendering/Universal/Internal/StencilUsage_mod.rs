use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+StencilUsage")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "StencilUsage")]
    enum StencilUsage: i32 {
        MaterialLit = 32i32,
        MaterialMask = 96i32,
        MaterialSimpleLit = 64i32,
        MaterialUnlit = 0i32,
        StencilLight = 16i32,
        UserMask = 15i32,
    }
}
