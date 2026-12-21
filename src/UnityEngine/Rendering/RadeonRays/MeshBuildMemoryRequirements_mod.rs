use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+MeshBuildMemoryRequirements")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "MeshBuildMemoryRequirements", feature = "UnityEngine+Rendering+RadeonRays+MeshBuildMemoryRequirements")]
    struct MeshBuildMemoryRequirements {
        fields {
            pub buildScratchSizeInDwords: u64,
            pub bvhSizeInDwords: u64,
            pub bvhLeavesSizeInDwords: u64,
        }
    }
}
