use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoTimeUpdateMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoTimeUpdateMode")]
    enum VideoTimeUpdateMode: i32 {
        DSPTime = 0i32,
        GameTime = 1i32,
        UnscaledGameTime = 2i32,
    }
}
