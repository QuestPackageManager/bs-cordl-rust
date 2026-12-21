use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+FormatUsage")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "FormatUsage")]
    enum FormatUsage: i32 {
        Blend = 5i32,
        GetPixels = 6i32,
        Linear = 1i32,
        LoadStore = 10i32,
        MSAA2x = 11i32,
        MSAA4x = 12i32,
        MSAA8x = 13i32,
        ReadPixels = 9i32,
        Render = 4i32,
        Sample = 0i32,
        SetPixels = 7i32,
        SetPixels32 = 8i32,
        Sparse = 2i32,
        StencilSampling = 16i32,
    }
}
