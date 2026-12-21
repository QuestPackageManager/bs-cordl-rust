use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem", feature = "OVR+OpenVR+IVRSystem")]
    struct IVRSystem {
        fields {
            pub GetRecommendedRenderTargetSize: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetRecommendedRenderTargetSize>,
            pub GetProjectionMatrix: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetProjectionMatrix>,
            pub GetProjectionRaw: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetProjectionRaw>,
            pub ComputeDistortion: __il::Gc<crate::OVR::OpenVR::IVRSystem__ComputeDistortion>,
            pub GetEyeToHeadTransform: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetEyeToHeadTransform>,
            pub GetTimeSinceLastVsync: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetTimeSinceLastVsync>,
            pub GetD3D9AdapterIndex: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetD3D9AdapterIndex>,
            pub GetDXGIOutputInfo: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetDXGIOutputInfo>,
            pub GetOutputDevice: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetOutputDevice>,
            pub IsDisplayOnDesktop: __il::Gc<crate::OVR::OpenVR::IVRSystem__IsDisplayOnDesktop>,
            pub SetDisplayVisibility: __il::Gc<crate::OVR::OpenVR::IVRSystem__SetDisplayVisibility>,
            pub GetDeviceToAbsoluteTrackingPose: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetDeviceToAbsoluteTrackingPose>,
            pub ResetSeatedZeroPose: __il::Gc<crate::OVR::OpenVR::IVRSystem__ResetSeatedZeroPose>,
            pub GetSeatedZeroPoseToStandingAbsoluteTrackingPose: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetSeatedZeroPoseToStandingAbsoluteTrackingPose>,
            pub GetRawZeroPoseToStandingAbsoluteTrackingPose: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetRawZeroPoseToStandingAbsoluteTrackingPose>,
            pub GetSortedTrackedDeviceIndicesOfClass: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetSortedTrackedDeviceIndicesOfClass>,
            pub GetTrackedDeviceActivityLevel: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetTrackedDeviceActivityLevel>,
            pub ApplyTransform: __il::Gc<crate::OVR::OpenVR::IVRSystem__ApplyTransform>,
            pub GetTrackedDeviceIndexForControllerRole: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetTrackedDeviceIndexForControllerRole>,
            pub GetControllerRoleForTrackedDeviceIndex: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetControllerRoleForTrackedDeviceIndex>,
            pub GetTrackedDeviceClass: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetTrackedDeviceClass>,
            pub IsTrackedDeviceConnected: __il::Gc<crate::OVR::OpenVR::IVRSystem__IsTrackedDeviceConnected>,
            pub GetBoolTrackedDeviceProperty: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetBoolTrackedDeviceProperty>,
            pub GetFloatTrackedDeviceProperty: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetFloatTrackedDeviceProperty>,
            pub GetInt32TrackedDeviceProperty: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetInt32TrackedDeviceProperty>,
            pub GetUint64TrackedDeviceProperty: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetUint64TrackedDeviceProperty>,
            pub GetMatrix34TrackedDeviceProperty: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetMatrix34TrackedDeviceProperty>,
            pub GetArrayTrackedDeviceProperty: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetArrayTrackedDeviceProperty>,
            pub GetStringTrackedDeviceProperty: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetStringTrackedDeviceProperty>,
            pub GetPropErrorNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetPropErrorNameFromEnum>,
            pub PollNextEvent: __il::Gc<crate::OVR::OpenVR::IVRSystem__PollNextEvent>,
            pub PollNextEventWithPose: __il::Gc<crate::OVR::OpenVR::IVRSystem__PollNextEventWithPose>,
            pub GetEventTypeNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetEventTypeNameFromEnum>,
            pub GetHiddenAreaMesh: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetHiddenAreaMesh>,
            pub GetControllerState: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetControllerState>,
            pub GetControllerStateWithPose: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetControllerStateWithPose>,
            pub TriggerHapticPulse: __il::Gc<crate::OVR::OpenVR::IVRSystem__TriggerHapticPulse>,
            pub GetButtonIdNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetButtonIdNameFromEnum>,
            pub GetControllerAxisTypeNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetControllerAxisTypeNameFromEnum>,
            pub IsInputAvailable: __il::Gc<crate::OVR::OpenVR::IVRSystem__IsInputAvailable>,
            pub IsSteamVRDrawingControllers: __il::Gc<crate::OVR::OpenVR::IVRSystem__IsSteamVRDrawingControllers>,
            pub ShouldApplicationPause: __il::Gc<crate::OVR::OpenVR::IVRSystem__ShouldApplicationPause>,
            pub ShouldApplicationReduceRenderingWork: __il::Gc<crate::OVR::OpenVR::IVRSystem__ShouldApplicationReduceRenderingWork>,
            pub DriverDebugRequest: __il::Gc<crate::OVR::OpenVR::IVRSystem__DriverDebugRequest>,
            pub PerformFirmwareUpdate: __il::Gc<crate::OVR::OpenVR::IVRSystem__PerformFirmwareUpdate>,
            pub AcknowledgeQuit_Exiting: __il::Gc<crate::OVR::OpenVR::IVRSystem__AcknowledgeQuit_Exiting>,
            pub AcknowledgeQuit_UserPrompt: __il::Gc<crate::OVR::OpenVR::IVRSystem__AcknowledgeQuit_UserPrompt>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_AcknowledgeQuit_Exiting")]
            pub _AcknowledgeQuit_Exiting = crate::OVR::OpenVR::IVRSystem__AcknowledgeQuit_Exiting;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_AcknowledgeQuit_UserPrompt")]
            pub _AcknowledgeQuit_UserPrompt = crate::OVR::OpenVR::IVRSystem__AcknowledgeQuit_UserPrompt;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_ApplyTransform")]
            pub _ApplyTransform = crate::OVR::OpenVR::IVRSystem__ApplyTransform;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_ComputeDistortion")]
            pub _ComputeDistortion = crate::OVR::OpenVR::IVRSystem__ComputeDistortion;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_DriverDebugRequest")]
            pub _DriverDebugRequest = crate::OVR::OpenVR::IVRSystem__DriverDebugRequest;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetArrayTrackedDeviceProperty")]
            pub _GetArrayTrackedDeviceProperty = crate::OVR::OpenVR::IVRSystem__GetArrayTrackedDeviceProperty;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetBoolTrackedDeviceProperty")]
            pub _GetBoolTrackedDeviceProperty = crate::OVR::OpenVR::IVRSystem__GetBoolTrackedDeviceProperty;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetButtonIdNameFromEnum")]
            pub _GetButtonIdNameFromEnum = crate::OVR::OpenVR::IVRSystem__GetButtonIdNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetControllerAxisTypeNameFromEnum")]
            pub _GetControllerAxisTypeNameFromEnum = crate::OVR::OpenVR::IVRSystem__GetControllerAxisTypeNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetControllerRoleForTrackedDeviceIndex")]
            pub _GetControllerRoleForTrackedDeviceIndex = crate::OVR::OpenVR::IVRSystem__GetControllerRoleForTrackedDeviceIndex;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetControllerState")]
            pub _GetControllerState = crate::OVR::OpenVR::IVRSystem__GetControllerState;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetControllerStateWithPose")]
            pub _GetControllerStateWithPose = crate::OVR::OpenVR::IVRSystem__GetControllerStateWithPose;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetD3D9AdapterIndex")]
            pub _GetD3D9AdapterIndex = crate::OVR::OpenVR::IVRSystem__GetD3D9AdapterIndex;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetDXGIOutputInfo")]
            pub _GetDXGIOutputInfo = crate::OVR::OpenVR::IVRSystem__GetDXGIOutputInfo;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetDeviceToAbsoluteTrackingPose")]
            pub _GetDeviceToAbsoluteTrackingPose = crate::OVR::OpenVR::IVRSystem__GetDeviceToAbsoluteTrackingPose;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetEventTypeNameFromEnum")]
            pub _GetEventTypeNameFromEnum = crate::OVR::OpenVR::IVRSystem__GetEventTypeNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetEyeToHeadTransform")]
            pub _GetEyeToHeadTransform = crate::OVR::OpenVR::IVRSystem__GetEyeToHeadTransform;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetFloatTrackedDeviceProperty")]
            pub _GetFloatTrackedDeviceProperty = crate::OVR::OpenVR::IVRSystem__GetFloatTrackedDeviceProperty;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetHiddenAreaMesh")]
            pub _GetHiddenAreaMesh = crate::OVR::OpenVR::IVRSystem__GetHiddenAreaMesh;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetInt32TrackedDeviceProperty")]
            pub _GetInt32TrackedDeviceProperty = crate::OVR::OpenVR::IVRSystem__GetInt32TrackedDeviceProperty;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetMatrix34TrackedDeviceProperty")]
            pub _GetMatrix34TrackedDeviceProperty = crate::OVR::OpenVR::IVRSystem__GetMatrix34TrackedDeviceProperty;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetOutputDevice")]
            pub _GetOutputDevice = crate::OVR::OpenVR::IVRSystem__GetOutputDevice;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetProjectionMatrix")]
            pub _GetProjectionMatrix = crate::OVR::OpenVR::IVRSystem__GetProjectionMatrix;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetProjectionRaw")]
            pub _GetProjectionRaw = crate::OVR::OpenVR::IVRSystem__GetProjectionRaw;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetPropErrorNameFromEnum")]
            pub _GetPropErrorNameFromEnum = crate::OVR::OpenVR::IVRSystem__GetPropErrorNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetRawZeroPoseToStandingAbsoluteTrackingPose")]
            pub _GetRawZeroPoseToStandingAbsoluteTrackingPose = crate::OVR::OpenVR::IVRSystem__GetRawZeroPoseToStandingAbsoluteTrackingPose;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetRecommendedRenderTargetSize")]
            pub _GetRecommendedRenderTargetSize = crate::OVR::OpenVR::IVRSystem__GetRecommendedRenderTargetSize;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetSeatedZeroPoseToStandingAbsoluteTrackingPose")]
            pub _GetSeatedZeroPoseToStandingAbsoluteTrackingPose = crate::OVR::OpenVR::IVRSystem__GetSeatedZeroPoseToStandingAbsoluteTrackingPose;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetSortedTrackedDeviceIndicesOfClass")]
            pub _GetSortedTrackedDeviceIndicesOfClass = crate::OVR::OpenVR::IVRSystem__GetSortedTrackedDeviceIndicesOfClass;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetStringTrackedDeviceProperty")]
            pub _GetStringTrackedDeviceProperty = crate::OVR::OpenVR::IVRSystem__GetStringTrackedDeviceProperty;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetTimeSinceLastVsync")]
            pub _GetTimeSinceLastVsync = crate::OVR::OpenVR::IVRSystem__GetTimeSinceLastVsync;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetTrackedDeviceActivityLevel")]
            pub _GetTrackedDeviceActivityLevel = crate::OVR::OpenVR::IVRSystem__GetTrackedDeviceActivityLevel;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetTrackedDeviceClass")]
            pub _GetTrackedDeviceClass = crate::OVR::OpenVR::IVRSystem__GetTrackedDeviceClass;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetTrackedDeviceIndexForControllerRole")]
            pub _GetTrackedDeviceIndexForControllerRole = crate::OVR::OpenVR::IVRSystem__GetTrackedDeviceIndexForControllerRole;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_GetUint64TrackedDeviceProperty")]
            pub _GetUint64TrackedDeviceProperty = crate::OVR::OpenVR::IVRSystem__GetUint64TrackedDeviceProperty;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_IsDisplayOnDesktop")]
            pub _IsDisplayOnDesktop = crate::OVR::OpenVR::IVRSystem__IsDisplayOnDesktop;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_IsInputAvailable")]
            pub _IsInputAvailable = crate::OVR::OpenVR::IVRSystem__IsInputAvailable;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_IsSteamVRDrawingControllers")]
            pub _IsSteamVRDrawingControllers = crate::OVR::OpenVR::IVRSystem__IsSteamVRDrawingControllers;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_IsTrackedDeviceConnected")]
            pub _IsTrackedDeviceConnected = crate::OVR::OpenVR::IVRSystem__IsTrackedDeviceConnected;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_PerformFirmwareUpdate")]
            pub _PerformFirmwareUpdate = crate::OVR::OpenVR::IVRSystem__PerformFirmwareUpdate;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_PollNextEvent")]
            pub _PollNextEvent = crate::OVR::OpenVR::IVRSystem__PollNextEvent;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_PollNextEventWithPose")]
            pub _PollNextEventWithPose = crate::OVR::OpenVR::IVRSystem__PollNextEventWithPose;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_ResetSeatedZeroPose")]
            pub _ResetSeatedZeroPose = crate::OVR::OpenVR::IVRSystem__ResetSeatedZeroPose;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_SetDisplayVisibility")]
            pub _SetDisplayVisibility = crate::OVR::OpenVR::IVRSystem__SetDisplayVisibility;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_ShouldApplicationPause")]
            pub _ShouldApplicationPause = crate::OVR::OpenVR::IVRSystem__ShouldApplicationPause;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_ShouldApplicationReduceRenderingWork")]
            pub _ShouldApplicationReduceRenderingWork = crate::OVR::OpenVR::IVRSystem__ShouldApplicationReduceRenderingWork;
            #[cfg(feature = "OVR+OpenVR+IVRSystem+_TriggerHapticPulse")]
            pub _TriggerHapticPulse = crate::OVR::OpenVR::IVRSystem__TriggerHapticPulse;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_AcknowledgeQuit_Exiting")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_AcknowledgeQuit_Exiting", feature = "OVR+OpenVR+IVRSystem+_AcknowledgeQuit_Exiting")]
    class IVRSystem__AcknowledgeQuit_Exiting: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_AcknowledgeQuit_UserPrompt")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_AcknowledgeQuit_UserPrompt", feature = "OVR+OpenVR+IVRSystem+_AcknowledgeQuit_UserPrompt")]
    class IVRSystem__AcknowledgeQuit_UserPrompt: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_ApplyTransform")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_ApplyTransform", feature = "OVR+OpenVR+IVRSystem+_ApplyTransform")]
    class IVRSystem__ApplyTransform: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pOutputPose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOutputPose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pOutputPose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_ComputeDistortion")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_ComputeDistortion", feature = "OVR+OpenVR+IVRSystem+_ComputeDistortion")]
    class IVRSystem__ComputeDistortion: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eEye: crate::OVR::OpenVR::EVREye, fU: f32, fV: f32, pDistortionCoordinates: __il::ByRefMut<crate::OVR::OpenVR::DistortionCoordinates_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pDistortionCoordinates: __il::ByRefMut<crate::OVR::OpenVR::DistortionCoordinates_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(eEye: crate::OVR::OpenVR::EVREye, fU: f32, fV: f32, pDistortionCoordinates: __il::ByRefMut<crate::OVR::OpenVR::DistortionCoordinates_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_DriverDebugRequest")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_DriverDebugRequest", feature = "OVR+OpenVR+IVRSystem+_DriverDebugRequest")]
    class IVRSystem__DriverDebugRequest: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, pchRequest: __il::Gc<__il::Il2CppString>, pchResponseBuffer: __il::Gc<crate::System::Text::StringBuilder>, unResponseBufferSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(unDeviceIndex: u32, pchRequest: __il::Gc<__il::Il2CppString>, pchResponseBuffer: __il::Gc<crate::System::Text::StringBuilder>, unResponseBufferSize: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetArrayTrackedDeviceProperty")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetArrayTrackedDeviceProperty", feature = "OVR+OpenVR+IVRSystem+_GetArrayTrackedDeviceProperty")]
    class IVRSystem__GetArrayTrackedDeviceProperty: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, propType: u32, pBuffer: crate::System::IntPtr, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, propType: u32, pBuffer: crate::System::IntPtr, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetBoolTrackedDeviceProperty")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetBoolTrackedDeviceProperty", feature = "OVR+OpenVR+IVRSystem+_GetBoolTrackedDeviceProperty")]
    class IVRSystem__GetBoolTrackedDeviceProperty: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetButtonIdNameFromEnum")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetButtonIdNameFromEnum", feature = "OVR+OpenVR+IVRSystem+_GetButtonIdNameFromEnum")]
    class IVRSystem__GetButtonIdNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eButtonId: crate::OVR::OpenVR::EVRButtonId, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(eButtonId: crate::OVR::OpenVR::EVRButtonId) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetControllerAxisTypeNameFromEnum")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetControllerAxisTypeNameFromEnum", feature = "OVR+OpenVR+IVRSystem+_GetControllerAxisTypeNameFromEnum")]
    class IVRSystem__GetControllerAxisTypeNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eAxisType: crate::OVR::OpenVR::EVRControllerAxisType, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(eAxisType: crate::OVR::OpenVR::EVRControllerAxisType) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetControllerRoleForTrackedDeviceIndex")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetControllerRoleForTrackedDeviceIndex", feature = "OVR+OpenVR+IVRSystem+_GetControllerRoleForTrackedDeviceIndex")]
    class IVRSystem__GetControllerRoleForTrackedDeviceIndex: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::ETrackedControllerRole;
            virtual(13) fn Invoke(unDeviceIndex: u32) -> crate::OVR::OpenVR::ETrackedControllerRole;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetControllerState")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetControllerState", feature = "OVR+OpenVR+IVRSystem+_GetControllerState")]
    class IVRSystem__GetControllerState: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, unControllerStateSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, unControllerStateSize: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetControllerStateWithPose")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetControllerStateWithPose", feature = "OVR+OpenVR+IVRSystem+_GetControllerStateWithPose")]
    class IVRSystem__GetControllerStateWithPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, unControllerStateSize: u32, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, unControllerStateSize: u32, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetD3D9AdapterIndex")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetD3D9AdapterIndex", feature = "OVR+OpenVR+IVRSystem+_GetD3D9AdapterIndex")]
    class IVRSystem__GetD3D9AdapterIndex: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke() -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetDXGIOutputInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetDXGIOutputInfo", feature = "OVR+OpenVR+IVRSystem+_GetDXGIOutputInfo")]
    class IVRSystem__GetDXGIOutputInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pnAdapterIndex: __il::ByRefMut<i32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pnAdapterIndex: __il::ByRefMut<i32>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pnAdapterIndex: __il::ByRefMut<i32>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetDeviceToAbsoluteTrackingPose")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetDeviceToAbsoluteTrackingPose", feature = "OVR+OpenVR+IVRSystem+_GetDeviceToAbsoluteTrackingPose")]
    class IVRSystem__GetDeviceToAbsoluteTrackingPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, fPredictedSecondsToPhotonsFromNow: f32, pTrackedDevicePoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unTrackedDevicePoseArrayCount: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, fPredictedSecondsToPhotonsFromNow: f32, pTrackedDevicePoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>, unTrackedDevicePoseArrayCount: u32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetEventTypeNameFromEnum")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetEventTypeNameFromEnum", feature = "OVR+OpenVR+IVRSystem+_GetEventTypeNameFromEnum")]
    class IVRSystem__GetEventTypeNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eType: crate::OVR::OpenVR::EVREventType, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(eType: crate::OVR::OpenVR::EVREventType) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetEyeToHeadTransform")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetEyeToHeadTransform", feature = "OVR+OpenVR+IVRSystem+_GetEyeToHeadTransform")]
    class IVRSystem__GetEyeToHeadTransform: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eEye: crate::OVR::OpenVR::EVREye, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::HmdMatrix34_t;
            virtual(13) fn Invoke(eEye: crate::OVR::OpenVR::EVREye) -> crate::OVR::OpenVR::HmdMatrix34_t;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetFloatTrackedDeviceProperty")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetFloatTrackedDeviceProperty", feature = "OVR+OpenVR+IVRSystem+_GetFloatTrackedDeviceProperty")]
    class IVRSystem__GetFloatTrackedDeviceProperty: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, result: __il::Gc<crate::System::IAsyncResult>) -> f32;
            virtual(13) fn Invoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> f32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetHiddenAreaMesh")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetHiddenAreaMesh", feature = "OVR+OpenVR+IVRSystem+_GetHiddenAreaMesh")]
    class IVRSystem__GetHiddenAreaMesh: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eEye: crate::OVR::OpenVR::EVREye, _cordl_type: crate::OVR::OpenVR::EHiddenAreaMeshType, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::HiddenAreaMesh_t;
            virtual(13) fn Invoke(eEye: crate::OVR::OpenVR::EVREye, _cordl_type: crate::OVR::OpenVR::EHiddenAreaMeshType) -> crate::OVR::OpenVR::HiddenAreaMesh_t;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetInt32TrackedDeviceProperty")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetInt32TrackedDeviceProperty", feature = "OVR+OpenVR+IVRSystem+_GetInt32TrackedDeviceProperty")]
    class IVRSystem__GetInt32TrackedDeviceProperty: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetMatrix34TrackedDeviceProperty")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetMatrix34TrackedDeviceProperty", feature = "OVR+OpenVR+IVRSystem+_GetMatrix34TrackedDeviceProperty")]
    class IVRSystem__GetMatrix34TrackedDeviceProperty: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::HmdMatrix34_t;
            virtual(13) fn Invoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> crate::OVR::OpenVR::HmdMatrix34_t;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetOutputDevice")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetOutputDevice", feature = "OVR+OpenVR+IVRSystem+_GetOutputDevice")]
    class IVRSystem__GetOutputDevice: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pnDevice: __il::ByRefMut<u64>, textureType: crate::OVR::OpenVR::ETextureType, pInstance: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pnDevice: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pnDevice: __il::ByRefMut<u64>, textureType: crate::OVR::OpenVR::ETextureType, pInstance: crate::System::IntPtr);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetProjectionMatrix")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetProjectionMatrix", feature = "OVR+OpenVR+IVRSystem+_GetProjectionMatrix")]
    class IVRSystem__GetProjectionMatrix: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eEye: crate::OVR::OpenVR::EVREye, fNearZ: f32, fFarZ: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::HmdMatrix44_t;
            virtual(13) fn Invoke(eEye: crate::OVR::OpenVR::EVREye, fNearZ: f32, fFarZ: f32) -> crate::OVR::OpenVR::HmdMatrix44_t;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetProjectionRaw")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetProjectionRaw", feature = "OVR+OpenVR+IVRSystem+_GetProjectionRaw")]
    class IVRSystem__GetProjectionRaw: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eEye: crate::OVR::OpenVR::EVREye, pfLeft: __il::ByRefMut<f32>, pfRight: __il::ByRefMut<f32>, pfTop: __il::ByRefMut<f32>, pfBottom: __il::ByRefMut<f32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pfLeft: __il::ByRefMut<f32>, pfRight: __il::ByRefMut<f32>, pfTop: __il::ByRefMut<f32>, pfBottom: __il::ByRefMut<f32>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(eEye: crate::OVR::OpenVR::EVREye, pfLeft: __il::ByRefMut<f32>, pfRight: __il::ByRefMut<f32>, pfTop: __il::ByRefMut<f32>, pfBottom: __il::ByRefMut<f32>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetPropErrorNameFromEnum")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetPropErrorNameFromEnum", feature = "OVR+OpenVR+IVRSystem+_GetPropErrorNameFromEnum")]
    class IVRSystem__GetPropErrorNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(error: crate::OVR::OpenVR::ETrackedPropertyError, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(error: crate::OVR::OpenVR::ETrackedPropertyError) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetRawZeroPoseToStandingAbsoluteTrackingPose")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetRawZeroPoseToStandingAbsoluteTrackingPose", feature = "OVR+OpenVR+IVRSystem+_GetRawZeroPoseToStandingAbsoluteTrackingPose")]
    class IVRSystem__GetRawZeroPoseToStandingAbsoluteTrackingPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::HmdMatrix34_t;
            virtual(13) fn Invoke() -> crate::OVR::OpenVR::HmdMatrix34_t;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetRecommendedRenderTargetSize")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetRecommendedRenderTargetSize", feature = "OVR+OpenVR+IVRSystem+_GetRecommendedRenderTargetSize")]
    class IVRSystem__GetRecommendedRenderTargetSize: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetSeatedZeroPoseToStandingAbsoluteTrackingPose"
)]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetSeatedZeroPoseToStandingAbsoluteTrackingPose", feature = "OVR+OpenVR+IVRSystem+_GetSeatedZeroPoseToStandingAbsoluteTrackingPose")]
    class IVRSystem__GetSeatedZeroPoseToStandingAbsoluteTrackingPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::HmdMatrix34_t;
            virtual(13) fn Invoke() -> crate::OVR::OpenVR::HmdMatrix34_t;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetSortedTrackedDeviceIndicesOfClass")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetSortedTrackedDeviceIndicesOfClass", feature = "OVR+OpenVR+IVRSystem+_GetSortedTrackedDeviceIndicesOfClass")]
    class IVRSystem__GetSortedTrackedDeviceIndicesOfClass: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eTrackedDeviceClass: crate::OVR::OpenVR::ETrackedDeviceClass, punTrackedDeviceIndexArray: __il::Gc<__il::Il2CppArray<u32>>, unTrackedDeviceIndexArrayCount: u32, unRelativeToTrackedDeviceIndex: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(eTrackedDeviceClass: crate::OVR::OpenVR::ETrackedDeviceClass, punTrackedDeviceIndexArray: __il::Gc<__il::Il2CppArray<u32>>, unTrackedDeviceIndexArrayCount: u32, unRelativeToTrackedDeviceIndex: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetStringTrackedDeviceProperty")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetStringTrackedDeviceProperty", feature = "OVR+OpenVR+IVRSystem+_GetStringTrackedDeviceProperty")]
    class IVRSystem__GetStringTrackedDeviceProperty: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetTimeSinceLastVsync")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetTimeSinceLastVsync", feature = "OVR+OpenVR+IVRSystem+_GetTimeSinceLastVsync")]
    class IVRSystem__GetTimeSinceLastVsync: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pfSecondsSinceLastVsync: __il::ByRefMut<f32>, pulFrameCounter: __il::ByRefMut<u64>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pfSecondsSinceLastVsync: __il::ByRefMut<f32>, pulFrameCounter: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pfSecondsSinceLastVsync: __il::ByRefMut<f32>, pulFrameCounter: __il::ByRefMut<u64>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetTrackedDeviceActivityLevel")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetTrackedDeviceActivityLevel", feature = "OVR+OpenVR+IVRSystem+_GetTrackedDeviceActivityLevel")]
    class IVRSystem__GetTrackedDeviceActivityLevel: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceId: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EDeviceActivityLevel;
            virtual(13) fn Invoke(unDeviceId: u32) -> crate::OVR::OpenVR::EDeviceActivityLevel;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetTrackedDeviceClass")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetTrackedDeviceClass", feature = "OVR+OpenVR+IVRSystem+_GetTrackedDeviceClass")]
    class IVRSystem__GetTrackedDeviceClass: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::ETrackedDeviceClass;
            virtual(13) fn Invoke(unDeviceIndex: u32) -> crate::OVR::OpenVR::ETrackedDeviceClass;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetTrackedDeviceIndexForControllerRole")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetTrackedDeviceIndexForControllerRole", feature = "OVR+OpenVR+IVRSystem+_GetTrackedDeviceIndexForControllerRole")]
    class IVRSystem__GetTrackedDeviceIndexForControllerRole: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceType: crate::OVR::OpenVR::ETrackedControllerRole, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(unDeviceType: crate::OVR::OpenVR::ETrackedControllerRole) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_GetUint64TrackedDeviceProperty")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_GetUint64TrackedDeviceProperty", feature = "OVR+OpenVR+IVRSystem+_GetUint64TrackedDeviceProperty")]
    class IVRSystem__GetUint64TrackedDeviceProperty: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>, result: __il::Gc<crate::System::IAsyncResult>) -> u64;
            virtual(13) fn Invoke(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> u64;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_IsDisplayOnDesktop")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_IsDisplayOnDesktop", feature = "OVR+OpenVR+IVRSystem+_IsDisplayOnDesktop")]
    class IVRSystem__IsDisplayOnDesktop: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_IsInputAvailable")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_IsInputAvailable", feature = "OVR+OpenVR+IVRSystem+_IsInputAvailable")]
    class IVRSystem__IsInputAvailable: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_IsSteamVRDrawingControllers")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_IsSteamVRDrawingControllers", feature = "OVR+OpenVR+IVRSystem+_IsSteamVRDrawingControllers")]
    class IVRSystem__IsSteamVRDrawingControllers: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_IsTrackedDeviceConnected")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_IsTrackedDeviceConnected", feature = "OVR+OpenVR+IVRSystem+_IsTrackedDeviceConnected")]
    class IVRSystem__IsTrackedDeviceConnected: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(unDeviceIndex: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_PerformFirmwareUpdate")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_PerformFirmwareUpdate", feature = "OVR+OpenVR+IVRSystem+_PerformFirmwareUpdate")]
    class IVRSystem__PerformFirmwareUpdate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unDeviceIndex: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRFirmwareError;
            virtual(13) fn Invoke(unDeviceIndex: u32) -> crate::OVR::OpenVR::EVRFirmwareError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_PollNextEvent")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_PollNextEvent", feature = "OVR+OpenVR+IVRSystem+_PollNextEvent")]
    class IVRSystem__PollNextEvent: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, uncbVREvent: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, uncbVREvent: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_PollNextEventWithPose")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_PollNextEventWithPose", feature = "OVR+OpenVR+IVRSystem+_PollNextEventWithPose")]
    class IVRSystem__PollNextEventWithPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, uncbVREvent: u32, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, uncbVREvent: u32, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_ResetSeatedZeroPose")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_ResetSeatedZeroPose", feature = "OVR+OpenVR+IVRSystem+_ResetSeatedZeroPose")]
    class IVRSystem__ResetSeatedZeroPose: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_SetDisplayVisibility")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_SetDisplayVisibility", feature = "OVR+OpenVR+IVRSystem+_SetDisplayVisibility")]
    class IVRSystem__SetDisplayVisibility: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(bIsVisibleOnDesktop: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(bIsVisibleOnDesktop: bool) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_ShouldApplicationPause")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_ShouldApplicationPause", feature = "OVR+OpenVR+IVRSystem+_ShouldApplicationPause")]
    class IVRSystem__ShouldApplicationPause: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_ShouldApplicationReduceRenderingWork")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_ShouldApplicationReduceRenderingWork", feature = "OVR+OpenVR+IVRSystem+_ShouldApplicationReduceRenderingWork")]
    class IVRSystem__ShouldApplicationReduceRenderingWork: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRSystem+_TriggerHapticPulse")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRSystem/_TriggerHapticPulse", feature = "OVR+OpenVR+IVRSystem+_TriggerHapticPulse")]
    class IVRSystem__TriggerHapticPulse: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unControllerDeviceIndex: u32, unAxisId: u32, usDurationMicroSec: u16, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(unControllerDeviceIndex: u32, unAxisId: u32, usDurationMicroSec: u16);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
