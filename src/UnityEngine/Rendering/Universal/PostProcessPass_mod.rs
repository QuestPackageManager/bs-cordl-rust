use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass", feature = "UnityEngine+Rendering+Universal+PostProcessPass")]
    class PostProcessPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_Descriptor: crate::UnityEngine::RenderTextureDescriptor,
            pub m_Source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_Destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_Depth: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_InternalLut: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_MotionVectors: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_FullCoCTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_HalfCoCTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_PingTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_PongTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_BloomMipDown: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub m_BloomMipUp: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>,
            pub _BloomMipUp: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub _BloomMipDown: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub m_BlendTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_EdgeColorTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_EdgeStencilTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_TempTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_TempTarget2: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_StreakTmpTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_StreakTmpTexture2: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_ScreenSpaceLensFlareResult: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_UserLut: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_Materials: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessPass_MaterialLibrary>,
            pub m_Data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>,
            pub m_DepthOfField: __il::Gc<crate::UnityEngine::Rendering::Universal::DepthOfField>,
            pub m_MotionBlur: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionBlur>,
            pub m_LensFlareScreenSpace: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceLensFlare>,
            pub m_PaniniProjection: __il::Gc<crate::UnityEngine::Rendering::Universal::PaniniProjection>,
            pub m_Bloom: __il::Gc<crate::UnityEngine::Rendering::Universal::Bloom>,
            pub m_LensDistortion: __il::Gc<crate::UnityEngine::Rendering::Universal::LensDistortion>,
            pub m_ChromaticAberration: __il::Gc<crate::UnityEngine::Rendering::Universal::ChromaticAberration>,
            pub m_Vignette: __il::Gc<crate::UnityEngine::Rendering::Universal::Vignette>,
            pub m_ColorLookup: __il::Gc<crate::UnityEngine::Rendering::Universal::ColorLookup>,
            pub m_ColorAdjustments: __il::Gc<crate::UnityEngine::Rendering::Universal::ColorAdjustments>,
            pub m_Tonemapping: __il::Gc<crate::UnityEngine::Rendering::Universal::Tonemapping>,
            pub m_FilmGrain: __il::Gc<crate::UnityEngine::Rendering::Universal::FilmGrain>,
            pub m_DefaultColorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_DefaultColorFormatIsAlpha: bool,
            pub m_SMAAEdgeFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_GaussianCoCFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_DitheringTextureIndex: i32,
            pub m_MRT2: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>,
            pub m_BokehKernel: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_BokehHash: i32,
            pub m_BokehMaxRadius: f32,
            pub m_BokehRCPAspect: f32,
            pub m_IsFinalPass: bool,
            pub m_HasFinalPass: bool,
            pub m_EnableColorEncodingIfNeeded: bool,
            pub m_UseFastSRGBLinearConversion: bool,
            pub m_SupportScreenSpaceLensFlare: bool,
            pub m_SupportDataDrivenLensFlare: bool,
            pub m_ResolveToScreen: bool,
            pub m_UseSwapBuffer: bool,
            pub m_ScalingSetupTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_UpscaledTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_BlitMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_BloomParamsPrev: crate::UnityEngine::Rendering::Universal::PostProcessPass_BloomMaterialParams,
        }
        consts {
            _TemporalAATargetName: &'static str = "_TemporalAATarget";
            _UpscaledColorTargetName: &'static str = "_UpscaledColorTarget";
            k_BokehDoFPassBlur: i32 = 2i32;
            k_BokehDoFPassComposite: i32 = 4i32;
            k_BokehDoFPassComputeCoc: i32 = 0i32;
            k_BokehDoFPassDownscalePrefilter: i32 = 1i32;
            k_BokehDoFPassPostFilter: i32 = 3i32;
            k_GaussianDoFPassBlurH: i32 = 2i32;
            k_GaussianDoFPassBlurV: i32 = 3i32;
            k_GaussianDoFPassComposite: i32 = 4i32;
            k_GaussianDoFPassComputeCoc: i32 = 0i32;
            k_GaussianDoFPassDownscalePrefilter: i32 = 1i32;
            k_MaxPyramidSize: i32 = 16i32;
            k_RenderFinalPostProcessingTag: &'static str = "Blit Final PostProcessing";
            k_RenderPostProcessingTag: &'static str = "Blit PostProcessing Effects";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+BloomMaterialParams")]
            pub BloomMaterialParams = crate::UnityEngine::Rendering::Universal::PostProcessPass_BloomMaterialParams;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+BloomPassData")]
            pub BloomPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_BloomPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+DoFBokehPassData")]
            pub DoFBokehPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_DoFBokehPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+DoFGaussianPassData")]
            pub DoFGaussianPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_DoFGaussianPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+FinalBlitSettings")]
            pub FinalBlitSettings = crate::UnityEngine::Rendering::Universal::PostProcessPass_FinalBlitSettings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+LensFlarePassData")]
            pub LensFlarePassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_LensFlarePassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+LensFlareScreenSpacePassData")]
            pub LensFlareScreenSpacePassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_LensFlareScreenSpacePassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+MaterialLibrary")]
            pub MaterialLibrary = crate::UnityEngine::Rendering::Universal::PostProcessPass_MaterialLibrary;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+MotionBlurPassData")]
            pub MotionBlurPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_MotionBlurPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+PaniniProjectionPassData")]
            pub PaniniProjectionPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_PaniniProjectionPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+PostFXSetupPassData")]
            pub PostFXSetupPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_PostFXSetupPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+PostProcessingFinalBlitPassData")]
            pub PostProcessingFinalBlitPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_PostProcessingFinalBlitPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+PostProcessingFinalFSRScalePassData")]
            pub PostProcessingFinalFSRScalePassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_PostProcessingFinalFSRScalePassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+PostProcessingFinalSetupPassData")]
            pub PostProcessingFinalSetupPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_PostProcessingFinalSetupPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+SMAAPassData")]
            pub SMAAPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_SMAAPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+SMAASetupPassData")]
            pub SMAASetupPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_SMAASetupPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+ShaderConstants")]
            pub ShaderConstants = crate::UnityEngine::Rendering::Universal::PostProcessPass_ShaderConstants;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+StopNaNsPassData")]
            pub StopNaNsPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_StopNaNsPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+UberPostPassData")]
            pub UberPostPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_UberPostPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+UberSetupBloomPassData")]
            pub UberSetupBloomPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_UberSetupBloomPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPass+UpdateCameraResolutionPassData")]
            pub UpdateCameraResolutionPassData = crate::UnityEngine::Rendering::Universal::PostProcessPass_UpdateCameraResolutionPassData;
        }
        methods {
            inst fn CalcCropExtents(camera: __il::Gc<crate::UnityEngine::Camera>, d: f32) -> crate::UnityEngine::Vector2;
            inst fn CalcViewExtents(camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::Vector2;
            inst fn CanRunOnTile() -> bool;
            inst fn Cleanup();
            inst fn Dispose();
            inst fn DoBokehDepthOfField(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, pixelRect: crate::UnityEngine::Rect, enableAlphaOutput: bool);
            inst fn DoDepthOfField(cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, pixelRect: crate::UnityEngine::Rect);
            inst fn DoGaussianDepthOfField(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, pixelRect: crate::UnityEngine::Rect, enableAlphaOutput: bool);
            inst fn DoLensFlareScreenSpace(camera: __il::Gc<crate::UnityEngine::Camera>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: crate::UnityEngine::Rendering::RenderTargetIdentifier, originalBloomTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, screenSpaceLensFlareBloomMipTexture: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn DoMotionBlur(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, motionVectors: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>);
            inst fn DoPaniniProjection(camera: __il::Gc<crate::UnityEngine::Camera>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            inst fn DoSubpixelMorphologicalAntialiasing(cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>);
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn GetCompatibleDescriptor_0() -> crate::UnityEngine::RenderTextureDescriptor = "GetCompatibleDescriptor";
            static fn GetCompatibleDescriptor_RenderTextureDescriptor_i32_i32_GraphicsFormat_GraphicsFormat2(desc: crate::UnityEngine::RenderTextureDescriptor, width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::RenderTextureDescriptor = "GetCompatibleDescriptor";
            inst fn GetCompatibleDescriptor_i32_i32_GraphicsFormat_GraphicsFormat1(width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::RenderTextureDescriptor = "GetCompatibleDescriptor";
            static fn GetLensFlareLightAttenuation(light: __il::Gc<crate::UnityEngine::Light>, cam: __il::Gc<crate::UnityEngine::Camera>, wo: crate::UnityEngine::Vector3) -> f32;
            static fn GetMaxBokehRadiusInPixels(viewportHeight: f32) -> f32;
            inst fn IsAlphaFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            inst fn IsHDRFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            inst fn LensFlareDataDriven(cameraData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: crate::UnityEngine::Rendering::RenderTargetIdentifier, usePanini: bool, paniniDistance: f32, paniniCropToFit: f32);
            inst fn LensFlareDataDrivenComputeOcclusion_ByRefMut_CommandBuffer_RenderTargetIdentifier__cordl_bool_f32_f32_0(cameraData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: crate::UnityEngine::Rendering::RenderTargetIdentifier, usePanini: bool, paniniDistance: f32, paniniCropToFit: f32) = "LensFlareDataDrivenComputeOcclusion";
            inst fn LensFlareDataDrivenComputeOcclusion_RenderGraph_UniversalResourceData_UniversalCameraData1(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) = "LensFlareDataDrivenComputeOcclusion";
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, postProcessParams: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessParams>);
            virtual(6) fn OnCameraSetup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn PrepareBokehKernel(maxRadius: f32, rcpAspect: f32);
            inst fn Render(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn RenderBloomTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, enableAlphaOutput: bool);
            inst fn RenderDoF(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderDoFBokeh(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, dofMaterial: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>);
            inst fn RenderDoFGaussian(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, dofMaterial: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>);
            inst fn RenderFinalBlit(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, overlayUITexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, postProcessingTarget: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, settings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessPass_FinalBlitSettings>);
            inst fn RenderFinalFSRScale(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, enableAlphaOutput: bool);
            inst fn RenderFinalPass(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            inst fn RenderFinalPassRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, overlayUITexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, postProcessingTarget: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, enableColorEncodingIfNeeded: bool);
            inst fn RenderFinalSetup(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, settings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessPass_FinalBlitSettings>);
            inst fn RenderLensFlareDataDriven(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderLensFlareScreenSpace(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, camera: __il::Gc<crate::UnityEngine::Camera>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, originalBloomTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, screenSpaceLensFlareBloomMipTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, enableXR: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn RenderMotionBlur(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderPaniniProjection(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, camera: __il::Gc<crate::UnityEngine::Camera>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderPostProcessingRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, activeCameraColorTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, lutTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, overlayUITexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, postProcessingTarget: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, hasFinalPass: bool, resolveToDebugScreen: bool, enableColorEndingIfNeeded: bool);
            inst fn RenderSMAA(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, antialiasingQuality: crate::UnityEngine::Rendering::Universal::AntialiasingQuality, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, SMAATarget: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderSTP(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderStopNaN(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraTargetDescriptor: crate::UnityEngine::RenderTextureDescriptor, activeCameraColor: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, stopNaNTarget: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderTemporalAA(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderUberPost(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, postProcessingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalPostProcessingData>, sourceTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, lutTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, overlayUITexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, requireHDROutput: bool, enableAlphaOutput: bool, resolveToDebugScreen: bool, hasFinalPass: bool);
            inst fn RequireHDROutput(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> bool;
            inst fn RequireSRGBConversionBlitToBackBuffer(requireSrgbConversion: bool) -> bool;
            static fn ScaleViewportAndBlit(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, sourceTextureHdl: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, dest: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, material: __il::Gc<crate::UnityEngine::Material>, hasFinalPass: bool);
            inst fn Setup(baseDescriptor: __il::ByRef<crate::UnityEngine::RenderTextureDescriptor>, source: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, resolveToScreen: bool, depth: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, internalLut: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, motionVectors: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, hasFinalPass: bool, enableColorEncoding: bool);
            inst fn SetupBloom(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, uberMaterial: __il::Gc<crate::UnityEngine::Material>, enableAlphaOutput: bool);
            inst fn SetupChromaticAberration(material: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetupColorGrading(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>, material: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetupDithering(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, material: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetupFinalPass(source: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>, useSwapBuffer: bool, enableColorEncoding: bool);
            inst fn SetupGrain(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, material: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetupHDROutput(hdrDisplayInformation: crate::UnityEngine::Rendering::HDROutputUtils_HDRDisplayInformation, hdrDisplayColorGamut: crate::UnityEngine::ColorGamut, material: __il::Gc<crate::UnityEngine::Material>, hdrOperations: crate::UnityEngine::Rendering::HDROutputUtils_Operation, rendersOverlayUI: bool);
            inst fn SetupLensDistortion(material: __il::Gc<crate::UnityEngine::Material>, isSceneView: bool);
            inst fn SetupVignette(material: __il::Gc<crate::UnityEngine::Material>, xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
            inst fn TryGetCachedUserLutTextureHandle(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn UberPostSetupBloomPass(rendergraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, bloomTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, uberMaterial: __il::Gc<crate::UnityEngine::Material>);
            inst fn UpdateCameraResolution(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, newCameraTargetSize: crate::UnityEngine::Vector2Int);
            static fn UpdateMotionBlurMatrices(material: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>, camera: __il::Gc<crate::UnityEngine::Camera>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
            inst fn _Render_g__GetDestination_89_1(arg0: __il::ByRefMut<__il::ValueTypePadding<40>>) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> = "<Render>g__GetDestination|89_1";
            inst fn _Render_g__GetSource_89_0(arg0: __il::ByRefMut<__il::ValueTypePadding<40>>) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> = "<Render>g__GetSource|89_0";
            inst fn _Render_g__Swap_89_2(r: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>>, arg1: __il::ByRefMut<__il::ValueTypePadding<40>>) = "<Render>g__Swap|89_2";
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, postProcessParams: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessParams>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+BloomMaterialParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/BloomMaterialParams", feature = "UnityEngine+Rendering+Universal+PostProcessPass+BloomMaterialParams")]
    struct PostProcessPass_BloomMaterialParams {
        fields {
            pub parameters: crate::UnityEngine::Vector4,
            pub highQualityFiltering: bool,
            pub enableAlphaOutput: bool,
        }
        methods {
            inst fn Equals(other: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessPass_BloomMaterialParams>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+BloomPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/BloomPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+BloomPassData")]
    class PostProcessPass_BloomPassData: __il::Il2CppObject {
        fields {
            pub mipCount: i32,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub upsampleMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub bloomMipUp: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub bloomMipDown: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+DoFBokehPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/DoFBokehPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+DoFBokehPassData")]
    class PostProcessPass_DoFBokehPassData: __il::Il2CppObject {
        fields {
            pub bokehKernel: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub downSample: i32,
            pub uvMargin: f32,
            pub cocParams: crate::UnityEngine::Vector4,
            pub useFastSRGBLinearConversion: bool,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depthTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub materialCoC: __il::Gc<crate::UnityEngine::Material>,
            pub halfCoCTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub fullCoCTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub pingTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub pongTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+DoFGaussianPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/DoFGaussianPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+DoFGaussianPassData")]
    class PostProcessPass_DoFGaussianPassData: __il::Il2CppObject {
        fields {
            pub downsample: i32,
            pub renderingData: crate::UnityEngine::Rendering::Universal::RenderingData,
            pub cocParams: crate::UnityEngine::Vector3,
            pub highQualitySamplingValue: bool,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depthTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub materialCoC: __il::Gc<crate::UnityEngine::Material>,
            pub halfCoCTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub fullCoCTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub pingTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub pongTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub multipleRenderTargets: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>,
            pub destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+FinalBlitSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/FinalBlitSettings", feature = "UnityEngine+Rendering+Universal+PostProcessPass+FinalBlitSettings")]
    struct PostProcessPass_FinalBlitSettings {
        fields {
            pub isFxaaEnabled: bool,
            pub isFsrEnabled: bool,
            pub isTaaSharpeningEnabled: bool,
            pub requireHDROutput: bool,
            pub resolveToDebugScreen: bool,
            pub isAlphaOutputEnabled: bool,
            pub hdrOperations: crate::UnityEngine::Rendering::HDROutputUtils_Operation,
        }
        methods {
            static fn Create() -> crate::UnityEngine::Rendering::Universal::PostProcessPass_FinalBlitSettings;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+LensFlarePassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/LensFlarePassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+LensFlarePassData")]
    class PostProcessPass_LensFlarePassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceDescriptor: crate::UnityEngine::RenderTextureDescriptor,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub viewport: crate::UnityEngine::Rect,
            pub paniniDistance: f32,
            pub paniniCropToFit: f32,
            pub width: f32,
            pub height: f32,
            pub usePanini: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+LensFlareScreenSpacePassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/LensFlareScreenSpacePassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+LensFlareScreenSpacePassData")]
    class PostProcessPass_LensFlareScreenSpacePassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub streakTmpTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub streakTmpTexture2: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub originalBloomTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub screenSpaceLensFlareBloomMipTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub result: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceDescriptor: crate::UnityEngine::RenderTextureDescriptor,
            pub camera: __il::Gc<crate::UnityEngine::Camera>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub lensFlareScreenSpace: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceLensFlare>,
            pub downsample: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+MaterialLibrary")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/MaterialLibrary", feature = "UnityEngine+Rendering+Universal+PostProcessPass+MaterialLibrary")]
    class PostProcessPass_MaterialLibrary: __il::Il2CppObject {
        fields {
            pub stopNaN: __il::Gc<crate::UnityEngine::Material>,
            pub subpixelMorphologicalAntialiasing: __il::Gc<crate::UnityEngine::Material>,
            pub gaussianDepthOfField: __il::Gc<crate::UnityEngine::Material>,
            pub gaussianDepthOfFieldCoC: __il::Gc<crate::UnityEngine::Material>,
            pub bokehDepthOfField: __il::Gc<crate::UnityEngine::Material>,
            pub bokehDepthOfFieldCoC: __il::Gc<crate::UnityEngine::Material>,
            pub cameraMotionBlur: __il::Gc<crate::UnityEngine::Material>,
            pub paniniProjection: __il::Gc<crate::UnityEngine::Material>,
            pub bloom: __il::Gc<crate::UnityEngine::Material>,
            pub bloomUpsample: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub temporalAntialiasing: __il::Gc<crate::UnityEngine::Material>,
            pub scalingSetup: __il::Gc<crate::UnityEngine::Material>,
            pub easu: __il::Gc<crate::UnityEngine::Material>,
            pub uber: __il::Gc<crate::UnityEngine::Material>,
            pub finalPass: __il::Gc<crate::UnityEngine::Material>,
            pub lensFlareDataDriven: __il::Gc<crate::UnityEngine::Material>,
            pub lensFlareScreenSpace: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            inst fn Cleanup();
            inst fn Load(shader: __il::Gc<crate::UnityEngine::Shader>) -> __il::Gc<crate::UnityEngine::Material>;
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>);
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+MotionBlurPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/MotionBlurPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+MotionBlurPassData")]
    class PostProcessPass_MotionBlurPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub motionVectors: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub passIndex: i32,
            pub camera: __il::Gc<crate::UnityEngine::Camera>,
            pub xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
            pub intensity: f32,
            pub clamp: f32,
            pub enableAlphaOutput: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+PaniniProjectionPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/PaniniProjectionPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+PaniniProjectionPassData")]
    class PostProcessPass_PaniniProjectionPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTextureDesc: crate::UnityEngine::RenderTextureDescriptor,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub paniniParams: crate::UnityEngine::Vector4,
            pub isPaniniGeneric: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+PostFXSetupPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/PostFXSetupPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+PostFXSetupPassData")]
    class PostProcessPass_PostFXSetupPassData: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+PostProcessingFinalBlitPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/PostProcessingFinalBlitPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+PostProcessingFinalBlitPassData")]
    class PostProcessPass_PostProcessingFinalBlitPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub settings: crate::UnityEngine::Rendering::Universal::PostProcessPass_FinalBlitSettings,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+PostProcessingFinalFSRScalePassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/PostProcessingFinalFSRScalePassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+PostProcessingFinalFSRScalePassData")]
    class PostProcessPass_PostProcessingFinalFSRScalePassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub enableAlphaOutput: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+PostProcessingFinalSetupPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/PostProcessingFinalSetupPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+PostProcessingFinalSetupPassData")]
    class PostProcessPass_PostProcessingFinalSetupPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+SMAAPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/SMAAPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+SMAAPassData")]
    class PostProcessPass_SMAAPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depthStencilTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub blendTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+SMAASetupPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/SMAASetupPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+SMAASetupPassData")]
    class PostProcessPass_SMAASetupPassData: __il::Il2CppObject {
        fields {
            pub metrics: crate::UnityEngine::Vector4,
            pub areaTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub searchTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub stencilRef: f32,
            pub stencilMask: f32,
            pub antialiasingQuality: crate::UnityEngine::Rendering::Universal::AntialiasingQuality,
            pub material: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+ShaderConstants")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/ShaderConstants", feature = "UnityEngine+Rendering+Universal+PostProcessPass+ShaderConstants")]
    class PostProcessPass_ShaderConstants: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+StopNaNsPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/StopNaNsPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+StopNaNsPassData")]
    class PostProcessPass_StopNaNsPassData: __il::Il2CppObject {
        fields {
            pub stopNaNTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub stopNaN: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+UberPostPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/UberPostPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+UberPostPassData")]
    class PostProcessPass_UberPostPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub lutTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub lutParams: crate::UnityEngine::Vector4,
            pub userLutTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub userLutParams: crate::UnityEngine::Vector4,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub toneMappingMode: crate::UnityEngine::Rendering::Universal::TonemappingMode,
            pub isHdrGrading: bool,
            pub isBackbuffer: bool,
            pub enableAlphaOutput: bool,
            pub hasFinalPass: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+UberSetupBloomPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/UberSetupBloomPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+UberSetupBloomPassData")]
    class PostProcessPass_UberSetupBloomPassData: __il::Il2CppObject {
        fields {
            pub bloomParams: crate::UnityEngine::Vector4,
            pub dirtScaleOffset: crate::UnityEngine::Vector4,
            pub dirtIntensity: f32,
            pub dirtTexture: __il::Gc<crate::UnityEngine::Texture>,
            pub highQualityFilteringValue: bool,
            pub bloomTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub uberMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPass+UpdateCameraResolutionPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPass/UpdateCameraResolutionPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPass+UpdateCameraResolutionPassData")]
    class PostProcessPass_UpdateCameraResolutionPassData: __il::Il2CppObject {
        fields {
            pub newCameraTargetSize: crate::UnityEngine::Vector2Int,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
