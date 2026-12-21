use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShadowCastersCullingInfos")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShadowCastersCullingInfos", feature = "UnityEngine+Rendering+ShadowCastersCullingInfos")]
    struct ShadowCastersCullingInfos {
        fields {
            pub splitBuffer: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ShadowSplitData>,
            pub perLightInfos: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::LightShadowCasterCullingInfo>,
        }
    }
}
