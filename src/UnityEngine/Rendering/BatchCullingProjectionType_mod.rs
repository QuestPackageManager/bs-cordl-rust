use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchCullingProjectionType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchCullingProjectionType")]
    enum BatchCullingProjectionType: i32 {
        Orthographic = 2i32,
        Perspective = 1i32,
        Unknown = 0i32,
    }
}
