use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderer", feature = "UnityEngine+Rendering+Universal+UniversalRenderer")]
    class UniversalRenderer: crate::UnityEngine::Rendering::Universal::ScriptableRenderer {
        fields {
            pub m_DepthPrepass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DepthOnlyPass>,
            pub m_DepthNormalPrepass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DepthNormalOnlyPass>,
            pub m_MotionVectorPass: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionVectorRenderPass>,
            pub m_MainLightShadowCasterPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::MainLightShadowCasterPass>,
            pub m_AdditionalLightsShadowCasterPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::AdditionalLightsShadowCasterPass>,
            pub m_GBufferPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::GBufferPass>,
            pub m_DeferredPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredPass>,
            pub m_RenderOpaqueForwardOnlyPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsPass>,
            pub m_RenderOpaqueForwardPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsPass>,
            pub m_RenderOpaqueForwardWithRenderingLayersPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsWithRenderingLayersPass>,
            pub m_DrawSkyboxPass: __il::Gc<crate::UnityEngine::Rendering::Universal::DrawSkyboxPass>,
            pub m_CopyDepthPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::CopyDepthPass>,
            pub m_CopyColorPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::CopyColorPass>,
            pub m_TransparentSettingsPass: __il::Gc<crate::UnityEngine::Rendering::Universal::TransparentSettingsPass>,
            pub m_RenderTransparentForwardPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DrawObjectsPass>,
            pub m_OnRenderObjectCallbackPass: __il::Gc<crate::UnityEngine::Rendering::Universal::InvokeOnRenderObjectCallbackPass>,
            pub m_FinalBlitPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass>,
            pub m_OffscreenUICoverPrepass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::FinalBlitPass>,
            pub m_CapturePass: __il::Gc<crate::UnityEngine::Rendering::Universal::CapturePass>,
            pub m_XROcclusionMeshPass: __il::Gc<crate::UnityEngine::Rendering::Universal::XROcclusionMeshPass>,
            pub m_XRCopyDepthPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::CopyDepthPass>,
            pub m_XRDepthMotionPass: __il::Gc<crate::UnityEngine::Rendering::Universal::XRDepthMotionPass>,
            pub m_DrawOffscreenUIPass: __il::Gc<crate::UnityEngine::Rendering::Universal::DrawScreenSpaceUIPass>,
            pub m_DrawOverlayUIPass: __il::Gc<crate::UnityEngine::Rendering::Universal::DrawScreenSpaceUIPass>,
            pub m_HistoryRawColorCopyPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::CopyColorPass>,
            pub m_HistoryRawDepthCopyPass: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::CopyDepthPass>,
            pub m_StencilCrossFadeRenderPass: __il::Gc<crate::UnityEngine::Rendering::Universal::StencilCrossFadeRenderPass>,
            pub m_TargetColorHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_TargetDepthHandle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_ForwardLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::ForwardLights>,
            pub m_DeferredLights: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>,
            pub m_RenderingMode: crate::UnityEngine::Rendering::Universal::RenderingMode,
            pub m_DepthPrimingMode: crate::UnityEngine::Rendering::Universal::DepthPrimingMode,
            pub m_CopyDepthMode: crate::UnityEngine::Rendering::Universal::CopyDepthMode,
            pub m_CameraDepthAttachmentFormat: crate::UnityEngine::Rendering::Universal::DepthFormat,
            pub m_CameraDepthTextureFormat: crate::UnityEngine::Rendering::Universal::DepthFormat,
            pub m_DefaultStencilState: crate::UnityEngine::Rendering::StencilState,
            pub m_LightCookieManager: __il::Gc<crate::UnityEngine::Rendering::Universal::LightCookieManager>,
            pub m_IntermediateTextureMode: crate::UnityEngine::Rendering::Universal::IntermediateTextureMode,
            pub m_BlitMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_BlitHDRMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_SamplingMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_BlitOffscreenUICoverMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_StencilDeferredMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_ClusterDeferredMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_CameraMotionVecMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _prepassLayerMask_k__BackingField: crate::UnityEngine::LayerMask,
            pub _opaqueLayerMask_k__BackingField: crate::UnityEngine::LayerMask,
            pub _transparentLayerMask_k__BackingField: crate::UnityEngine::LayerMask,
            pub _shadowTransparentReceive_k__BackingField: bool,
            pub m_DebugBlitMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_RequiresRenderingLayer: bool,
            pub m_RenderingLayersEvent: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_Event,
            pub m_RenderingLayersMaskSize: crate::UnityEngine::Rendering::Universal::RenderingLayerUtils_MaskSize,
            pub m_RenderingLayerProvidesRenderObjectPass: bool,
            pub m_RenderingLayerProvidesByDepthNormalPass: bool,
            pub m_RenderingLayersTextureName: __il::Gc<__il::Il2CppString>,
            pub m_ColorGradingLutPassRenderGraph: __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::ColorGradingLutPass>,
            pub m_PostProcessPassRenderGraph: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph>,
            pub m_IssuedGPUOcclusionUnsupportedMsg: bool,
        }
        consts {
            _CameraColorAfterPostProcessingName: &'static str = "_CameraColorAfterPostProcessing";
            _CameraColorUpscaled: &'static str = "_CameraColorUpscaled";
            _CameraDepthAttachmentName: &'static str = "_CameraDepthAttachment";
            _CameraTargetAttachmentAName: &'static str = "_CameraTargetAttachmentA";
            _CameraTargetAttachmentBName: &'static str = "_CameraTargetAttachmentB";
            _SingleCameraTargetAttachmentName: &'static str = "_CameraTargetAttachment";
            k_AfterFinalBlitPassQueueOffset: i32 = 2i32;
            k_FinalBlitPassQueueOffset: i32 = 1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderer+ClearCameraParams")]
            pub ClearCameraParams = crate::UnityEngine::Rendering::Universal::UniversalRenderer_ClearCameraParams;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderer+ColorCopySchedule")]
            pub ColorCopySchedule = crate::UnityEngine::Rendering::Universal::UniversalRenderer_ColorCopySchedule;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderer+CopyToDebugTexturePassData")]
            pub CopyToDebugTexturePassData = crate::UnityEngine::Rendering::Universal::UniversalRenderer_CopyToDebugTexturePassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderer+DepthCopySchedule")]
            pub DepthCopySchedule = crate::UnityEngine::Rendering::Universal::UniversalRenderer_DepthCopySchedule;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderer+OccluderPass")]
            pub OccluderPass = crate::UnityEngine::Rendering::Universal::UniversalRenderer_OccluderPass;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderer+RenderPassInputSummary")]
            pub RenderPassInputSummary = crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalRenderer+TextureCopySchedules")]
            pub TextureCopySchedules = crate::UnityEngine::Rendering::Universal::UniversalRenderer_TextureCopySchedules;
        }
        methods {
            static fn AllowPartialDepthNormalsPrepass(isDeferred: bool, requiresDepthNormalEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, useDepthPriming: bool) -> bool;
            inst fn BlitEmptyTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, passName: __il::Gc<__il::Il2CppString>);
            inst fn BlitToDebugTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, isSourceTextureColor: bool);
            inst fn CalculateDepthCopySchedule(earliestDepthReadEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, hasFullPrepass: bool) -> crate::UnityEngine::Rendering::Universal::UniversalRenderer_DepthCopySchedule;
            inst fn CalculateTextureCopySchedules(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, renderPassInputs: __il::ByRef<crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary>, isDeferred: bool, requiresDepthPrepass: bool, hasFullPrepass: bool, requireDepthTexture: bool) -> crate::UnityEngine::Rendering::Universal::UniversalRenderer_TextureCopySchedules;
            inst fn CalculateUVRect_f32_f32_0(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, width: f32, height: f32) -> crate::UnityEngine::Rect = "CalculateUVRect";
            inst fn CalculateUVRect_i32_1(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, textureHeightPercent: i32) -> crate::UnityEngine::Rect = "CalculateUVRect";
            static fn CanCopyDepth(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> bool;
            inst fn CleanupRenderGraphResources();
            inst fn CopyDepthToDepthTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>);
            inst fn CorrectForTextureAspectRatio(width: __il::ByRefMut<f32>, height: __il::ByRefMut<f32>, sourceWidth: f32, sourceHeight: f32);
            inst fn CreateAfterPostProcessTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, descriptor: crate::UnityEngine::RenderTextureDescriptor);
            inst fn CreateCameraDepthCopyTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, descriptor: crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc, isDepthTexture: bool, clearColor: crate::UnityEngine::Color);
            inst fn CreateCameraNormalsTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, descriptor: crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc);
            inst fn CreateDebugTexture(descriptor: crate::UnityEngine::RenderTextureDescriptor);
            inst fn CreateIntermediateCameraColorAttachment(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, cameraDescriptor: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, clearColor: bool, clearBackgroundColor: crate::UnityEngine::Color);
            inst fn CreateIntermediateCameraDepthAttachment(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, cameraDescriptor: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, clearDepth: bool, clearBackgroundDepth: crate::UnityEngine::Color, depthTextureIsDepthFormat: bool);
            inst fn CreateMotionVectorTextures(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, descriptor: crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc);
            inst fn CreateOffscreenUITexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, descriptor: crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc);
            inst fn CreateRenderGraphCameraRenderTargets(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, isCameraTargetOffscreenDepth: bool, requireIntermediateAttachments: bool, depthTextureIsDepthFormat: bool);
            static fn CreateRenderGraphTexture_ByRef_Color_FilterMode_TextureWrapMode__cordl_bool1(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, desc: __il::ByRef<crate::UnityEngine::RenderTextureDescriptor>, name: __il::Gc<__il::Il2CppString>, clear: bool, color: crate::UnityEngine::Color, filterMode: crate::UnityEngine::FilterMode, wrapMode: crate::UnityEngine::TextureWrapMode, discardOnLastUse: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateRenderGraphTexture";
            static fn CreateRenderGraphTexture_ByRef_Color_FilterMode_TextureWrapMode__cordl_bool2(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, name: __il::Gc<__il::Il2CppString>, clear: bool, clearColor: crate::UnityEngine::Color, filterMode: crate::UnityEngine::FilterMode, wrapMode: crate::UnityEngine::TextureWrapMode, discardOnLastUse: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateRenderGraphTexture";
            static fn CreateRenderGraphTexture_RenderTextureDescriptor_FilterMode_TextureWrapMode0(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, desc: crate::UnityEngine::RenderTextureDescriptor, name: __il::Gc<__il::Il2CppString>, clear: bool, filterMode: crate::UnityEngine::FilterMode, wrapMode: crate::UnityEngine::TextureWrapMode) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateRenderGraphTexture";
            inst fn CreateRenderingLayersTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, descriptor: crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc);
            inst fn DebugHandlerRequireDepthPass(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> bool;
            inst fn DepthNormalPrepassRender(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, renderPassInputs: crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary, depthTarget: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, batchLayerMask: u32, setGlobalDepth: bool, setGlobalTextures: bool, partialPass: bool);
            virtual(11) fn Dispose(disposing: bool);
            inst fn ExecuteScheduledDepthCopyWithMotion(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, renderMotionVectors: bool);
            virtual(14) fn FinishRendering(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn GetClearCameraParams(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> crate::UnityEngine::Rendering::Universal::UniversalRenderer_ClearCameraParams;
            static fn GetRenderPassInputs(isTemporalAAEnabled: bool, postProcessingEnabled: bool, isSceneViewCamera: bool, renderingLayerProvidesByDepthNormalPass: bool, activeRenderPassQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>>>, motionVectorPass: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionVectorRenderPass>) -> crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary;
            static fn GetTextureDesc(desc: __il::ByRef<crate::UnityEngine::RenderTextureDescriptor>, rgDesc: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>);
            static fn HasActiveRenderFeatures(rendererFeatures: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature>>>) -> bool;
            static fn HasPassesRequiringIntermediateTexture(activeRenderPassQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderPass>>>) -> bool;
            inst fn ImportBackBuffers(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, clearBackgroundColor: crate::UnityEngine::Color, isCameraTargetOffscreenDepth: bool);
            inst fn InstanceOcclusionTest(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, occlusionTest: crate::UnityEngine::Rendering::OcclusionTest);
            static fn IsDepthPrimingEnabledRenderGraph(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, renderPassInputs: __il::ByRef<crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary>, depthPrimingMode: crate::UnityEngine::Rendering::Universal::DepthPrimingMode, requireDepthTexture: bool, requirePrepassForTextures: bool, usesDeferredLighting: bool) -> bool;
            static fn IsGLDevice() -> bool;
            static fn IsGLESDevice() -> bool;
            static fn IsOffscreenDepthTexture_ByRefMut0(cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>) -> bool = "IsOffscreenDepthTexture";
            static fn IsOffscreenDepthTexture_UniversalCameraData1(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> bool = "IsOffscreenDepthTexture";
            static fn IsScalableBufferManagerUsed(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> bool;
            static fn IsWebGL() -> bool;
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRendererData>);
            inst fn OnAfterRendering(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, applyPostProcessing: bool);
            inst fn OnBeforeRendering(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            virtual(15) fn OnBeginRenderGraphFrame();
            virtual(17) fn OnEndRenderGraphFrame();
            virtual(18) fn OnFinishRenderGraphRendering(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn OnMainRendering(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderPassInputs: __il::ByRef<crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary>, requiresPrepass: bool, requireDepthTexture: bool);
            inst fn OnOffscreenDepthTextureRendering(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            virtual(16) fn OnRecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, context: crate::UnityEngine::Rendering::ScriptableRenderContext);
            static fn PlatformRequiresExplicitMsaaResolve() -> bool;
            inst fn RecordCustomPassesWithDepthCopyAndMotion(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, earliestDepthReadEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, currentEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, renderMotionVectors: bool);
            virtual(12) fn ReleaseRenderTargets();
            inst fn RenderMotionVectors(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>);
            inst fn RenderRawColorDepthHistory(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>);
            static fn RequireDepthTexture(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, renderPassInputs: __il::ByRef<crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary>, applyPostProcessing: bool) -> bool;
            inst fn RequirePrepassForTextures(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, renderPassInputs: __il::ByRef<crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary>, requireDepthTexture: bool) -> bool;
            inst fn RequiresIntermediateAttachments(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, renderPassInputs: __il::ByRef<crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary>, requireCopyFromDepth: bool, applyPostProcessing: bool) -> bool;
            static fn RequiresIntermediateColorTexture(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, renderPassInputs: __il::ByRef<crate::UnityEngine::Rendering::Universal::UniversalRenderer_RenderPassInputSummary>, usesDeferredLighting: bool, applyPostProcessing: bool) -> bool;
            inst fn SetRenderingLayersGlobalTextures(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            virtual(5) fn Setup(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn SetupAfterPostRenderGraphFinalPassDebug(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            virtual(13) fn SetupCullingParameters(cullingParameters: __il::ByRefMut<crate::UnityEngine::Rendering::ScriptableCullingParameters>, cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>);
            virtual(6) fn SetupLights(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn SetupRenderGraphFinalPassDebug(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn SetupRenderGraphLights(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, renderingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderingData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn SetupRenderingLayers(msaaSamples: i32);
            inst fn SetupTargetHandles(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            static fn SetupVFXCameraBuffer(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            virtual(7) fn SupportedCameraStackingTypes() -> i32;
            virtual(10) fn SupportsCameraNormals() -> bool;
            virtual(9) fn SupportsCameraOpaque() -> bool;
            virtual(8) fn SupportsMotionVectors() -> bool;
            inst fn UpdateCameraHistory(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>);
            inst fn UpdateInstanceOccluders(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, depthTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRendererData>) = ".ctor";
            inst fn get_accurateGbufferNormals() -> bool;
            inst fn get_cameraDepthAttachmentFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn get_cameraDepthTextureFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn get_currentRenderGraphCameraColorHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_deferredLights() -> __il::Gc<crate::UnityEngine::Rendering::Universal::Internal::DeferredLights>;
            inst fn get_deferredModeUnsupported() -> bool;
            inst fn get_depthPrimingMode() -> crate::UnityEngine::Rendering::Universal::DepthPrimingMode;
            inst fn get_isPostProcessPassRenderGraphActive() -> bool;
            inst fn get_needTransparencyPass() -> bool;
            inst fn get_nextRenderGraphCameraColorHandle() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_opaqueLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_prepassLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_renderingModeActual() -> crate::UnityEngine::Rendering::Universal::RenderingMode;
            inst fn get_renderingModeRequested() -> crate::UnityEngine::Rendering::Universal::RenderingMode;
            inst fn get_shadowTransparentReceive() -> bool;
            virtual(22) fn get_supportsGPUOcclusion() -> bool;
            virtual(21) fn get_supportsNativeRenderPassRendergraphCompiler() -> bool;
            inst fn get_transparentLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_usesClusterLightLoop() -> bool;
            inst fn get_usesDeferredLighting() -> bool;
            inst fn set_depthPrimingMode(value: crate::UnityEngine::Rendering::Universal::DepthPrimingMode);
            inst fn set_opaqueLayerMask(value: crate::UnityEngine::LayerMask);
            inst fn set_prepassLayerMask(value: crate::UnityEngine::LayerMask);
            inst fn set_shadowTransparentReceive(value: bool);
            inst fn set_transparentLayerMask(value: crate::UnityEngine::LayerMask);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderer+ClearCameraParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderer/ClearCameraParams", feature = "UnityEngine+Rendering+Universal+UniversalRenderer+ClearCameraParams")]
    struct UniversalRenderer_ClearCameraParams {
        fields {
            pub mustClearColor: bool,
            pub mustClearDepth: bool,
            pub clearValue: crate::UnityEngine::Color,
        }
        methods {
            inst fn _ctor(clearColor: bool, clearDepth: bool, clearVal: crate::UnityEngine::Color) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderer+ColorCopySchedule")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderer/ColorCopySchedule")]
    enum UniversalRenderer_ColorCopySchedule: i32 {
        AfterSkybox = 0i32,
        None = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderer+CopyToDebugTexturePassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderer/CopyToDebugTexturePassData", feature = "UnityEngine+Rendering+Universal+UniversalRenderer+CopyToDebugTexturePassData")]
    class UniversalRenderer_CopyToDebugTexturePassData: __il::Il2CppObject {
        fields {
            pub src: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub dest: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderer+DepthCopySchedule")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderer/DepthCopySchedule")]
    enum UniversalRenderer_DepthCopySchedule: i32 {
        AfterGBuffer = 2i32,
        AfterOpaques = 3i32,
        AfterPrepass = 1i32,
        AfterSkybox = 4i32,
        AfterTransparents = 5i32,
        DuringPrepass = 0i32,
        None = 6i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderer+OccluderPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderer/OccluderPass")]
    enum UniversalRenderer_OccluderPass: i32 {
        DepthPrepass = 1i32,
        ForwardOpaque = 2i32,
        GBuffer = 3i32,
        None = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderer+RenderPassInputSummary"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderer/RenderPassInputSummary", feature = "UnityEngine+Rendering+Universal+UniversalRenderer+RenderPassInputSummary")]
    struct UniversalRenderer_RenderPassInputSummary {
        fields {
            pub requiresDepthTexture: bool,
            pub requiresDepthPrepass: bool,
            pub requiresNormalsTexture: bool,
            pub requiresColorTexture: bool,
            pub requiresMotionVectors: bool,
            pub requiresDepthNormalAtEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent,
            pub requiresDepthTextureEarliestEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderer+TextureCopySchedules"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderer/TextureCopySchedules", feature = "UnityEngine+Rendering+Universal+UniversalRenderer+TextureCopySchedules")]
    struct UniversalRenderer_TextureCopySchedules {
        fields {
            pub depth: crate::UnityEngine::Rendering::Universal::UniversalRenderer_DepthCopySchedule,
            pub color: crate::UnityEngine::Rendering::Universal::UniversalRenderer_ColorCopySchedule,
        }
    }
}
