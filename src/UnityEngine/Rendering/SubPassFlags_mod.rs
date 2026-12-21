use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SubPassFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SubPassFlags")]
    enum SubPassFlags: i32 {
        MultiviewRenderRegionsCompatible = 32i32,
        None = 0i32,
        ReadOnlyDepth = 2i32,
        ReadOnlyDepthStencil = 6i32,
        ReadOnlyStencil = 4i32,
        TileProperties = 16i32,
        UseShadingRateImage = 8i32,
    }
}
