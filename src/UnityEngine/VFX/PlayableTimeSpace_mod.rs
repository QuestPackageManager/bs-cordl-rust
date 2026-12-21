use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+PlayableTimeSpace")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "PlayableTimeSpace")]
    enum PlayableTimeSpace: i32 {
        Absolute = 3i32,
        AfterClipStart = 0i32,
        BeforeClipEnd = 1i32,
        Percentage = 2i32,
    }
}
