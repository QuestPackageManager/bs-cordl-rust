use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingCommonConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingCommonConfig")]
    enum OcclusionCullingCommonConfig: i32 {
        DebugPyramidOffset = 4i32,
        MaxOccluderSilhouettePlanes = 6i32,
        MaxOccluderMips = 8i32,
        ;
        MaxSubviewsPerView = MaxOccluderSilhouettePlanes,
    }
}
