use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalRendererFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalRendererFeature", feature = "UnityEngine+Rendering+Universal+DecalRendererFeature")]
    class DecalRendererFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, marker = UnityObject {
        fields {
            pub m_Settings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalSettings>,
            pub m_Technique: crate::UnityEngine::Rendering::Universal::DecalTechnique,
            pub m_DBufferSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>,
            pub m_ScreenSpaceSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>,
            pub m_RecreateSystems: bool,
            pub m_DecalPreviewPass: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalPreviewPass>,
            pub m_DecalEntityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>,
            pub m_DecalUpdateCachedSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalUpdateCachedSystem>,
            pub m_DecalUpdateCullingGroupSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalUpdateCullingGroupSystem>,
            pub m_DecalUpdateCulledSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalUpdateCulledSystem>,
            pub m_DecalCreateDrawCallSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCreateDrawCallSystem>,
            pub m_DrawErrorSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawErrorSystem>,
            pub m_CopyDepthPass: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferCopyDepthPass>,
            pub m_DBufferRenderPass: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferRenderPass>,
            pub m_ForwardEmissivePass: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalForwardEmissivePass>,
            pub m_DecalDrawDBufferSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawDBufferSystem>,
            pub m_DecalDrawForwardEmissiveSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawFowardEmissiveSystem>,
            pub m_DBufferClearMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_ScreenSpaceDecalRenderPass: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceRenderPass>,
            pub m_DecalDrawScreenSpaceSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawScreenSpaceSystem>,
            pub m_DecalSkipCulledSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalSkipCulledSystem>,
            pub m_GBufferRenderPass: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalGBufferRenderPass>,
            pub m_DrawGBufferSystem: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawGBufferSystem>,
            pub m_DeferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>,
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn ChangeAdaptivePerformanceDrawDistances();
            virtual(7) fn Create();
            virtual(11) fn Dispose(disposing: bool);
            inst fn GetDBufferSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>;
            inst fn GetScreenSpaceSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>;
            inst fn GetTechnique_ScriptableRenderer1(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>) -> crate::UnityEngine::Rendering::Universal::DecalTechnique = "GetTechnique";
            inst fn GetTechnique_ScriptableRendererData0(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererData>) -> crate::UnityEngine::Rendering::Universal::DecalTechnique = "GetTechnique";
            inst fn GetTechnique__cordl_bool__cordl_bool__cordl_bool2(isDeferred: bool, needsGBufferAccurateNormals: bool, checkForInvalidTechniques: bool) -> crate::UnityEngine::Rendering::Universal::DecalTechnique = "GetTechnique";
            inst fn IsAutomaticDBuffer() -> bool;
            ctor fn New();
            virtual(8) fn OnCameraPreCull(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>);
            inst fn RecreateSystemsIfNeeded(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>) -> bool;
            virtual(10) fn RequireRenderingLayers(isDeferred: bool, needsGBufferAccurateNormals: bool, atEvent: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event>, maskSize: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize>) -> bool;
            virtual(5) fn SetupRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRef<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn _ctor() = ".ctor";
            inst fn get_intermediateRendering() -> bool;
            static fn get_isGLDevice() -> bool;
            inst fn get_requiresDecalLayers() -> bool;
            inst fn get_settings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DecalSettings> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::DecalSettings>>;
            static fn get_sharedDecalEntityManager() -> __il::Gc<crate::UnityEngine::Rendering::Universal::SharedDecalEntityManager>;
        }
    }
}
