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
            inst fn get_allowHDROutput() -> __il::ByRefMut<bool>;
            inst fn get_antialiasing() -> __il::ByRefMut<crate::UnityEngine::Rendering::Universal::AntialiasingMode>;
            inst fn get_antialiasingQuality() -> __il::ByRefMut<crate::UnityEngine::Rendering::Universal::AntialiasingQuality>;
            inst fn get_aspectRatio() -> __il::ByRefMut<f32>;
            inst fn get_backgroundColor() -> __il::ByRefMut<crate::UnityEngine::Color>;
            inst fn get_baseCamera() -> __il::ByRefMut<__il::Gc<crate::UnityEngine::Camera>>;
            inst fn get_camera() -> __il::ByRefMut<__il::Gc<crate::UnityEngine::Camera>>;
            inst fn get_cameraTargetDescriptor() -> __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>;
            inst fn get_cameraType() -> __il::ByRefMut<crate::UnityEngine::CameraType>;
            inst fn get_captureActions() -> __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>>>;
            inst fn get_clearDepth() -> __il::ByRefMut<bool>;
            inst fn get_defaultOpaqueSortFlags() -> __il::ByRefMut<crate::UnityEngine::Rendering::SortingCriteria>;
            inst fn get_fsrOverrideSharpness() -> __il::ByRefMut<bool>;
            inst fn get_fsrSharpness() -> __il::ByRefMut<f32>;
            inst fn get_hdrColorBufferPrecision() -> __il::ByRefMut<crate::UnityEngine::Rendering::Universal::HDRColorBufferPrecision>;
            inst fn get_hdrDisplayColorGamut() -> crate::UnityEngine::ColorGamut;
            inst fn get_hdrDisplayInformation() -> crate::UnityEngine::Rendering::HDROutputUtils_HDRDisplayInformation;
            inst fn get_historyManager() -> __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraHistory>>;
            inst fn get_imageScalingMode() -> __il::ByRefMut<crate::UnityEngine::Rendering::Universal::ImageScalingMode>;
            inst fn get_isAlphaOutputEnabled() -> __il::ByRefMut<bool>;
            inst fn get_isDefaultViewport() -> __il::ByRefMut<bool>;
            inst fn get_isDitheringEnabled() -> __il::ByRefMut<bool>;
            inst fn get_isHDROutputActive() -> bool;
            inst fn get_isHdrEnabled() -> __il::ByRefMut<bool>;
            inst fn get_isPreviewCamera() -> bool;
            inst fn get_isRenderPassSupportedCamera() -> bool;
            inst fn get_isSceneViewCamera() -> bool;
            inst fn get_isStopNaNEnabled() -> __il::ByRefMut<bool>;
            inst fn get_maxShadowDistance() -> __il::ByRefMut<f32>;
            inst fn get_pixelHeight() -> __il::ByRefMut<i32>;
            inst fn get_pixelRect() -> __il::ByRefMut<crate::UnityEngine::Rect>;
            inst fn get_pixelWidth() -> __il::ByRefMut<i32>;
            inst fn get_postProcessEnabled() -> __il::ByRefMut<bool>;
            inst fn get_postProcessingRequiresDepthTexture() -> __il::ByRefMut<bool>;
            inst fn get_renderScale() -> __il::ByRefMut<f32>;
            inst fn get_renderType() -> __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraRenderType>;
            inst fn get_renderer() -> __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>>;
            inst fn get_rendersOverlayUI() -> bool;
            inst fn get_requireSrgbConversion() -> bool;
            inst fn get_requiresDepthTexture() -> __il::ByRefMut<bool>;
            inst fn get_requiresOpaqueTexture() -> __il::ByRefMut<bool>;
            inst fn get_resetHistory() -> bool;
            inst fn get_resolveFinalTarget() -> __il::ByRefMut<bool>;
            inst fn get_resolveToScreen() -> bool;
            inst fn get_screenCoordScaleBias() -> __il::ByRefMut<crate::UnityEngine::Vector4>;
            inst fn get_screenSizeOverride() -> __il::ByRefMut<crate::UnityEngine::Vector4>;
            inst fn get_taaHistory() -> __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::TaaHistory>>;
            inst fn get_taaSettings() -> __il::ByRefMut<crate::UnityEngine::Rendering::Universal::TemporalAA_Settings>;
            inst fn get_targetTexture() -> __il::ByRefMut<__il::Gc<crate::UnityEngine::RenderTexture>>;
            inst fn get_universalCameraData() -> __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>;
            inst fn get_upscalingFilter() -> __il::ByRefMut<crate::UnityEngine::Rendering::Universal::ImageUpscalingFilter>;
            inst fn get_useScreenCoordOverride() -> __il::ByRefMut<bool>;
            inst fn get_volumeLayerMask() -> __il::ByRefMut<crate::UnityEngine::LayerMask>;
            inst fn get_volumeTrigger() -> __il::ByRefMut<__il::Gc<crate::UnityEngine::Transform>>;
            inst fn get_worldSpaceCameraPos() -> __il::ByRefMut<crate::UnityEngine::Vector3>;
            inst fn get_xr() -> __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>;
            inst fn get_xrRendering() -> __il::ByRefMut<bool>;
            inst fn get_xrUniversal() -> __il::Gc<crate::UnityEngine::Rendering::Universal::XRPassUniversal>;
            inst fn set_xr(value: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
        }
    }
}
