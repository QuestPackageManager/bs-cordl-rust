use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+StencilOp")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "StencilOp")]
    enum StencilOp: i32 {
        DecrementSaturate = 4i32,
        DecrementWrap = 7i32,
        IncrementSaturate = 3i32,
        IncrementWrap = 6i32,
        Invert = 5i32,
        Keep = 0i32,
        Replace = 2i32,
        Zero = 1i32,
    }
}
