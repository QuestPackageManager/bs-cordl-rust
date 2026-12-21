use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoAspectRatio")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoAspectRatio")]
    enum VideoAspectRatio: i32 {
        FitHorizontally = 2i32,
        FitInside = 3i32,
        FitOutside = 4i32,
        FitVertically = 1i32,
        NoScaling = 0i32,
        Stretch = 5i32,
    }
}
