use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MaterialGlobalIlluminationFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "MaterialGlobalIlluminationFlags")]
    enum MaterialGlobalIlluminationFlags: i32 {
        AnyEmissive = 3i32,
        BakedEmissive = 2i32,
        EmissiveIsBlack = 4i32,
        None = 0i32,
        RealtimeEmissive = 1i32,
    }
}
