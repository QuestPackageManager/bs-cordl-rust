use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassRendererFeature")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRendererFeature", feature = "BloomPrePassRendererFeature")]
    class BloomPrePassRendererFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature {
        fields {
            pub _sceneEffectContainer: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectContainerSO>,
            pub _sceneRenderer: __il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO>,
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
        }
        methods {
            virtual(7) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(5) fn Create();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
