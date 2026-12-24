use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugHandler", feature = "UnityEngine+Rendering+Universal+DebugHandler")]
    class DebugHandler: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        fields {
            pub s_DebugSetupPassData: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler_DebugSetupPassData>,
            pub s_DebugFinalValidationPassData: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler_DebugFinalValidationPassData>,
            pub m_ReplacementMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_HDRDebugViewMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_HDRDebugViewPass: __il::Gc<crate::UnityEngine::Rendering::Universal::HDRDebugViewPass>,
            pub m_DebugScreenColorHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_DebugScreenDepthHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_RuntimeTextures: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineRuntimeTextures>,
            pub m_HasDebugRenderTarget: bool,
            pub m_DebugRenderTargetSupportsStereo: bool,
            pub m_DebugRenderTargetPixelRect: crate::UnityEngine::Vector4,
            pub m_DebugRenderTargetRangeRemap: crate::UnityEngine::Vector4,
            pub m_DebugRenderTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_DebugFontTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_debugDisplayConstant: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_DebugDisplaySettings: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineDebugDisplaySettings>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugHandler+DebugFinalValidationPassData")]
            pub DebugFinalValidationPassData = crate::UnityEngine::Rendering::Universal::DebugHandler_DebugFinalValidationPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugHandler+DebugSetupPassData")]
            pub DebugSetupPassData = crate::UnityEngine::Rendering::Universal::DebugHandler_DebugSetupPassData;
        }
        methods {
            static fn ConfigureColorDescriptorForDebugScreen(descriptor: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, cameraWidth: i32, cameraHeight: i32);
            static fn ConfigureDepthDescriptorForDebugScreen(descriptor: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, cameraWidth: i32, cameraHeight: i32);
            inst fn CreateRendererListsWithDebugRenderState_RenderGraph1(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, drawingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::DrawingSettings>, filteringSettings: __il::ByRefMut<crate::UnityEngine::Rendering::FilteringSettings>, renderStateBlock: __il::ByRefMut<crate::UnityEngine::Rendering::RenderStateBlock>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugRendererLists> = "CreateRendererListsWithDebugRenderState";
            inst fn CreateRendererListsWithDebugRenderState_ScriptableRenderContext0(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cullResults: __il::ByRefMut<crate::UnityEngine::Rendering::CullingResults>, drawingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::DrawingSettings>, filteringSettings: __il::ByRefMut<crate::UnityEngine::Rendering::FilteringSettings>, renderStateBlock: __il::ByRefMut<crate::UnityEngine::Rendering::RenderStateBlock>) -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugRendererLists> = "CreateRendererListsWithDebugRenderState";
            inst fn Dispose();
            inst fn HDRDebugViewIsActive(resolveFinalTarget: bool) -> bool;
            inst fn InitDebugFinalValidationPassData(passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler_DebugFinalValidationPassData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, isFinalPass: bool) -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler_DebugFinalValidationPassData>;
            inst fn InitDebugSetupPassData(passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler_DebugSetupPassData>, isPreviewCamera: bool) -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler_DebugSetupPassData>;
            inst fn IsActiveForCamera(isPreviewCamera: bool) -> bool;
            ctor fn New();
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, srcColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, overlayTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, dstColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn ResetDebugRenderTarget();
            inst fn SetDebugRenderTarget(renderTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, displayRect: crate::UnityEngine::Rect, supportsStereo: bool, dataRangeRemap: crate::UnityEngine::Vector4);
            inst fn SetupShaderProperties(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passIndex: i32);
            inst fn Setup_CommandBuffer__cordl_bool1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, isPreviewCamera: bool) = "Setup";
            static fn Setup_RasterCommandBuffer_DebugHandler_DebugSetupPassData0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, passData: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler_DebugSetupPassData>) = "Setup";
            inst fn Setup_RenderGraph__cordl_bool2(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, isPreviewCamera: bool) = "Setup";
            inst fn TryGetFullscreenDebugMode_ByRefMut0(debugFullScreenMode: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::DebugFullScreenMode>) -> bool = "TryGetFullscreenDebugMode";
            inst fn TryGetFullscreenDebugMode_ByRefMut1(debugFullScreenMode: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::DebugFullScreenMode>, textureHeightPercent: __il::ByRefMut<i32>) -> bool = "TryGetFullscreenDebugMode";
            inst fn TryGetScreenClearColor(color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
            inst fn UpdateShaderGlobalPropertiesForFinalValidationPass_CommandBuffer_UniversalCameraData__cordl_bool1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, isFinalPass: bool) = "UpdateShaderGlobalPropertiesForFinalValidationPass";
            static fn UpdateShaderGlobalPropertiesForFinalValidationPass_RasterCommandBuffer_DebugHandler_DebugFinalValidationPassData0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, data: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugHandler_DebugFinalValidationPassData>) = "UpdateShaderGlobalPropertiesForFinalValidationPass";
            inst fn UpdateShaderGlobalPropertiesForFinalValidationPass_RenderGraph_UniversalCameraData__cordl_bool2(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, isFinalPass: bool) = "UpdateShaderGlobalPropertiesForFinalValidationPass";
            inst fn WriteToDebugScreenTexture(resolveFinalTarget: bool) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
            inst fn get_DebugDisplaySettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineDebugDisplaySettings>;
            inst fn get_DebugScreenColorHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>;
            inst fn get_DebugScreenDepthHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>;
            inst fn get_IsActiveModeUnsupportedForDeferred() -> bool;
            inst fn get_IsDepthPrimingCompatible() -> bool;
            inst fn get_IsLightingActive() -> bool;
            inst fn get_IsPostProcessingAllowed() -> bool;
            inst fn get_IsRenderPassSupported() -> bool;
            inst fn get_IsScreenClearNeeded() -> bool;
            inst fn get_LightingSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting>;
            inst fn get_MaterialSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial>;
            inst fn get_RenderingSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>;
            inst fn get_ReplacementMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_hdrDebugViewPass() -> __il::Gc<crate::UnityEngine::Rendering::Universal::HDRDebugViewPass>;
            inst fn get_stpDebugViewIndex() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugHandler+DebugFinalValidationPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugHandler/DebugFinalValidationPassData", feature = "UnityEngine+Rendering+Universal+DebugHandler+DebugFinalValidationPassData")]
    class DebugHandler_DebugFinalValidationPassData: __il::Il2CppObject {
        fields {
            pub isFinalPass: bool,
            pub resolveFinalTarget: bool,
            pub isActiveForCamera: bool,
            pub hasDebugRenderTarget: bool,
            pub debugRenderTargetHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub debugTexturePropertyId: i32,
            pub debugRenderTargetPixelRect: crate::UnityEngine::Vector4,
            pub debugRenderTargetSupportsStereo: i32,
            pub debugRenderTargetRangeRemap: crate::UnityEngine::Vector4,
            pub debugFontTextureHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub renderingSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugHandler+DebugSetupPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugHandler/DebugSetupPassData", feature = "UnityEngine+Rendering+Universal+DebugHandler+DebugSetupPassData")]
    class DebugHandler_DebugSetupPassData: __il::Il2CppObject {
        fields {
            pub isActiveForCamera: bool,
            pub materialSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial>,
            pub renderingSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>,
            pub lightingSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
