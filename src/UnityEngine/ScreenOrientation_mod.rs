use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ScreenOrientation")]
cordl_type! {
    #[il2cpp("UnityEngine", "ScreenOrientation")]
    enum ScreenOrientation: i32 {
        Unknown = 0i32,
        Portrait = 1i32,
        PortraitUpsideDown = 2i32,
        Landscape = 3i32,
        LandscapeRight = 4i32,
        AutoRotation = 5i32,
        ;
        LandscapeLeft = Landscape,
    }
}
