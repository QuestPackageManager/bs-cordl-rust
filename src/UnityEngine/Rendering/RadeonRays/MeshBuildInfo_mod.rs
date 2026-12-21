use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+MeshBuildInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "MeshBuildInfo", feature = "UnityEngine+Rendering+RadeonRays+MeshBuildInfo")]
    struct MeshBuildInfo {
        fields {
            pub vertices: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub verticesStartOffset: i32,
            pub vertexCount: u32,
            pub vertexStride: u32,
            pub baseVertex: i32,
            pub triangleIndices: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub indicesStartOffset: i32,
            pub baseIndex: i32,
            pub indexFormat: crate::UnityEngine::Rendering::RadeonRays::IndexFormat,
            pub triangleCount: u32,
        }
    }
}
