use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CullingSplit")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CullingSplit", feature = "UnityEngine+Rendering+CullingSplit")]
    struct CullingSplit {
        fields {
            pub sphereCenter: crate::UnityEngine::Vector3,
            pub sphereRadius: f32,
            pub cullingPlaneOffset: i32,
            pub cullingPlaneCount: i32,
            pub cascadeBlendCullingFactor: f32,
            pub nearPlane: f32,
            pub cullingMatrix: crate::UnityEngine::Matrix4x4,
        }
    }
}
