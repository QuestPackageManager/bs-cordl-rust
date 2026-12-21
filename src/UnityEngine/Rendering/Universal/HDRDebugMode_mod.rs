use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+HDRDebugMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "HDRDebugMode")]
    enum HDRDebugMode: i32 {
        GamutClip = 2i32,
        GamutView = 1i32,
        None = 0i32,
        ValuesAbovePaperWhite = 3i32,
    }
}
