use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphPassType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphPassType")]
    enum RenderGraphPassType: i32 {
        Compute = 3i32,
        Legacy = 0i32,
        Raster = 2i32,
        Unsafe = 1i32,
    }
}
