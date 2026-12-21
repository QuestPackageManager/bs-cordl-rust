use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRCompositor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRCompositor", feature = "OVR+OpenVR+CVRCompositor")]
    class CVRCompositor: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRCompositor,
        }
        methods {
            inst fn CanRenderScene() -> bool;
            inst fn ClearLastSubmittedFrame();
            inst fn ClearSkyboxOverride();
            inst fn CompositorBringToFront();
            inst fn CompositorDumpImages();
            inst fn CompositorGoToBack();
            inst fn CompositorQuit();
            inst fn FadeGrid(fSeconds: f32, bFadeIn: bool);
            inst fn FadeToColor(fSeconds: f32, fRed: f32, fGreen: f32, fBlue: f32, fAlpha: f32, bBackground: bool);
            inst fn ForceInterleavedReprojectionOn(bOverride: bool);
            inst fn ForceReconnectProcess();
            inst fn GetCumulativeStats(pStats: __il::ByRefMut<crate::OVR::OpenVR::Compositor_CumulativeStats>, nStatsSizeInBytes: u32);
            inst fn GetCurrentFadeColor(bBackground: bool) -> crate::OVR::OpenVR::HmdColor_t;
            inst fn GetCurrentGridAlpha() -> f32;
            inst fn GetCurrentSceneFocusProcess() -> u32;
            inst fn GetFrameTimeRemaining() -> f32;
            inst fn GetFrameTiming(pTiming: __il::ByRefMut<crate::OVR::OpenVR::Compositor_FrameTiming>, unFramesAgo: u32) -> bool;
            inst fn GetFrameTimings(pTiming: __il::ByRefMut<crate::OVR::OpenVR::Compositor_FrameTiming>, nFrames: u32) -> u32;
            inst fn GetLastFrameRenderer() -> u32;
            inst fn GetLastPoseForTrackedDeviceIndex(unDeviceIndex: u32, pOutputPose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pOutputGamePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>) -> crate::OVR::OpenVR::EVRCompositorError;
            inst fn GetLastPoses(pRenderPoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, pGamePoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>) -> crate::OVR::OpenVR::EVRCompositorError;
            inst fn GetMirrorTextureD3D11(eEye: crate::OVR::OpenVR::EVREye, pD3D11DeviceOrResource: crate::System::IntPtr, ppD3D11ShaderResourceView: __il::ByRefMut<crate::System::IntPtr>) -> crate::OVR::OpenVR::EVRCompositorError;
            inst fn GetMirrorTextureGL(eEye: crate::OVR::OpenVR::EVREye, pglTextureId: __il::ByRefMut<u32>, pglSharedTextureHandle: crate::System::IntPtr) -> crate::OVR::OpenVR::EVRCompositorError;
            inst fn GetTrackingSpace() -> crate::OVR::OpenVR::ETrackingUniverseOrigin;
            inst fn GetVulkanDeviceExtensionsRequired(pPhysicalDevice: crate::System::IntPtr, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32) -> u32;
            inst fn GetVulkanInstanceExtensionsRequired(pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32) -> u32;
            inst fn HideMirrorWindow();
            inst fn IsFullscreen() -> bool;
            inst fn IsMirrorWindowVisible() -> bool;
            inst fn LockGLSharedTextureForAccess(glSharedTextureHandle: crate::System::IntPtr);
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn PostPresentHandoff();
            inst fn ReleaseMirrorTextureD3D11(pD3D11ShaderResourceView: crate::System::IntPtr);
            inst fn ReleaseSharedGLTexture(glTextureId: u32, glSharedTextureHandle: crate::System::IntPtr) -> bool;
            inst fn SetExplicitTimingMode(eTimingMode: crate::OVR::OpenVR::EVRCompositorTimingMode);
            inst fn SetSkyboxOverride(pTextures: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::Texture_t>>) -> crate::OVR::OpenVR::EVRCompositorError;
            inst fn SetTrackingSpace(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin);
            inst fn ShouldAppRenderWithLowResources() -> bool;
            inst fn ShowMirrorWindow();
            inst fn Submit(eEye: crate::OVR::OpenVR::EVREye, pTexture: __il::ByRefMut<crate::OVR::OpenVR::Texture_t>, pBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, nSubmitFlags: crate::OVR::OpenVR::EVRSubmitFlags) -> crate::OVR::OpenVR::EVRCompositorError;
            inst fn SubmitExplicitTimingData() -> crate::OVR::OpenVR::EVRCompositorError;
            inst fn SuspendRendering(bSuspend: bool);
            inst fn UnlockGLSharedTextureForAccess(glSharedTextureHandle: crate::System::IntPtr);
            inst fn WaitGetPoses(pRenderPoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, pGamePoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>) -> crate::OVR::OpenVR::EVRCompositorError;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
