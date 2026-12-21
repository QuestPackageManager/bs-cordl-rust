use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicResUpscaleFilter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicResUpscaleFilter")]
    enum DynamicResUpscaleFilter: u8 {
        Bilinear = 0u8,
        CatmullRom = 1u8,
        ContrastAdaptiveSharpen = 3u8,
        EdgeAdaptiveScalingUpres = 4u8,
        Lanczos = 2u8,
        TAAU = 5u8,
    }
}
