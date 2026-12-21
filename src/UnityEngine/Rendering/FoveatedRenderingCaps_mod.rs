use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FoveatedRenderingCaps")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FoveatedRenderingCaps")]
    enum FoveatedRenderingCaps: i32 {
        FoveationImage = 1i32,
        ModeChangeOnlyBeforeRenderTargetSet = 4i32,
        NonUniformRaster = 2i32,
        None = 0i32,
    }
}
