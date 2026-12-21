use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalShadowData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalShadowData", feature = "UnityEngine+Rendering+Universal+UniversalShadowData")]
    class UniversalShadowData: crate::UnityEngine::Rendering::ContextItem {
        fields {
            pub supportsMainLightShadows: bool,
            pub mainLightShadowsEnabled: bool,
            pub mainLightShadowmapWidth: i32,
            pub mainLightShadowmapHeight: i32,
            pub mainLightShadowCascadesCount: i32,
            pub mainLightShadowCascadesSplit: crate::UnityEngine::Vector3,
            pub mainLightShadowCascadeBorder: f32,
            pub supportsAdditionalLightShadows: bool,
            pub additionalLightShadowsEnabled: bool,
            pub additionalLightsShadowmapWidth: i32,
            pub additionalLightsShadowmapHeight: i32,
            pub supportsSoftShadows: bool,
            pub shadowmapDepthBufferBits: i32,
            pub bias: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub resolution: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub isKeywordAdditionalLightShadowsEnabled: bool,
            pub isKeywordSoftShadowsEnabled: bool,
            pub mainLightShadowResolution: i32,
            pub mainLightRenderTargetWidth: i32,
            pub mainLightRenderTargetHeight: i32,
            pub visibleLightsShadowCullingInfos: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::URPLightShadowCullingInfos>,
            pub shadowAtlasLayout: crate::UnityEngine::Rendering::Universal::AdditionalLightsShadowAtlasLayout,
        }
        methods {
            ctor fn New();
            virtual(4) fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
