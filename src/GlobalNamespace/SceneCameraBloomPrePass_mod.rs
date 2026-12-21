use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SceneCameraBloomPrePass")]
cordl_type! {
    #[il2cpp("", "SceneCameraBloomPrePass", feature = "SceneCameraBloomPrePass")]
    class SceneCameraBloomPrePass: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _bloomPrepassRenderer: __il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO>,
            pub _bloomPrePassEffectContainer: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectContainerSO>,
            pub _bloomPrepassRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
