use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+MeshUpdateFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "MeshUpdateFlags")]
    enum MeshUpdateFlags: i32 {
        Default = 0i32,
        DontNotifyMeshUsers = 4i32,
        DontRecalculateBounds = 8i32,
        DontResetBoneBounds = 2i32,
        DontValidateIndices = 1i32,
        DontValidateLodRanges = 16i32,
    }
}
