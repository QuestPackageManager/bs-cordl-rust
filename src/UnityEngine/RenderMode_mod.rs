use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RenderMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "RenderMode")]
    enum RenderMode: i32 {
        ScreenSpaceCamera = 1i32,
        ScreenSpaceOverlay = 0i32,
        WorldSpace = 2i32,
    }
}
