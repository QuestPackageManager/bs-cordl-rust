use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalCameraData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalCameraData", feature = "UnityEngine+Rendering+Universal+UniversalCameraData")]
    class UniversalCameraData: crate::UnityEngine::Rendering::ContextItem {
        fields {
            pub m_ViewMatrix: crate::UnityEngine::Matrix4x4,
            pub m_ProjectionMatrix: crate::UnityEngine::Matrix4x4,
            pub m_JitterMatrix: crate::UnityEngine::Matrix4x4,
            pub m_CachedRenderIntoTextureXR: bool,
            pub m_InitBuiltinXRConstants: bool,
            pub camera: __il::Gc<crate::UnityEngine::Camera>,
            pub scaledWidth: i32,
            pub scaledHeight: i32,
            pub m_HistoryManager: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraHistory>,
            pub renderType: crate::UnityEngine::Rendering::Universal::CameraRenderType,
            pub targetTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub cameraTargetDescriptor: crate::UnityEngine::RenderTextureDescriptor,
            pub pixelRect: crate::UnityEngine::Rect,
            pub useScreenCoordOverride: bool,
            pub screenSizeOverride: crate::UnityEngine::Vector4,
            pub screenCoordScaleBias: crate::UnityEngine::Vector4,
            pub pixelWidth: i32,
            pub pixelHeight: i32,
            pub aspectRatio: f32,
            pub renderScale: f32,
            pub imageScalingMode: crate::UnityEngine::Rendering::Universal::ImageScalingMode,
            pub upscalingFilter: crate::UnityEngine::Rendering::Universal::ImageUpscalingFilter,
            pub fsrOverrideSharpness: bool,
            pub fsrSharpness: f32,
            pub hdrColorBufferPrecision: crate::UnityEngine::Rendering::Universal::HDRColorBufferPrecision,
            pub clearDepth: bool,
            pub cameraType: crate::UnityEngine::CameraType,
            pub isDefaultViewport: bool,
            pub isHdrEnabled: bool,
            pub allowHDROutput: bool,
            pub isAlphaOutputEnabled: bool,
            pub requiresDepthTexture: bool,
            pub requiresOpaqueTexture: bool,
            pub postProcessingRequiresDepthTexture: bool,
            pub xrRendering: bool,
            pub useGPUOcclusionCulling: bool,
            pub stackLastCameraOutputToHDR: bool,
            pub rendersOffscreenUI: bool,
            pub blitsOffscreenUICover: bool,
            pub defaultOpaqueSortFlags: crate::UnityEngine::Rendering::SortingCriteria,
            pub _xr_k__BackingField: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
            pub maxShadowDistance: f32,
            pub postProcessEnabled: bool,
            pub stackAnyPostProcessingEnabled: bool,
            pub captureActions: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>>,
            pub volumeLayerMask: crate::UnityEngine::LayerMask,
            pub volumeTrigger: __il::Gc<crate::UnityEngine::Transform>,
            pub isStopNaNEnabled: bool,
            pub isDitheringEnabled: bool,
            pub antialiasing: crate::UnityEngine::Rendering::Universal::AntialiasingMode,
            pub antialiasingQuality: crate::UnityEngine::Rendering::Universal::AntialiasingQuality,
            pub renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>,
            pub resolveFinalTarget: bool,
            pub worldSpaceCameraPos: crate::UnityEngine::Vector3,
            pub backgroundColor: crate::UnityEngine::Color,
            pub taaHistory: __il::Gc<crate::UnityEngine::Rendering::Universal::TaaHistory>,
            pub stpHistory: __il::Gc<crate::UnityEngine::Rendering::Universal::StpHistory>,
            pub taaSettings: crate::UnityEngine::Rendering::Universal::TemporalAA_Settings,
            pub baseCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub isLastBaseCamera: bool,
        }
        methods {
            inst fn GetGPUProjectionMatrixNoJitter(viewIndex: i32) -> crate::UnityEngine::Matrix4x4;
            inst fn GetGPUProjectionMatrix__cordl_bool_i32_1(renderIntoTexture: bool, viewIndex: i32) -> crate::UnityEngine::Matrix4x4 = "GetGPUProjectionMatrix";
            inst fn GetGPUProjectionMatrix_i32_0(viewIndex: i32) -> crate::UnityEngine::Matrix4x4 = "GetGPUProjectionMatrix";
            inst fn GetProjectionMatrix(viewIndex: i32) -> crate::UnityEngine::Matrix4x4;
            inst fn GetProjectionMatrixNoJitter(viewIndex: i32) -> crate::UnityEngine::Matrix4x4;
            inst fn GetViewMatrix(viewIndex: i32) -> crate::UnityEngine::Matrix4x4;
            inst fn IsCameraProjectionMatrixFlipped() -> bool;
            inst fn IsHandleYFlipped(handle: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) -> bool;
            inst fn IsRenderTargetProjectionMatrixFlipped(color: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, depth: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) -> bool;
            inst fn IsSTPEnabled() -> bool;
            inst fn IsSTPRequested() -> bool;
            inst fn IsTemporalAAEnabled() -> bool;
            inst fn IsTemporalAARequested() -> bool;
            ctor fn New();
            inst fn PushBuiltinShaderConstantsXR(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, renderIntoTexture: bool);
            virtual(4) fn Reset();
            inst fn SetViewAndProjectionMatrix(viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4);
            inst fn SetViewProjectionAndJitterMatrix(viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4, jitterMatrix: crate::UnityEngine::Matrix4x4);
            inst fn _ctor() = ".ctor";
            inst fn get_hdrDisplayColorGamut() -> crate::UnityEngine::ColorGamut;
            inst fn get_hdrDisplayInformation() -> crate::UnityEngine::Rendering::HDROutputUtils_HDRDisplayInformation;
            inst fn get_historyManager() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraHistory>;
            inst fn get_isGameCamera() -> bool;
            inst fn get_isHDROutputActive() -> bool;
            inst fn get_isPreviewCamera() -> bool;
            inst fn get_isRenderPassSupportedCamera() -> bool;
            inst fn get_isSceneViewCamera() -> bool;
            inst fn get_rendersOverlayUI() -> bool;
            inst fn get_requireSrgbConversion() -> bool;
            inst fn get_resetHistory() -> bool;
            inst fn get_resolveToScreen() -> bool;
            inst fn get_xr() -> __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>;
            inst fn get_xrUniversal() -> __il::Gc<crate::UnityEngine::Rendering::Universal::XRPassUniversal>;
            inst fn set_historyManager(value: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraHistory>);
            inst fn set_xr(value: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
        }
    }
}
