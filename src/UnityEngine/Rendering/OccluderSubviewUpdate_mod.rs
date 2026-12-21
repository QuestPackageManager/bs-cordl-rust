use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OccluderSubviewUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderSubviewUpdate", feature = "UnityEngine+Rendering+OccluderSubviewUpdate")]
    struct OccluderSubviewUpdate {
        fields {
            pub subviewIndex: i32,
            pub depthSliceIndex: i32,
            pub depthOffset: crate::UnityEngine::Vector2Int,
            pub viewMatrix: crate::UnityEngine::Matrix4x4,
            pub invViewMatrix: crate::UnityEngine::Matrix4x4,
            pub gpuProjMatrix: crate::UnityEngine::Matrix4x4,
            pub viewOffsetWorldSpace: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn _ctor(subviewIndex: i32) = ".ctor";
        }
    }
}
