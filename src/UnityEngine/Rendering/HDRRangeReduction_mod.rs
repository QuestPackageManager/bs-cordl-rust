use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HDRRangeReduction")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HDRRangeReduction")]
    enum HDRRangeReduction: i32 {
        ACES1000Nits = 3i32,
        ACES2000Nits = 4i32,
        ACES4000Nits = 5i32,
        BT2390 = 2i32,
        None = 0i32,
        Reinhard = 1i32,
    }
}
