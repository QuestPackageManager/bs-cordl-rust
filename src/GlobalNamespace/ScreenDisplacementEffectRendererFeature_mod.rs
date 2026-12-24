use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScreenDisplacementEffectRendererFeature")]
cordl_type! {
    #[il2cpp("", "ScreenDisplacementEffectRendererFeature", feature = "ScreenDisplacementEffectRendererFeature")]
    class ScreenDisplacementEffectRendererFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, fields_at = 0x1c, marker = UnityObject {
        fields {
            pub effectLayerMask: crate::UnityEngine::LayerMask,
            pub _grabPass: __il::Gc<crate::GlobalNamespace::ScreenDisplacementEffectGrabPass>,
            pub _drawPass: __il::Gc<crate::GlobalNamespace::ScreenDisplacementEffectDrawPass>,
            pub _copyDepthPass: __il::Gc<crate::GlobalNamespace::ScreenDisplacementEffectCopyDepthPass>,
        }
        consts {
            kGrabTextureName: &'static str = "_ScreenDisplacementGrabTexture";
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            static fn DestroySafe(obj: __il::Gc<crate::UnityEngine::Object>);
            virtual(11) fn Dispose(disposing: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
