use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+GraphicsFormatUsage")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "GraphicsFormatUsage")]
    enum GraphicsFormatUsage: i32 {
        Blend = 32i32,
        GetPixels = 64i32,
        Linear = 2i32,
        LoadStore = 1024i32,
        MSAA2x = 2048i32,
        MSAA4x = 4096i32,
        MSAA8x = 8192i32,
        None = 0i32,
        ReadPixels = 512i32,
        Render = 16i32,
        Sample = 1i32,
        SetPixels = 128i32,
        SetPixels32 = 256i32,
        Sparse = 4i32,
        StencilSampling = 65536i32,
    }
}
