use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OnTilePostProcessFeature")]
cordl_type! {
    #[il2cpp("", "OnTilePostProcessFeature", feature = "OnTilePostProcessFeature")]
    class OnTilePostProcessFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, marker = UnityObject {
        fields {
            pub m_PostProcessData: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>,
            pub m_UberPostShader: __il::Gc<crate::UnityEngine::Shader>,
            pub postProcessingEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent,
            pub m_OnTilePostProcessMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_ColorGradingLutPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::ColorGradingLutPass>,
            pub m_OnTilePostProcessPass: __il::Gc<crate::GlobalNamespace::OnTilePostProcessPass>,
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            virtual(11) fn Dispose(disposing: bool);
            inst fn IsRuntimePlatformUntetheredXR() -> bool;
            ctor fn New();
            inst fn TryLoadResources() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
