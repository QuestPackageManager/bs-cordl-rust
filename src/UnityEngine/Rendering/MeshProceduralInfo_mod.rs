use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+MeshProceduralInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "MeshProceduralInfo", feature = "UnityEngine+Rendering+MeshProceduralInfo")]
    struct MeshProceduralInfo {
        fields {
            pub topology: crate::UnityEngine::MeshTopology,
            pub baseVertex: u32,
            pub firstIndex: u32,
            pub indexCount: u32,
        }
    }
}
