use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph")]
    class PostProcessPassRenderGraph: __il::Il2CppObject {
        fields {
            pub m_Materials: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessMaterialLibrary>,
            pub m_DepthOfField: __il::Gc<crate::UnityEngine::Rendering::Universal::DepthOfField>,
            pub m_MotionBlur: __il::Gc<crate::UnityEngine::Rendering::Universal::MotionBlur>,
            pub m_PaniniProjection: __il::Gc<crate::UnityEngine::Rendering::Universal::PaniniProjection>,
            pub m_Bloom: __il::Gc<crate::UnityEngine::Rendering::Universal::Bloom>,
            pub m_LensFlareScreenSpace: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceLensFlare>,
            pub m_LensDistortion: __il::Gc<crate::UnityEngine::Rendering::Universal::LensDistortion>,
            pub m_ChromaticAberration: __il::Gc<crate::UnityEngine::Rendering::Universal::ChromaticAberration>,
            pub m_Vignette: __il::Gc<crate::UnityEngine::Rendering::Universal::Vignette>,
            pub m_ColorLookup: __il::Gc<crate::UnityEngine::Rendering::Universal::ColorLookup>,
            pub m_ColorAdjustments: __il::Gc<crate::UnityEngine::Rendering::Universal::ColorAdjustments>,
            pub m_Tonemapping: __il::Gc<crate::UnityEngine::Rendering::Universal::Tonemapping>,
            pub m_FilmGrain: __il::Gc<crate::UnityEngine::Rendering::Universal::FilmGrain>,
            pub m_BloomMipDownName: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_BloomMipUpName: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _BloomMipUp: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub _BloomMipDown: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub m_UserLut: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_InternalLut: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub m_SMAAEdgeFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_BloomColorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_BloomParamsPrev: crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_BloomMaterialParams,
            pub m_GaussianCoCFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_GaussianDoFColorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_BokehKernel: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_BokehHash: i32,
            pub m_BokehMaxRadius: f32,
            pub m_BokehRCPAspect: f32,
            pub m_LensFlareScreenSpaceColorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub m_DitheringTextureIndex: i32,
            pub m_HasFinalPass: bool,
            pub m_EnableColorEncodingIfNeeded: bool,
            pub m_UseFastSRGBLinearConversion: bool,
            pub m_SupportScreenSpaceLensFlare: bool,
            pub m_SupportDataDrivenLensFlare: bool,
        }
        consts {
            _TemporalAATargetName: &'static str = "_TemporalAATarget";
            _UpscaledColorTargetName: &'static str = "_CameraColorUpscaledSTP";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+BloomMaterialParams")]
            pub BloomMaterialParams = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_BloomMaterialParams;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+BloomPassData")]
            pub BloomPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_BloomPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+Constants")]
            pub Constants = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_Constants;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+DoFBokehPassData")]
            pub DoFBokehPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_DoFBokehPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+DoFGaussianPassData")]
            pub DoFGaussianPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_DoFGaussianPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+FinalBlitSettings")]
            pub FinalBlitSettings = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_FinalBlitSettings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+LensFlarePassData")]
            pub LensFlarePassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_LensFlarePassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+LensFlareScreenSpacePassData")]
            pub LensFlareScreenSpacePassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_LensFlareScreenSpacePassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+MotionBlurPassData")]
            pub MotionBlurPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_MotionBlurPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PaniniProjectionPassData")]
            pub PaniniProjectionPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_PaniniProjectionPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostFXSetupPassData")]
            pub PostFXSetupPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_PostFXSetupPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostProcessingFinalBlitPassData")]
            pub PostProcessingFinalBlitPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_PostProcessingFinalBlitPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostProcessingFinalFSRScalePassData")]
            pub PostProcessingFinalFSRScalePassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_PostProcessingFinalFSRScalePassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostProcessingFinalSetupPassData")]
            pub PostProcessingFinalSetupPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_PostProcessingFinalSetupPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+SMAAPassData")]
            pub SMAAPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_SMAAPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+SMAASetupPassData")]
            pub SMAASetupPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_SMAASetupPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+ShaderConstants")]
            pub ShaderConstants = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_ShaderConstants;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+StopNaNsPassData")]
            pub StopNaNsPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_StopNaNsPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+UberPostPassData")]
            pub UberPostPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_UberPostPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+UberSetupBloomPassData")]
            pub UberSetupBloomPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_UberSetupBloomPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+UpdateCameraResolutionPassData")]
            pub UpdateCameraResolutionPassData = crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_UpdateCameraResolutionPassData;
        }
        methods {
            inst fn BloomDual(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, mipCount: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn BloomGaussian(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, mipCount: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn BloomKawase(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, mipCount: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn CalcBloomMipCount(bloom: __il::Gc<crate::UnityEngine::Rendering::Universal::Bloom>, bloomResolution: crate::UnityEngine::Vector2Int) -> i32;
            inst fn CalcBloomResolution(bloom: __il::Gc<crate::UnityEngine::Rendering::Universal::Bloom>, bloomSourceDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>) -> crate::UnityEngine::Vector2Int;
            static fn CalcCropExtents(camera: __il::Gc<crate::UnityEngine::Camera>, d: f32, width: i32, height: i32) -> crate::UnityEngine::Vector2;
            static fn CalcViewExtents(camera: __il::Gc<crate::UnityEngine::Camera>, width: i32, height: i32) -> crate::UnityEngine::Vector2;
            inst fn Cleanup();
            static fn CreateCompatibleTexture_RenderGraph_ByRef_Il2CppString__cordl_bool_FilterMode0(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, name: __il::Gc<__il::Il2CppString>, clear: bool, filterMode: crate::UnityEngine::FilterMode) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateCompatibleTexture";
            static fn CreateCompatibleTexture_RenderGraph_ByRef_Il2CppString__cordl_bool_FilterMode1(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, name: __il::Gc<__il::Il2CppString>, clear: bool, filterMode: crate::UnityEngine::FilterMode) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateCompatibleTexture";
            inst fn Dispose();
            static fn GetCompatibleDescriptor_RenderTextureDescriptor_i32_i32_GraphicsFormat_GraphicsFormat2(desc: crate::UnityEngine::RenderTextureDescriptor, width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::RenderTextureDescriptor = "GetCompatibleDescriptor";
            static fn GetCompatibleDescriptor_TextureDesc1(desc: crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc = "GetCompatibleDescriptor";
            static fn GetCompatibleDescriptor_TextureDesc_i32_i32_GraphicsFormat0(desc: crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc, width: i32, height: i32, format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc = "GetCompatibleDescriptor";
            static fn GetLensFlareLightAttenuation(light: __il::Gc<crate::UnityEngine::Light>, cam: __il::Gc<crate::UnityEngine::Camera>, wo: crate::UnityEngine::Vector3) -> f32;
            static fn GetMaxBokehRadiusInPixels(viewportHeight: f32) -> f32;
            static fn IsAlphaFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            static fn IsHDRFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            inst fn LensFlareDataDrivenComputeOcclusion(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, srcDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>);
            static fn MakeCompatible(desc: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>);
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, requestPostProColorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat);
            inst fn PrepareBokehKernel(maxRadius: f32, rcpAspect: f32);
            inst fn RenderBloomTexture(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, enableAlphaOutput: bool);
            inst fn RenderDoF(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderDoFBokeh(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, dofMaterial: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>);
            inst fn RenderDoFGaussian(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, dofMaterial: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>);
            inst fn RenderFinalBlit(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, overlayUITexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, postProcessingTarget: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, settings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_FinalBlitSettings>);
            inst fn RenderFinalFSRScale(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, srcDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, dstDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, enableAlphaOutput: bool);
            inst fn RenderFinalPassRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, overlayUITexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, postProcessingTarget: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, enableColorEncodingIfNeeded: bool);
            inst fn RenderFinalSetup(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, settings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_FinalBlitSettings>, isActiveTargetBackBuffer: bool);
            inst fn RenderLensFlareDataDriven(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, srcDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>);
            inst fn RenderLensFlareScreenSpace(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, camera: __il::Gc<crate::UnityEngine::Camera>, srcDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, originalBloomTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, screenSpaceLensFlareBloomMipTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, sameBloomInputOutputTex: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn RenderMotionBlur(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderPaniniProjection(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, camera: __il::Gc<crate::UnityEngine::Camera>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderPostProcessingRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, activeCameraColorTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, lutTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, overlayUITexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, postProcessingTarget: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, hasFinalPass: bool, resolveToDebugScreen: bool, enableColorEndingIfNeeded: bool);
            inst fn RenderSMAA(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, antialiasingQuality: crate::UnityEngine::Rendering::Universal::AntialiasingQuality, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, SMAATarget: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderSTP(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderStopNaN(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, activeCameraColor: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, stopNaNTarget: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderTemporalAA(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, source: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn RenderUberPost(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, postProcessingData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalPostProcessingData>, sourceTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, lutTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, bloomTexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, overlayUITexture: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, requireHDROutput: bool, enableAlphaOutput: bool);
            static fn RequireHDROutput(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) -> bool;
            inst fn RequireSRGBConversionBlitToBackBuffer(requireSrgbConversion: bool) -> bool;
            static fn ScaleViewport(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, sourceTextureHdl: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, dest: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, isActiveTargetBackBuffer: bool);
            static fn ScaleViewportAndBlit(context: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, material: __il::Gc<crate::UnityEngine::Material>, isActiveTargetBackBuffer: bool);
            static fn ScaleViewportAndDrawVisibilityMesh(context: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, material: __il::Gc<crate::UnityEngine::Material>, isActiveTargetBackBuffer: bool);
            inst fn SetupChromaticAberration(material: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetupDithering(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, material: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetupGrain(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, material: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetupHDROutput(hdrDisplayInformation: crate::UnityEngine::Rendering::HDROutputUtils_HDRDisplayInformation, hdrDisplayColorGamut: crate::UnityEngine::ColorGamut, material: __il::Gc<crate::UnityEngine::Material>, hdrOperations: crate::UnityEngine::Rendering::HDROutputUtils_Operation, rendersOverlayUI: bool);
            inst fn SetupLensDistortion(material: __il::Gc<crate::UnityEngine::Material>, isSceneView: bool);
            inst fn SetupVignette(material: __il::Gc<crate::UnityEngine::Material>, xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, width: i32, height: i32);
            inst fn TryGetCachedUserLutTextureHandle(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn UberPostSetupBloomPass(rendergraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, uberMaterial: __il::Gc<crate::UnityEngine::Material>, srcDesc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>);
            inst fn UpdateCameraResolution(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, newCameraTargetSize: crate::UnityEngine::Vector2Int);
            static fn UpdateMotionBlurMatrices(material: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>, camera: __il::Gc<crate::UnityEngine::Camera>, xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, requestPostProColorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+BloomMaterialParams"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/BloomMaterialParams", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+BloomMaterialParams")]
    struct PostProcessPassRenderGraph_BloomMaterialParams {
        fields {
            pub parameters: crate::UnityEngine::Vector4,
            pub parameters2: crate::UnityEngine::Vector4,
            pub bloomFilter: crate::UnityEngine::Rendering::Universal::BloomFilterMode,
            pub highQualityFiltering: bool,
            pub enableAlphaOutput: bool,
        }
        methods {
            inst fn Equals(other: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_BloomMaterialParams>) -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+BloomPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/BloomPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+BloomPassData")]
    class PostProcessPassRenderGraph_BloomPassData: __il::Il2CppObject {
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
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+Constants")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/Constants", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+Constants")]
    class PostProcessPassRenderGraph_Constants: __il::Il2CppObject {
        consts {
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
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+DoFBokehPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/DoFBokehPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+DoFBokehPassData")]
    class PostProcessPassRenderGraph_DoFBokehPassData: __il::Il2CppObject {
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
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+DoFGaussianPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/DoFGaussianPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+DoFGaussianPassData")]
    class PostProcessPassRenderGraph_DoFGaussianPassData: __il::Il2CppObject {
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
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+FinalBlitSettings"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/FinalBlitSettings", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+FinalBlitSettings")]
    struct PostProcessPassRenderGraph_FinalBlitSettings {
        fields {
            pub isFxaaEnabled: bool,
            pub isFsrEnabled: bool,
            pub isTaaSharpeningEnabled: bool,
            pub requireHDROutput: bool,
            pub isAlphaOutputEnabled: bool,
            pub hdrOperations: crate::UnityEngine::Rendering::HDROutputUtils_Operation,
        }
        methods {
            static fn Create() -> crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_FinalBlitSettings;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+LensFlarePassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/LensFlarePassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+LensFlarePassData")]
    class PostProcessPassRenderGraph_LensFlarePassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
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
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+LensFlareScreenSpacePassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/LensFlareScreenSpacePassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+LensFlareScreenSpacePassData")]
    class PostProcessPassRenderGraph_LensFlareScreenSpacePassData: __il::Il2CppObject {
        fields {
            pub streakTmpTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub streakTmpTexture2: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub originalBloomTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub screenSpaceLensFlareBloomMipTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub result: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub actualWidth: i32,
            pub actualHeight: i32,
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
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+MotionBlurPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/MotionBlurPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+MotionBlurPassData")]
    class PostProcessPassRenderGraph_MotionBlurPassData: __il::Il2CppObject {
        fields {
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
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PaniniProjectionPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/PaniniProjectionPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PaniniProjectionPassData")]
    class PostProcessPassRenderGraph_PaniniProjectionPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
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
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostFXSetupPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/PostFXSetupPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostFXSetupPassData")]
    class PostProcessPassRenderGraph_PostFXSetupPassData: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostProcessingFinalBlitPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/PostProcessingFinalBlitPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostProcessingFinalBlitPassData")]
    class PostProcessPassRenderGraph_PostProcessingFinalBlitPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub settings: crate::UnityEngine::Rendering::Universal::PostProcessPassRenderGraph_FinalBlitSettings,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostProcessingFinalFSRScalePassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/PostProcessingFinalFSRScalePassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostProcessingFinalFSRScalePassData")]
    class PostProcessPassRenderGraph_PostProcessingFinalFSRScalePassData: __il::Il2CppObject {
        fields {
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub enableAlphaOutput: bool,
            pub fsrInputSize: crate::UnityEngine::Vector2,
            pub fsrOutputSize: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostProcessingFinalSetupPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/PostProcessingFinalSetupPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+PostProcessingFinalSetupPassData")]
    class PostProcessPassRenderGraph_PostProcessingFinalSetupPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub isActiveTargetBackBuffer: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+SMAAPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/SMAAPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+SMAAPassData")]
    class PostProcessPassRenderGraph_SMAAPassData: __il::Il2CppObject {
        fields {
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub blendTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+SMAASetupPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/SMAASetupPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+SMAASetupPassData")]
    class PostProcessPassRenderGraph_SMAASetupPassData: __il::Il2CppObject {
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
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+ShaderConstants"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/ShaderConstants", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+ShaderConstants")]
    class PostProcessPassRenderGraph_ShaderConstants: __il::Il2CppObject {}
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+StopNaNsPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/StopNaNsPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+StopNaNsPassData")]
    class PostProcessPassRenderGraph_StopNaNsPassData: __il::Il2CppObject {
        fields {
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub stopNaN: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+UberPostPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/UberPostPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+UberPostPassData")]
    class PostProcessPassRenderGraph_UberPostPassData: __il::Il2CppObject {
        fields {
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub sourceTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub lutTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub bloomTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub lutParams: crate::UnityEngine::Vector4,
            pub userLutTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub userLutParams: crate::UnityEngine::Vector4,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub toneMappingMode: crate::UnityEngine::Rendering::Universal::TonemappingMode,
            pub isHdrGrading: bool,
            pub isBackbuffer: bool,
            pub enableAlphaOutput: bool,
            pub isActiveTargetBackBuffer: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+UberSetupBloomPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/UberSetupBloomPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+UberSetupBloomPassData")]
    class PostProcessPassRenderGraph_UberSetupBloomPassData: __il::Il2CppObject {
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
    feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+UpdateCameraResolutionPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessPassRenderGraph/UpdateCameraResolutionPassData", feature = "UnityEngine+Rendering+Universal+PostProcessPassRenderGraph+UpdateCameraResolutionPassData")]
    class PostProcessPassRenderGraph_UpdateCameraResolutionPassData: __il::Il2CppObject {
        fields {
            pub newCameraTargetSize: crate::UnityEngine::Vector2Int,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
