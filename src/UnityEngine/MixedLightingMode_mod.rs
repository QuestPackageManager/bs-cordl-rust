use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MixedLightingMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "MixedLightingMode")]
    enum MixedLightingMode: i32 {
        IndirectOnly = 0i32,
        Shadowmask = 2i32,
        Subtractive = 1i32,
    }
}
