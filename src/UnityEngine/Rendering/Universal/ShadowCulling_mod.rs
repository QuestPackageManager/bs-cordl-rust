use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShadowCulling")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShadowCulling", feature = "UnityEngine+Rendering+Universal+ShadowCulling")]
    class ShadowCulling: __il::Il2CppObject {
        methods {
            static fn ComputeShadowCasterCullingInfos(shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, shadowAtlasLayout: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout>, cullingResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, shadowCullingInfos: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowCastersCullingInfos>, urpVisibleLightsShadowCullingInfos: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::URPLightShadowCullingInfos>>);
            static fn CullShadowCasters(context: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableRenderContext>, shadowData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalShadowData>, shadowAtlasLayout: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>) -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::URPLightShadowCullingInfos>;
            static fn GetCullingProjectionType(_cordl_type: crate::UnityEngine::LightType) -> crate::UnityEngine::Rendering::BatchCullingProjectionType;
        }
    }
}
