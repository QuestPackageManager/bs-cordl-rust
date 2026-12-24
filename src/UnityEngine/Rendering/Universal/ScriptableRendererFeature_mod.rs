use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRendererFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRendererFeature", feature = "UnityEngine+Rendering+Universal+ScriptableRendererFeature")]
    class ScriptableRendererFeature: crate::UnityEngine::ScriptableObject, contract = ScriptableRendererFeature_Methods, marker = UnityObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Active: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScriptableRendererFeature+IntermediateTextureUsage")]
            pub IntermediateTextureUsage = crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature_IntermediateTextureUsage;
        }
        methods {
            abstract(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            abstract(7) fn Create();
            inst fn Dispose_0() = "Dispose";
            virtual(11) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            virtual(8) fn OnCameraPreCull(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>);
            inst fn OnEnable();
            inst fn OnValidate();
            virtual(10) fn RequireRenderingLayers(isDeferred: bool, needsGBufferAccurateNormals: bool, atEvent: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event>, maskSize: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize>) -> bool;
            inst fn SetActive(active: bool);
            virtual(5) fn SetupRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRef<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn _ctor() = ".ctor";
            inst fn get_isActive() -> bool;
            virtual(6) fn get_useIntermediateTextures() -> crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature_IntermediateTextureUsage;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScriptableRendererFeature+IntermediateTextureUsage"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScriptableRendererFeature/IntermediateTextureUsage")]
    enum ScriptableRendererFeature_IntermediateTextureUsage: i32 {
        NotRequired = 2i32,
        Required = 1i32,
        Unknown = 0i32,
    }
}
