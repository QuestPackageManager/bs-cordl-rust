use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieFormat")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieFormat")]
    enum LightCookieFormat: i32 {
        ColorHDR = 4i32,
        ColorHigh = 3i32,
        ColorLow = 2i32,
        GrayscaleHigh = 1i32,
        GrayscaleLow = 0i32,
    }
}
