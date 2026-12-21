use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LightShadowResolution")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LightShadowResolution")]
    enum LightShadowResolution: i32 {
        FromQualitySettings = -1i32,
        High = 2i32,
        Low = 0i32,
        Medium = 1i32,
        VeryHigh = 3i32,
    }
}
