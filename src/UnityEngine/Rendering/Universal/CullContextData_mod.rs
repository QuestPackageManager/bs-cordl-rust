use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+CullContextData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "CullContextData", feature = "UnityEngine+Rendering+Universal+CullContextData")]
    class CullContextData: crate::UnityEngine::Rendering::ContextItem {
        fields {
            pub m_RenderContext: crate::System::Nullable_1<crate::UnityEngine::Rendering::ScriptableRenderContext>,
        }
        methods {
            inst fn Cull(parameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>) -> crate::UnityEngine::Rendering::CullingResults;
            inst fn CullShadowCasters(cullingResults: crate::UnityEngine::Rendering::CullingResults, shadowCastersCullingInfos: crate::UnityEngine::Rendering::ShadowCastersCullingInfos);
            ctor fn New();
            virtual(4) fn Reset();
            inst fn SetRenderContext(renderContext: __il::ByRef<crate::UnityEngine::Rendering::ScriptableRenderContext>);
            inst fn _ctor() = ".ctor";
        }
    }
}
