use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+CameraData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "CameraData", feature = "UnityEngine+Rendering+Universal+CameraData")]
    struct CameraData {
        fields {
            pub frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>,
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
            inst fn IsTemporalAAEnabled() -> bool;
            inst fn PushBuiltinShaderConstantsXR(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, renderIntoTexture: bool);
            inst fn SetViewAndProjectionMatrix(viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4);
            inst fn SetViewProjectionAndJitterMatrix(viewMatrix: crate::UnityEngine::Matrix4x4, projectionMatrix: crate::UnityEngine::Matrix4x4, jitterMatrix: crate::UnityEngine::Matrix4x4);
            inst fn _ctor(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>) = ".ctor";
            inst fn get_allowHDROutput() -> bool as __il::ByRefMut<bool>;
            inst fn get_antialiasing() -> crate::UnityEngine::Rendering::Universal::AntialiasingMode as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::AntialiasingMode>;
            inst fn get_antialiasingQuality() -> crate::UnityEngine::Rendering::Universal::AntialiasingQuality as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::AntialiasingQuality>;
            inst fn get_aspectRatio() -> f32 as __il::ByRefMut<f32>;
            inst fn get_backgroundColor() -> crate::UnityEngine::Color as __il::ByRefMut<crate::UnityEngine::Color>;
            inst fn get_baseCamera() -> __il::Gc<crate::UnityEngine::Camera> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Camera>>;
            inst fn get_camera() -> __il::Gc<crate::UnityEngine::Camera> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Camera>>;
            inst fn get_cameraTargetDescriptor() -> crate::UnityEngine::RenderTextureDescriptor as __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>;
            inst fn get_cameraType() -> crate::UnityEngine::CameraType as __il::ByRefMut<crate::UnityEngine::CameraType>;
            inst fn get_captureActions() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>> as __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>>>;
            inst fn get_clearDepth() -> bool as __il::ByRefMut<bool>;
            inst fn get_defaultOpaqueSortFlags() -> crate::UnityEngine::Rendering::SortingCriteria as __il::ByRefMut<crate::UnityEngine::Rendering::SortingCriteria>;
            inst fn get_fsrOverrideSharpness() -> bool as __il::ByRefMut<bool>;
            inst fn get_fsrSharpness() -> f32 as __il::ByRefMut<f32>;
            inst fn get_hdrColorBufferPrecision() -> crate::UnityEngine::Rendering::Universal::HDRColorBufferPrecision as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::HDRColorBufferPrecision>;
            inst fn get_hdrDisplayColorGamut() -> crate::UnityEngine::ColorGamut;
            inst fn get_hdrDisplayInformation() -> crate::UnityEngine::Rendering::HDROutputUtils_HDRDisplayInformation;
            inst fn get_historyManager() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraHistory> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraHistory>>;
            inst fn get_imageScalingMode() -> crate::UnityEngine::Rendering::Universal::ImageScalingMode as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::ImageScalingMode>;
            inst fn get_isAlphaOutputEnabled() -> bool as __il::ByRefMut<bool>;
            inst fn get_isDefaultViewport() -> bool as __il::ByRefMut<bool>;
            inst fn get_isDitheringEnabled() -> bool as __il::ByRefMut<bool>;
            inst fn get_isHDROutputActive() -> bool;
            inst fn get_isHdrEnabled() -> bool as __il::ByRefMut<bool>;
            inst fn get_isPreviewCamera() -> bool;
            inst fn get_isRenderPassSupportedCamera() -> bool;
            inst fn get_isSceneViewCamera() -> bool;
            inst fn get_isStopNaNEnabled() -> bool as __il::ByRefMut<bool>;
            inst fn get_maxShadowDistance() -> f32 as __il::ByRefMut<f32>;
            inst fn get_pixelHeight() -> i32 as __il::ByRefMut<i32>;
            inst fn get_pixelRect() -> crate::UnityEngine::Rect as __il::ByRefMut<crate::UnityEngine::Rect>;
            inst fn get_pixelWidth() -> i32 as __il::ByRefMut<i32>;
            inst fn get_postProcessEnabled() -> bool as __il::ByRefMut<bool>;
            inst fn get_postProcessingRequiresDepthTexture() -> bool as __il::ByRefMut<bool>;
            inst fn get_renderScale() -> f32 as __il::ByRefMut<f32>;
            inst fn get_renderType() -> crate::UnityEngine::Rendering::Universal::CameraRenderType as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraRenderType>;
            inst fn get_renderer() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>>;
            inst fn get_rendersOverlayUI() -> bool;
            inst fn get_requireSrgbConversion() -> bool;
            inst fn get_requiresDepthTexture() -> bool as __il::ByRefMut<bool>;
            inst fn get_requiresOpaqueTexture() -> bool as __il::ByRefMut<bool>;
            inst fn get_resetHistory() -> bool;
            inst fn get_resolveFinalTarget() -> bool as __il::ByRefMut<bool>;
            inst fn get_resolveToScreen() -> bool;
            inst fn get_screenCoordScaleBias() -> crate::UnityEngine::Vector4 as __il::ByRefMut<crate::UnityEngine::Vector4>;
            inst fn get_screenSizeOverride() -> crate::UnityEngine::Vector4 as __il::ByRefMut<crate::UnityEngine::Vector4>;
            inst fn get_taaHistory() -> __il::Gc<crate::UnityEngine::Rendering::Universal::TaaHistory> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::TaaHistory>>;
            inst fn get_taaSettings() -> crate::UnityEngine::Rendering::Universal::TemporalAA_Settings as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::TemporalAA_Settings>;
            inst fn get_targetTexture() -> __il::Gc<crate::UnityEngine::RenderTexture> as __il::ByRefMut<__il::Gc<crate::UnityEngine::RenderTexture>>;
            inst fn get_universalCameraData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>;
            inst fn get_upscalingFilter() -> crate::UnityEngine::Rendering::Universal::ImageUpscalingFilter as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::ImageUpscalingFilter>;
            inst fn get_useScreenCoordOverride() -> bool as __il::ByRefMut<bool>;
            inst fn get_volumeLayerMask() -> crate::UnityEngine::LayerMask as __il::ByRefMut<crate::UnityEngine::LayerMask>;
            inst fn get_volumeTrigger() -> __il::Gc<crate::UnityEngine::Transform> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Transform>>;
            inst fn get_worldSpaceCameraPos() -> crate::UnityEngine::Vector3 as __il::ByRefMut<crate::UnityEngine::Vector3>;
            inst fn get_xr() -> __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>;
            inst fn get_xrRendering() -> bool as __il::ByRefMut<bool>;
            inst fn get_xrUniversal() -> __il::Gc<crate::UnityEngine::Rendering::Universal::XRPassUniversal>;
            inst fn set_xr(value: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
        }
    }
}
