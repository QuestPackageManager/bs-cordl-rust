use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderStateMask")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderStateMask")]
    enum RenderStateMask: i32 {
        Blend = 1i32,
        Depth = 4i32,
        Everything = 15i32,
        Nothing = 0i32,
        Raster = 2i32,
        Stencil = 8i32,
    }
}
