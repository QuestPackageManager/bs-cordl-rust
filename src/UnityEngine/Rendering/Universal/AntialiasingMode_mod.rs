use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+AntialiasingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "AntialiasingMode")]
    enum AntialiasingMode: i32 {
        FastApproximateAntialiasing = 1i32,
        None = 0i32,
        SubpixelMorphologicalAntiAliasing = 2i32,
        TemporalAntiAliasing = 3i32,
    }
}
