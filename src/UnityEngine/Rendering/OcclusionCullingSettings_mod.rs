use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionCullingSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionCullingSettings", feature = "UnityEngine+Rendering+OcclusionCullingSettings")]
    struct OcclusionCullingSettings {
        fields {
            pub viewInstanceID: i32,
            pub occlusionTest: crate::UnityEngine::Rendering::OcclusionTest,
            pub instanceMultiplier: i32,
        }
        methods {
            inst fn _ctor(viewInstanceID: i32, occlusionTest: crate::UnityEngine::Rendering::OcclusionTest) = ".ctor";
        }
    }
}
