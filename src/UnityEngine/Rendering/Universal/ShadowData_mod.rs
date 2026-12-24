use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShadowData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShadowData", feature = "UnityEngine+Rendering+Universal+ShadowData")]
    struct ShadowData {
        fields {
            pub frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>,
        }
        methods {
            inst fn _ctor(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>) = ".ctor";
            inst fn get_additionalLightShadowsEnabled() -> bool as __il::ByRefMut<bool>;
            inst fn get_additionalLightsShadowmapHeight() -> i32 as __il::ByRefMut<i32>;
            inst fn get_additionalLightsShadowmapWidth() -> i32 as __il::ByRefMut<i32>;
            inst fn get_bias() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>> as __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>>;
            inst fn get_isKeywordAdditionalLightShadowsEnabled() -> bool as __il::ByRefMut<bool>;
            inst fn get_isKeywordSoftShadowsEnabled() -> bool as __il::ByRefMut<bool>;
            inst fn get_mainLightRenderTargetHeight() -> i32 as __il::ByRefMut<i32>;
            inst fn get_mainLightRenderTargetWidth() -> i32 as __il::ByRefMut<i32>;
            inst fn get_mainLightShadowCascadeBorder() -> f32 as __il::ByRefMut<f32>;
            inst fn get_mainLightShadowCascadesCount() -> i32 as __il::ByRefMut<i32>;
            inst fn get_mainLightShadowCascadesSplit() -> crate::UnityEngine::Vector3 as __il::ByRefMut<crate::UnityEngine::Vector3>;
            inst fn get_mainLightShadowResolution() -> i32 as __il::ByRefMut<i32>;
            inst fn get_mainLightShadowmapHeight() -> i32 as __il::ByRefMut<i32>;
            inst fn get_mainLightShadowmapWidth() -> i32 as __il::ByRefMut<i32>;
            inst fn get_mainLightShadowsEnabled() -> bool as __il::ByRefMut<bool>;
            inst fn get_resolution() -> __il::Gc<crate::System::Collections::Generic::List_1<i32>> as __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>;
            inst fn get_shadowAtlasLayout() -> crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout>;
            inst fn get_shadowmapDepthBufferBits() -> i32 as __il::ByRefMut<i32>;
            inst fn get_supportsAdditionalLightShadows() -> bool as __il::ByRefMut<bool>;
            inst fn get_supportsMainLightShadows() -> bool as __il::ByRefMut<bool>;
            inst fn get_supportsSoftShadows() -> bool as __il::ByRefMut<bool>;
            inst fn get_universalShadowData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>;
            inst fn get_visibleLightsShadowCullingInfos() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::URPLightShadowCullingInfos> as __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::URPLightShadowCullingInfos>>;
        }
    }
}
