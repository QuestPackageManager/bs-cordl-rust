use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShadowCastingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShadowCastingMode")]
    enum ShadowCastingMode: i32 {
        Off = 0i32,
        On = 1i32,
        ShadowsOnly = 3i32,
        TwoSided = 2i32,
    }
}
