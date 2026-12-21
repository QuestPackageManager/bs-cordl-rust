use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalResourceData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalResourceData", feature = "UnityEngine+Rendering+Universal+UniversalResourceData")]
    class UniversalResourceData: crate::UnityEngine::Rendering::Universal::UniversalResourceDataBase, fields_at = 0x14 {
        fields {
            pub _activeColorID_k__BackingField: crate::UnityEngine::Rendering::Universal::UniversalResourceDataBase_ActiveID,
            pub _activeDepthID_k__BackingField: crate::UnityEngine::Rendering::Universal::UniversalResourceDataBase_ActiveID,
            pub _backBufferColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _backBufferDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _cameraColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _cameraDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _mainShadowsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _additionalShadowsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _gBuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub _cameraOpaqueTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _cameraDepthTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _cameraNormalsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _motionVectorColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _motionVectorDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _internalColorLut: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _debugScreenColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _debugScreenDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _afterPostProcessColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _overlayUITexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _renderingLayersTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _dBuffer: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub _dBufferDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _ssaoTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _irradianceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub _stpDebugView: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            virtual(4) fn Reset();
            inst fn SwitchActiveTexturesToBackbuffer();
            inst fn _ctor() = ".ctor";
            inst fn get_activeColorID() -> crate::UnityEngine::Rendering::Universal::UniversalResourceDataBase_ActiveID;
            inst fn get_activeColorTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_activeDepthID() -> crate::UnityEngine::Rendering::Universal::UniversalResourceDataBase_ActiveID;
            inst fn get_activeDepthTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_additionalShadowsTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_afterPostProcessColor() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_backBufferColor() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_backBufferDepth() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_cameraColor() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_cameraDepth() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_cameraDepthTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_cameraNormalsTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_cameraOpaqueTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_dBuffer() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>;
            inst fn get_dBufferDepth() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_debugScreenColor() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_debugScreenDepth() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_gBuffer() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>;
            inst fn get_internalColorLut() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_irradianceTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_isActiveTargetBackBuffer() -> bool;
            inst fn get_mainShadowsTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_motionVectorColor() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_motionVectorDepth() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_overlayUITexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_renderingLayersTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_ssaoTexture() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn get_stpDebugView() -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn set_activeColorID(value: crate::UnityEngine::Rendering::Universal::UniversalResourceDataBase_ActiveID);
            inst fn set_activeDepthID(value: crate::UnityEngine::Rendering::Universal::UniversalResourceDataBase_ActiveID);
            inst fn set_additionalShadowsTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_afterPostProcessColor(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_backBufferColor(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_backBufferDepth(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_cameraColor(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_cameraDepth(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_cameraDepthTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_cameraNormalsTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_cameraOpaqueTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_dBuffer(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>);
            inst fn set_dBufferDepth(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_debugScreenColor(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_debugScreenDepth(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_gBuffer(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>);
            inst fn set_internalColorLut(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_irradianceTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_mainShadowsTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_motionVectorColor(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_motionVectorDepth(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_overlayUITexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_renderingLayersTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_ssaoTexture(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn set_stpDebugView(value: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
        }
    }
}
