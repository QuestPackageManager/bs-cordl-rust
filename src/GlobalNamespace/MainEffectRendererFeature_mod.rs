use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectRendererFeature")]
cordl_type! {
    #[il2cpp("", "MainEffectRendererFeature", feature = "MainEffectRendererFeature")]
    class MainEffectRendererFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, marker = UnityObject {
        fields {
            pub _loadingIndicatorShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _loadingIndicatorTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _loadingIndicatorDelaySec: f32,
            pub _preRenderPass: __il::Gc<crate::GlobalNamespace::MainEffectPreRenderPass>,
            pub _postRenderPass: __il::Gc<crate::GlobalNamespace::MainEffectPostRenderPass>,
            pub _loadingIndicatorPass: __il::Gc<crate::GlobalNamespace::MainEffectLoadingIndicatorPass>,
            pub _spinnerShownAtTimeSec: f32,
        }
        consts {
            kFadedOutThreshold: f32 = 0.0001f32;
            kMainEffectBloomTextureName: &'static str = "_MainEffectBloomTexture";
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            virtual(11) fn Dispose(disposing: bool);
            inst fn EnqueueLoadingIndicatorPassIfDue(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, controller: __il::Gc<crate::GlobalNamespace::MainEffectController>);
            static fn GetEnabledController(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::GlobalNamespace::MainEffectController>;
            ctor fn New();
            static fn ResolveController(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::GlobalNamespace::MainEffectController>;
            inst fn _ctor() = ".ctor";
        }
    }
}
