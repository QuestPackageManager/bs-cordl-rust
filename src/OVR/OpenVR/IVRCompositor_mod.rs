use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor", feature = "OVR+OpenVR+IVRCompositor")]
    struct IVRCompositor {
        fields {
            pub SetTrackingSpace: __il::Gc<crate::OVR::OpenVR::IVRCompositor__SetTrackingSpace>,
            pub GetTrackingSpace: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetTrackingSpace>,
            pub WaitGetPoses: __il::Gc<crate::OVR::OpenVR::IVRCompositor__WaitGetPoses>,
            pub GetLastPoses: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetLastPoses>,
            pub GetLastPoseForTrackedDeviceIndex: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetLastPoseForTrackedDeviceIndex>,
            pub Submit: __il::Gc<crate::OVR::OpenVR::IVRCompositor__Submit>,
            pub ClearLastSubmittedFrame: __il::Gc<crate::OVR::OpenVR::IVRCompositor__ClearLastSubmittedFrame>,
            pub PostPresentHandoff: __il::Gc<crate::OVR::OpenVR::IVRCompositor__PostPresentHandoff>,
            pub GetFrameTiming: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetFrameTiming>,
            pub GetFrameTimings: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetFrameTimings>,
            pub GetFrameTimeRemaining: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetFrameTimeRemaining>,
            pub GetCumulativeStats: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetCumulativeStats>,
            pub FadeToColor: __il::Gc<crate::OVR::OpenVR::IVRCompositor__FadeToColor>,
            pub GetCurrentFadeColor: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetCurrentFadeColor>,
            pub FadeGrid: __il::Gc<crate::OVR::OpenVR::IVRCompositor__FadeGrid>,
            pub GetCurrentGridAlpha: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetCurrentGridAlpha>,
            pub SetSkyboxOverride: __il::Gc<crate::OVR::OpenVR::IVRCompositor__SetSkyboxOverride>,
            pub ClearSkyboxOverride: __il::Gc<crate::OVR::OpenVR::IVRCompositor__ClearSkyboxOverride>,
            pub CompositorBringToFront: __il::Gc<crate::OVR::OpenVR::IVRCompositor__CompositorBringToFront>,
            pub CompositorGoToBack: __il::Gc<crate::OVR::OpenVR::IVRCompositor__CompositorGoToBack>,
            pub CompositorQuit: __il::Gc<crate::OVR::OpenVR::IVRCompositor__CompositorQuit>,
            pub IsFullscreen: __il::Gc<crate::OVR::OpenVR::IVRCompositor__IsFullscreen>,
            pub GetCurrentSceneFocusProcess: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetCurrentSceneFocusProcess>,
            pub GetLastFrameRenderer: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetLastFrameRenderer>,
            pub CanRenderScene: __il::Gc<crate::OVR::OpenVR::IVRCompositor__CanRenderScene>,
            pub ShowMirrorWindow: __il::Gc<crate::OVR::OpenVR::IVRCompositor__ShowMirrorWindow>,
            pub HideMirrorWindow: __il::Gc<crate::OVR::OpenVR::IVRCompositor__HideMirrorWindow>,
            pub IsMirrorWindowVisible: __il::Gc<crate::OVR::OpenVR::IVRCompositor__IsMirrorWindowVisible>,
            pub CompositorDumpImages: __il::Gc<crate::OVR::OpenVR::IVRCompositor__CompositorDumpImages>,
            pub ShouldAppRenderWithLowResources: __il::Gc<crate::OVR::OpenVR::IVRCompositor__ShouldAppRenderWithLowResources>,
            pub ForceInterleavedReprojectionOn: __il::Gc<crate::OVR::OpenVR::IVRCompositor__ForceInterleavedReprojectionOn>,
            pub ForceReconnectProcess: __il::Gc<crate::OVR::OpenVR::IVRCompositor__ForceReconnectProcess>,
            pub SuspendRendering: __il::Gc<crate::OVR::OpenVR::IVRCompositor__SuspendRendering>,
            pub GetMirrorTextureD3D11: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetMirrorTextureD3D11>,
            pub ReleaseMirrorTextureD3D11: __il::Gc<crate::OVR::OpenVR::IVRCompositor__ReleaseMirrorTextureD3D11>,
            pub GetMirrorTextureGL: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetMirrorTextureGL>,
            pub ReleaseSharedGLTexture: __il::Gc<crate::OVR::OpenVR::IVRCompositor__ReleaseSharedGLTexture>,
            pub LockGLSharedTextureForAccess: __il::Gc<crate::OVR::OpenVR::IVRCompositor__LockGLSharedTextureForAccess>,
            pub UnlockGLSharedTextureForAccess: __il::Gc<crate::OVR::OpenVR::IVRCompositor__UnlockGLSharedTextureForAccess>,
            pub GetVulkanInstanceExtensionsRequired: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetVulkanInstanceExtensionsRequired>,
            pub GetVulkanDeviceExtensionsRequired: __il::Gc<crate::OVR::OpenVR::IVRCompositor__GetVulkanDeviceExtensionsRequired>,
            pub SetExplicitTimingMode: __il::Gc<crate::OVR::OpenVR::IVRCompositor__SetExplicitTimingMode>,
            pub SubmitExplicitTimingData: __il::Gc<crate::OVR::OpenVR::IVRCompositor__SubmitExplicitTimingData>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_CanRenderScene")]
            pub _CanRenderScene = crate::OVR::OpenVR::IVRCompositor__CanRenderScene;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_ClearLastSubmittedFrame")]
            pub _ClearLastSubmittedFrame = crate::OVR::OpenVR::IVRCompositor__ClearLastSubmittedFrame;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_ClearSkyboxOverride")]
            pub _ClearSkyboxOverride = crate::OVR::OpenVR::IVRCompositor__ClearSkyboxOverride;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_CompositorBringToFront")]
            pub _CompositorBringToFront = crate::OVR::OpenVR::IVRCompositor__CompositorBringToFront;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_CompositorDumpImages")]
            pub _CompositorDumpImages = crate::OVR::OpenVR::IVRCompositor__CompositorDumpImages;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_CompositorGoToBack")]
            pub _CompositorGoToBack = crate::OVR::OpenVR::IVRCompositor__CompositorGoToBack;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_CompositorQuit")]
            pub _CompositorQuit = crate::OVR::OpenVR::IVRCompositor__CompositorQuit;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_FadeGrid")]
            pub _FadeGrid = crate::OVR::OpenVR::IVRCompositor__FadeGrid;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_FadeToColor")]
            pub _FadeToColor = crate::OVR::OpenVR::IVRCompositor__FadeToColor;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_ForceInterleavedReprojectionOn")]
            pub _ForceInterleavedReprojectionOn = crate::OVR::OpenVR::IVRCompositor__ForceInterleavedReprojectionOn;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_ForceReconnectProcess")]
            pub _ForceReconnectProcess = crate::OVR::OpenVR::IVRCompositor__ForceReconnectProcess;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetCumulativeStats")]
            pub _GetCumulativeStats = crate::OVR::OpenVR::IVRCompositor__GetCumulativeStats;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetCurrentFadeColor")]
            pub _GetCurrentFadeColor = crate::OVR::OpenVR::IVRCompositor__GetCurrentFadeColor;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetCurrentGridAlpha")]
            pub _GetCurrentGridAlpha = crate::OVR::OpenVR::IVRCompositor__GetCurrentGridAlpha;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetCurrentSceneFocusProcess")]
            pub _GetCurrentSceneFocusProcess = crate::OVR::OpenVR::IVRCompositor__GetCurrentSceneFocusProcess;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetFrameTimeRemaining")]
            pub _GetFrameTimeRemaining = crate::OVR::OpenVR::IVRCompositor__GetFrameTimeRemaining;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetFrameTiming")]
            pub _GetFrameTiming = crate::OVR::OpenVR::IVRCompositor__GetFrameTiming;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetFrameTimings")]
            pub _GetFrameTimings = crate::OVR::OpenVR::IVRCompositor__GetFrameTimings;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetLastFrameRenderer")]
            pub _GetLastFrameRenderer = crate::OVR::OpenVR::IVRCompositor__GetLastFrameRenderer;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetLastPoseForTrackedDeviceIndex")]
            pub _GetLastPoseForTrackedDeviceIndex = crate::OVR::OpenVR::IVRCompositor__GetLastPoseForTrackedDeviceIndex;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetLastPoses")]
            pub _GetLastPoses = crate::OVR::OpenVR::IVRCompositor__GetLastPoses;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetMirrorTextureD3D11")]
            pub _GetMirrorTextureD3D11 = crate::OVR::OpenVR::IVRCompositor__GetMirrorTextureD3D11;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetMirrorTextureGL")]
            pub _GetMirrorTextureGL = crate::OVR::OpenVR::IVRCompositor__GetMirrorTextureGL;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetTrackingSpace")]
            pub _GetTrackingSpace = crate::OVR::OpenVR::IVRCompositor__GetTrackingSpace;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetVulkanDeviceExtensionsRequired")]
            pub _GetVulkanDeviceExtensionsRequired = crate::OVR::OpenVR::IVRCompositor__GetVulkanDeviceExtensionsRequired;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_GetVulkanInstanceExtensionsRequired")]
            pub _GetVulkanInstanceExtensionsRequired = crate::OVR::OpenVR::IVRCompositor__GetVulkanInstanceExtensionsRequired;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_HideMirrorWindow")]
            pub _HideMirrorWindow = crate::OVR::OpenVR::IVRCompositor__HideMirrorWindow;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_IsFullscreen")]
            pub _IsFullscreen = crate::OVR::OpenVR::IVRCompositor__IsFullscreen;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_IsMirrorWindowVisible")]
            pub _IsMirrorWindowVisible = crate::OVR::OpenVR::IVRCompositor__IsMirrorWindowVisible;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_LockGLSharedTextureForAccess")]
            pub _LockGLSharedTextureForAccess = crate::OVR::OpenVR::IVRCompositor__LockGLSharedTextureForAccess;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_PostPresentHandoff")]
            pub _PostPresentHandoff = crate::OVR::OpenVR::IVRCompositor__PostPresentHandoff;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_ReleaseMirrorTextureD3D11")]
            pub _ReleaseMirrorTextureD3D11 = crate::OVR::OpenVR::IVRCompositor__ReleaseMirrorTextureD3D11;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_ReleaseSharedGLTexture")]
            pub _ReleaseSharedGLTexture = crate::OVR::OpenVR::IVRCompositor__ReleaseSharedGLTexture;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_SetExplicitTimingMode")]
            pub _SetExplicitTimingMode = crate::OVR::OpenVR::IVRCompositor__SetExplicitTimingMode;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_SetSkyboxOverride")]
            pub _SetSkyboxOverride = crate::OVR::OpenVR::IVRCompositor__SetSkyboxOverride;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_SetTrackingSpace")]
            pub _SetTrackingSpace = crate::OVR::OpenVR::IVRCompositor__SetTrackingSpace;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_ShouldAppRenderWithLowResources")]
            pub _ShouldAppRenderWithLowResources = crate::OVR::OpenVR::IVRCompositor__ShouldAppRenderWithLowResources;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_ShowMirrorWindow")]
            pub _ShowMirrorWindow = crate::OVR::OpenVR::IVRCompositor__ShowMirrorWindow;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_Submit")]
            pub _Submit = crate::OVR::OpenVR::IVRCompositor__Submit;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_SubmitExplicitTimingData")]
            pub _SubmitExplicitTimingData = crate::OVR::OpenVR::IVRCompositor__SubmitExplicitTimingData;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_SuspendRendering")]
            pub _SuspendRendering = crate::OVR::OpenVR::IVRCompositor__SuspendRendering;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_UnlockGLSharedTextureForAccess")]
            pub _UnlockGLSharedTextureForAccess = crate::OVR::OpenVR::IVRCompositor__UnlockGLSharedTextureForAccess;
            #[cfg(feature = "OVR+OpenVR+IVRCompositor+_WaitGetPoses")]
            pub _WaitGetPoses = crate::OVR::OpenVR::IVRCompositor__WaitGetPoses;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_CanRenderScene")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_CanRenderScene", feature = "OVR+OpenVR+IVRCompositor+_CanRenderScene")]
    class IVRCompositor__CanRenderScene: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_ClearLastSubmittedFrame")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_ClearLastSubmittedFrame", feature = "OVR+OpenVR+IVRCompositor+_ClearLastSubmittedFrame")]
    class IVRCompositor__ClearLastSubmittedFrame: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_ClearSkyboxOverride")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_ClearSkyboxOverride", feature = "OVR+OpenVR+IVRCompositor+_ClearSkyboxOverride")]
    class IVRCompositor__ClearSkyboxOverride: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_CompositorBringToFront")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_CompositorBringToFront", feature = "OVR+OpenVR+IVRCompositor+_CompositorBringToFront")]
    class IVRCompositor__CompositorBringToFront: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_CompositorDumpImages")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_CompositorDumpImages", feature = "OVR+OpenVR+IVRCompositor+_CompositorDumpImages")]
    class IVRCompositor__CompositorDumpImages: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_CompositorGoToBack")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_CompositorGoToBack", feature = "OVR+OpenVR+IVRCompositor+_CompositorGoToBack")]
    class IVRCompositor__CompositorGoToBack: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_CompositorQuit")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_CompositorQuit", feature = "OVR+OpenVR+IVRCompositor+_CompositorQuit")]
    class IVRCompositor__CompositorQuit: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_FadeGrid")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_FadeGrid", feature = "OVR+OpenVR+IVRCompositor+_FadeGrid")]
    class IVRCompositor__FadeGrid: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(fSeconds: f32, bFadeIn: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(fSeconds: f32, bFadeIn: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_FadeToColor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_FadeToColor", feature = "OVR+OpenVR+IVRCompositor+_FadeToColor")]
    class IVRCompositor__FadeToColor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(fSeconds: f32, fRed: f32, fGreen: f32, fBlue: f32, fAlpha: f32, bBackground: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(fSeconds: f32, fRed: f32, fGreen: f32, fBlue: f32, fAlpha: f32, bBackground: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_ForceInterleavedReprojectionOn")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_ForceInterleavedReprojectionOn", feature = "OVR+OpenVR+IVRCompositor+_ForceInterleavedReprojectionOn")]
    class IVRCompositor__ForceInterleavedReprojectionOn: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(bOverride: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(bOverride: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_ForceReconnectProcess")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_ForceReconnectProcess", feature = "OVR+OpenVR+IVRCompositor+_ForceReconnectProcess")]
    class IVRCompositor__ForceReconnectProcess: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetCumulativeStats")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetCumulativeStats", feature = "OVR+OpenVR+IVRCompositor+_GetCumulativeStats")]
    class IVRCompositor__GetCumulativeStats: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pStats: __il::ByRefMut<crate::OVR::OpenVR::Compositor_CumulativeStats>, nStatsSizeInBytes: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pStats: __il::ByRefMut<crate::OVR::OpenVR::Compositor_CumulativeStats>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pStats: __il::ByRefMut<crate::OVR::OpenVR::Compositor_CumulativeStats>, nStatsSizeInBytes: u32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetCurrentFadeColor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetCurrentFadeColor", feature = "OVR+OpenVR+IVRCompositor+_GetCurrentFadeColor")]
    class IVRCompositor__GetCurrentFadeColor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(bBackground: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::HmdColor_t;
            virtual(13) fn Invoke(bBackground: bool) -> crate::OVR::OpenVR::HmdColor_t;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetCurrentGridAlpha")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetCurrentGridAlpha", feature = "OVR+OpenVR+IVRCompositor+_GetCurrentGridAlpha")]
    class IVRCompositor__GetCurrentGridAlpha: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> f32;
            virtual(13) fn Invoke() -> f32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetCurrentSceneFocusProcess")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetCurrentSceneFocusProcess", feature = "OVR+OpenVR+IVRCompositor+_GetCurrentSceneFocusProcess")]
    class IVRCompositor__GetCurrentSceneFocusProcess: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke() -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetFrameTimeRemaining")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetFrameTimeRemaining", feature = "OVR+OpenVR+IVRCompositor+_GetFrameTimeRemaining")]
    class IVRCompositor__GetFrameTimeRemaining: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> f32;
            virtual(13) fn Invoke() -> f32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetFrameTiming")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetFrameTiming", feature = "OVR+OpenVR+IVRCompositor+_GetFrameTiming")]
    class IVRCompositor__GetFrameTiming: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pTiming: __il::ByRefMut<crate::OVR::OpenVR::Compositor_FrameTiming>, unFramesAgo: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pTiming: __il::ByRefMut<crate::OVR::OpenVR::Compositor_FrameTiming>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pTiming: __il::ByRefMut<crate::OVR::OpenVR::Compositor_FrameTiming>, unFramesAgo: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetFrameTimings")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetFrameTimings", feature = "OVR+OpenVR+IVRCompositor+_GetFrameTimings")]
    class IVRCompositor__GetFrameTimings: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pTiming: __il::ByRefMut<crate::OVR::OpenVR::Compositor_FrameTiming>, nFrames: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pTiming: __il::ByRefMut<crate::OVR::OpenVR::Compositor_FrameTiming>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pTiming: __il::ByRefMut<crate::OVR::OpenVR::Compositor_FrameTiming>, nFrames: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetLastFrameRenderer")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetLastFrameRenderer", feature = "OVR+OpenVR+IVRCompositor+_GetLastFrameRenderer")]
    class IVRCompositor__GetLastFrameRenderer: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke() -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetLastPoseForTrackedDeviceIndex")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetLastPoseForTrackedDeviceIndex", feature = "OVR+OpenVR+IVRCompositor+_GetLastPoseForTrackedDeviceIndex")]
    class IVRCompositor__GetLastPoseForTrackedDeviceIndex: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, pOutputPose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pOutputGamePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOutputPose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pOutputGamePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRCompositorError;
            virtual(13) fn Invoke(unDeviceIndex: u32, pOutputPose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pOutputGamePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>) -> crate::OVR::OpenVR::EVRCompositorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetLastPoses")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetLastPoses", feature = "OVR+OpenVR+IVRCompositor+_GetLastPoses")]
    class IVRCompositor__GetLastPoses: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pRenderPoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unRenderPoseArrayCount: u32, pGamePoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unGamePoseArrayCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRCompositorError;
            virtual(13) fn Invoke(pRenderPoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unRenderPoseArrayCount: u32, pGamePoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unGamePoseArrayCount: u32) -> crate::OVR::OpenVR::EVRCompositorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetMirrorTextureD3D11")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetMirrorTextureD3D11", feature = "OVR+OpenVR+IVRCompositor+_GetMirrorTextureD3D11")]
    class IVRCompositor__GetMirrorTextureD3D11: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eEye: crate::OVR::OpenVR::EVREye, pD3D11DeviceOrResource: crate::System::IntPtr, ppD3D11ShaderResourceView: __il::ByRefMut<crate::System::IntPtr>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(ppD3D11ShaderResourceView: __il::ByRefMut<crate::System::IntPtr>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRCompositorError;
            virtual(13) fn Invoke(eEye: crate::OVR::OpenVR::EVREye, pD3D11DeviceOrResource: crate::System::IntPtr, ppD3D11ShaderResourceView: __il::ByRefMut<crate::System::IntPtr>) -> crate::OVR::OpenVR::EVRCompositorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetMirrorTextureGL")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetMirrorTextureGL", feature = "OVR+OpenVR+IVRCompositor+_GetMirrorTextureGL")]
    class IVRCompositor__GetMirrorTextureGL: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eEye: crate::OVR::OpenVR::EVREye, pglTextureId: __il::ByRefMut<u32>, pglSharedTextureHandle: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pglTextureId: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRCompositorError;
            virtual(13) fn Invoke(eEye: crate::OVR::OpenVR::EVREye, pglTextureId: __il::ByRefMut<u32>, pglSharedTextureHandle: crate::System::IntPtr) -> crate::OVR::OpenVR::EVRCompositorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetTrackingSpace")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetTrackingSpace", feature = "OVR+OpenVR+IVRCompositor+_GetTrackingSpace")]
    class IVRCompositor__GetTrackingSpace: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::ETrackingUniverseOrigin;
            virtual(13) fn Invoke() -> crate::OVR::OpenVR::ETrackingUniverseOrigin;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetVulkanDeviceExtensionsRequired")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetVulkanDeviceExtensionsRequired", feature = "OVR+OpenVR+IVRCompositor+_GetVulkanDeviceExtensionsRequired")]
    class IVRCompositor__GetVulkanDeviceExtensionsRequired: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pPhysicalDevice: crate::System::IntPtr, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pPhysicalDevice: crate::System::IntPtr, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_GetVulkanInstanceExtensionsRequired")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_GetVulkanInstanceExtensionsRequired", feature = "OVR+OpenVR+IVRCompositor+_GetVulkanInstanceExtensionsRequired")]
    class IVRCompositor__GetVulkanInstanceExtensionsRequired: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_HideMirrorWindow")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_HideMirrorWindow", feature = "OVR+OpenVR+IVRCompositor+_HideMirrorWindow")]
    class IVRCompositor__HideMirrorWindow: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_IsFullscreen")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_IsFullscreen", feature = "OVR+OpenVR+IVRCompositor+_IsFullscreen")]
    class IVRCompositor__IsFullscreen: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_IsMirrorWindowVisible")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_IsMirrorWindowVisible", feature = "OVR+OpenVR+IVRCompositor+_IsMirrorWindowVisible")]
    class IVRCompositor__IsMirrorWindowVisible: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_LockGLSharedTextureForAccess")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_LockGLSharedTextureForAccess", feature = "OVR+OpenVR+IVRCompositor+_LockGLSharedTextureForAccess")]
    class IVRCompositor__LockGLSharedTextureForAccess: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(glSharedTextureHandle: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(glSharedTextureHandle: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_PostPresentHandoff")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_PostPresentHandoff", feature = "OVR+OpenVR+IVRCompositor+_PostPresentHandoff")]
    class IVRCompositor__PostPresentHandoff: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_ReleaseMirrorTextureD3D11")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_ReleaseMirrorTextureD3D11", feature = "OVR+OpenVR+IVRCompositor+_ReleaseMirrorTextureD3D11")]
    class IVRCompositor__ReleaseMirrorTextureD3D11: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pD3D11ShaderResourceView: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pD3D11ShaderResourceView: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_ReleaseSharedGLTexture")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_ReleaseSharedGLTexture", feature = "OVR+OpenVR+IVRCompositor+_ReleaseSharedGLTexture")]
    class IVRCompositor__ReleaseSharedGLTexture: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(glTextureId: u32, glSharedTextureHandle: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(glTextureId: u32, glSharedTextureHandle: crate::System::IntPtr) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_SetExplicitTimingMode")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_SetExplicitTimingMode", feature = "OVR+OpenVR+IVRCompositor+_SetExplicitTimingMode")]
    class IVRCompositor__SetExplicitTimingMode: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eTimingMode: crate::OVR::OpenVR::EVRCompositorTimingMode, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(eTimingMode: crate::OVR::OpenVR::EVRCompositorTimingMode);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_SetSkyboxOverride")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_SetSkyboxOverride", feature = "OVR+OpenVR+IVRCompositor+_SetSkyboxOverride")]
    class IVRCompositor__SetSkyboxOverride: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pTextures: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::Texture_t>>, unTextureCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRCompositorError;
            virtual(13) fn Invoke(pTextures: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::Texture_t>>, unTextureCount: u32) -> crate::OVR::OpenVR::EVRCompositorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_SetTrackingSpace")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_SetTrackingSpace", feature = "OVR+OpenVR+IVRCompositor+_SetTrackingSpace")]
    class IVRCompositor__SetTrackingSpace: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_ShouldAppRenderWithLowResources")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_ShouldAppRenderWithLowResources", feature = "OVR+OpenVR+IVRCompositor+_ShouldAppRenderWithLowResources")]
    class IVRCompositor__ShouldAppRenderWithLowResources: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_ShowMirrorWindow")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_ShowMirrorWindow", feature = "OVR+OpenVR+IVRCompositor+_ShowMirrorWindow")]
    class IVRCompositor__ShowMirrorWindow: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_Submit")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_Submit", feature = "OVR+OpenVR+IVRCompositor+_Submit")]
    class IVRCompositor__Submit: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eEye: crate::OVR::OpenVR::EVREye, pTexture: __il::ByRefMut<crate::OVR::OpenVR::Texture_t>, pBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, nSubmitFlags: crate::OVR::OpenVR::EVRSubmitFlags, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pTexture: __il::ByRefMut<crate::OVR::OpenVR::Texture_t>, pBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRCompositorError;
            virtual(13) fn Invoke(eEye: crate::OVR::OpenVR::EVREye, pTexture: __il::ByRefMut<crate::OVR::OpenVR::Texture_t>, pBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, nSubmitFlags: crate::OVR::OpenVR::EVRSubmitFlags) -> crate::OVR::OpenVR::EVRCompositorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_SubmitExplicitTimingData")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_SubmitExplicitTimingData", feature = "OVR+OpenVR+IVRCompositor+_SubmitExplicitTimingData")]
    class IVRCompositor__SubmitExplicitTimingData: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRCompositorError;
            virtual(13) fn Invoke() -> crate::OVR::OpenVR::EVRCompositorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_SuspendRendering")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_SuspendRendering", feature = "OVR+OpenVR+IVRCompositor+_SuspendRendering")]
    class IVRCompositor__SuspendRendering: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(bSuspend: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(bSuspend: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_UnlockGLSharedTextureForAccess")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_UnlockGLSharedTextureForAccess", feature = "OVR+OpenVR+IVRCompositor+_UnlockGLSharedTextureForAccess")]
    class IVRCompositor__UnlockGLSharedTextureForAccess: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(glSharedTextureHandle: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(glSharedTextureHandle: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRCompositor+_WaitGetPoses")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRCompositor/_WaitGetPoses", feature = "OVR+OpenVR+IVRCompositor+_WaitGetPoses")]
    class IVRCompositor__WaitGetPoses: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pRenderPoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unRenderPoseArrayCount: u32, pGamePoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unGamePoseArrayCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRCompositorError;
            virtual(13) fn Invoke(pRenderPoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unRenderPoseArrayCount: u32, pGamePoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unGamePoseArrayCount: u32) -> crate::OVR::OpenVR::EVRCompositorError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
