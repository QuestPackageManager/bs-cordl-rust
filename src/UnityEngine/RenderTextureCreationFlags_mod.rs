use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RenderTextureCreationFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "RenderTextureCreationFlags")]
    enum RenderTextureCreationFlags: i32 {
        MipMap = 1i32,
        AutoGenerateMips = 2i32,
        SRGB = 4i32,
        EyeTexture = 8i32,
        EnableRandomWrite = 16i32,
        CreatedFromScript = 32i32,
        AllowVerticalFlip = 128i32,
        NoResolvedColorSurface = 256i32,
        DynamicallyScalable = 1024i32,
        BindMS = 2048i32,
        ShadingRate = 16384i32,
        DynamicallyScalableExplicit = 131072i32,
    }
}
