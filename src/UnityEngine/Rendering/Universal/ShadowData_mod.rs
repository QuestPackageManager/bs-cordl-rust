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
            inst fn get_additionalLightShadowsEnabled() -> __il::ByRefMut<bool>;
            inst fn get_additionalLightsShadowmapHeight() -> __il::ByRefMut<i32>;
            inst fn get_additionalLightsShadowmapWidth() -> __il::ByRefMut<i32>;
            inst fn get_bias() -> __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>>;
            inst fn get_isKeywordAdditionalLightShadowsEnabled() -> __il::ByRefMut<bool>;
            inst fn get_isKeywordSoftShadowsEnabled() -> __il::ByRefMut<bool>;
            inst fn get_mainLightRenderTargetHeight() -> __il::ByRefMut<i32>;
            inst fn get_mainLightRenderTargetWidth() -> __il::ByRefMut<i32>;
            inst fn get_mainLightShadowCascadeBorder() -> __il::ByRefMut<f32>;
            inst fn get_mainLightShadowCascadesCount() -> __il::ByRefMut<i32>;
            inst fn get_mainLightShadowCascadesSplit() -> __il::ByRefMut<crate::UnityEngine::Vector3>;
            inst fn get_mainLightShadowResolution() -> __il::ByRefMut<i32>;
            inst fn get_mainLightShadowmapHeight() -> __il::ByRefMut<i32>;
            inst fn get_mainLightShadowmapWidth() -> __il::ByRefMut<i32>;
            inst fn get_mainLightShadowsEnabled() -> __il::ByRefMut<bool>;
            inst fn get_resolution() -> __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>;
            inst fn get_shadowAtlasLayout() -> __il::ByRefMut<crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout>;
            inst fn get_shadowmapDepthBufferBits() -> __il::ByRefMut<i32>;
            inst fn get_supportsAdditionalLightShadows() -> __il::ByRefMut<bool>;
            inst fn get_supportsMainLightShadows() -> __il::ByRefMut<bool>;
            inst fn get_supportsSoftShadows() -> __il::ByRefMut<bool>;
            inst fn get_universalShadowData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>;
            inst fn get_visibleLightsShadowCullingInfos() -> __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::URPLightShadowCullingInfos>>;
        }
    }
}
