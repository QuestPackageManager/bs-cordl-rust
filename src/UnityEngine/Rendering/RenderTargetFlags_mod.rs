use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderTargetFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderTargetFlags")]
    enum RenderTargetFlags: i32 {
        None = 0i32,
        ReadOnlyDepth = 1i32,
        ReadOnlyDepthStencil = 3i32,
        ReadOnlyStencil = 2i32,
    }
}
