use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShadowSliceData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShadowSliceData", feature = "UnityEngine+Rendering+Universal+ShadowSliceData")]
    struct ShadowSliceData {
        fields {
            pub viewMatrix: crate::UnityEngine::Matrix4x4,
            pub projectionMatrix: crate::UnityEngine::Matrix4x4,
            pub shadowTransform: crate::UnityEngine::Matrix4x4,
            pub offsetX: i32,
            pub offsetY: i32,
            pub resolution: i32,
            pub splitData: crate::UnityEngine::Rendering::ShadowSplitData,
        }
        methods {
            inst fn Clear();
        }
    }
}
