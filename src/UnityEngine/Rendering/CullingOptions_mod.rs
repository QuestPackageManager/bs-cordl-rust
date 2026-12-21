use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CullingOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CullingOptions")]
    enum CullingOptions: i32 {
        DisablePerObjectCulling = 32i32,
        ForceEvenIfCameraIsNotActive = 1i32,
        NeedsLighting = 4i32,
        NeedsReflectionProbes = 8i32,
        None = 0i32,
        OcclusionCull = 2i32,
        ShadowCasters = 64i32,
        Stereo = 16i32,
    }
}
