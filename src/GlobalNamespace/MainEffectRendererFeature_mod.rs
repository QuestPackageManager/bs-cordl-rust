use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectRendererFeature")]
cordl_type! {
    #[il2cpp("", "MainEffectRendererFeature", feature = "MainEffectRendererFeature")]
    class MainEffectRendererFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature {
        fields {
            pub _sceneEffectContainer: __il::Gc<crate::GlobalNamespace::MainEffectContainerSO>,
        }
        methods {
            virtual(7) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(5) fn Create();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
