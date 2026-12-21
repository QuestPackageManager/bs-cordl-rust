use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LightShadowCasterCullingInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LightShadowCasterCullingInfo", feature = "UnityEngine+Rendering+LightShadowCasterCullingInfo")]
    struct LightShadowCasterCullingInfo {
        fields {
            pub splitRange: crate::UnityEngine::RangeInt,
            pub projectionType: crate::UnityEngine::Rendering::BatchCullingProjectionType,
            pub splitExclusionMask: u16,
        }
    }
}
