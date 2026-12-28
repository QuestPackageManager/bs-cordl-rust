use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSystem")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSystem", feature = "OVR+OpenVR+CVRSystem")]
    class CVRSystem: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRSystem,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+CVRSystem+GetControllerStateUnion")]
            pub GetControllerStateUnion = crate::OVR::OpenVR::CVRSystem_GetControllerStateUnion;
            #[cfg(feature = "OVR+OpenVR+CVRSystem+GetControllerStateWithPoseUnion")]
            pub GetControllerStateWithPoseUnion = crate::OVR::OpenVR::CVRSystem_GetControllerStateWithPoseUnion;
            #[cfg(feature = "OVR+OpenVR+CVRSystem+PollNextEventUnion")]
            pub PollNextEventUnion = crate::OVR::OpenVR::CVRSystem_PollNextEventUnion;
            #[cfg(feature = "OVR+OpenVR+CVRSystem+_GetControllerStatePacked")]
            pub _GetControllerStatePacked = crate::OVR::OpenVR::CVRSystem__GetControllerStatePacked;
            #[cfg(feature = "OVR+OpenVR+CVRSystem+_GetControllerStateWithPosePacked")]
            pub _GetControllerStateWithPosePacked = crate::OVR::OpenVR::CVRSystem__GetControllerStateWithPosePacked;
            #[cfg(feature = "OVR+OpenVR+CVRSystem+_PollNextEventPacked")]
            pub _PollNextEventPacked = crate::OVR::OpenVR::CVRSystem__PollNextEventPacked;
        }
        methods {
            inst fn AcknowledgeQuit_Exiting();
            inst fn AcknowledgeQuit_UserPrompt();
            inst fn ApplyTransform(pOutputPose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, pTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>);
            inst fn ComputeDistortion(eEye: crate::OVR::OpenVR::EVREye, fU: f32, fV: f32, pDistortionCoordinates: __il::ByRefMut<crate::OVR::OpenVR::DistortionCoordinates_t>) -> bool;
            inst fn DriverDebugRequest(unDeviceIndex: u32, pchRequest: __il::Gc<__il::Il2CppString>, pchResponseBuffer: __il::Gc<crate::System::Text::StringBuilder>, unResponseBufferSize: u32) -> u32;
            inst fn GetArrayTrackedDeviceProperty(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, propType: u32, pBuffer: crate::System::IntPtr, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> u32;
            inst fn GetBoolTrackedDeviceProperty(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> bool;
            inst fn GetButtonIdNameFromEnum(eButtonId: crate::OVR::OpenVR::EVRButtonId) -> __il::Gc<__il::Il2CppString>;
            inst fn GetControllerAxisTypeNameFromEnum(eAxisType: crate::OVR::OpenVR::EVRControllerAxisType) -> __il::Gc<__il::Il2CppString>;
            inst fn GetControllerRoleForTrackedDeviceIndex(unDeviceIndex: u32) -> crate::OVR::OpenVR::ETrackedControllerRole;
            inst fn GetControllerState(unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, unControllerStateSize: u32) -> bool;
            inst fn GetControllerStateWithPose(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t>, unControllerStateSize: u32, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>) -> bool;
            inst fn GetD3D9AdapterIndex() -> i32;
            inst fn GetDXGIOutputInfo(pnAdapterIndex: __il::ByRefMut<i32>);
            inst fn GetDeviceToAbsoluteTrackingPose(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, fPredictedSecondsToPhotonsFromNow: f32, pTrackedDevicePoseArray: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::TrackedDevicePose_t>>);
            inst fn GetEventTypeNameFromEnum(eType: crate::OVR::OpenVR::EVREventType) -> __il::Gc<__il::Il2CppString>;
            inst fn GetEyeToHeadTransform(eEye: crate::OVR::OpenVR::EVREye) -> crate::OVR::OpenVR::HmdMatrix34_t;
            inst fn GetFloatTrackedDeviceProperty(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> f32;
            inst fn GetHiddenAreaMesh(eEye: crate::OVR::OpenVR::EVREye, _cordl_type: crate::OVR::OpenVR::EHiddenAreaMeshType) -> crate::OVR::OpenVR::HiddenAreaMesh_t;
            inst fn GetInt32TrackedDeviceProperty(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> i32;
            inst fn GetMatrix34TrackedDeviceProperty(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> crate::OVR::OpenVR::HmdMatrix34_t;
            inst fn GetOutputDevice(pnDevice: __il::ByRefMut<u64>, textureType: crate::OVR::OpenVR::ETextureType, pInstance: crate::System::IntPtr);
            inst fn GetProjectionMatrix(eEye: crate::OVR::OpenVR::EVREye, fNearZ: f32, fFarZ: f32) -> crate::OVR::OpenVR::HmdMatrix44_t;
            inst fn GetProjectionRaw(eEye: crate::OVR::OpenVR::EVREye, pfLeft: __il::ByRefMut<f32>, pfRight: __il::ByRefMut<f32>, pfTop: __il::ByRefMut<f32>, pfBottom: __il::ByRefMut<f32>);
            inst fn GetPropErrorNameFromEnum(error: crate::OVR::OpenVR::ETrackedPropertyError) -> __il::Gc<__il::Il2CppString>;
            inst fn GetRawZeroPoseToStandingAbsoluteTrackingPose() -> crate::OVR::OpenVR::HmdMatrix34_t;
            inst fn GetRecommendedRenderTargetSize(pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>);
            inst fn GetSeatedZeroPoseToStandingAbsoluteTrackingPose() -> crate::OVR::OpenVR::HmdMatrix34_t;
            inst fn GetSortedTrackedDeviceIndicesOfClass(eTrackedDeviceClass: crate::OVR::OpenVR::ETrackedDeviceClass, punTrackedDeviceIndexArray: __il::Gc<__il::Il2CppArray<u32>>, unRelativeToTrackedDeviceIndex: u32) -> u32;
            inst fn GetStringTrackedDeviceProperty(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> u32;
            inst fn GetTimeSinceLastVsync(pfSecondsSinceLastVsync: __il::ByRefMut<f32>, pulFrameCounter: __il::ByRefMut<u64>) -> bool;
            inst fn GetTrackedDeviceActivityLevel(unDeviceId: u32) -> crate::OVR::OpenVR::EDeviceActivityLevel;
            inst fn GetTrackedDeviceClass(unDeviceIndex: u32) -> crate::OVR::OpenVR::ETrackedDeviceClass;
            inst fn GetTrackedDeviceIndexForControllerRole(unDeviceType: crate::OVR::OpenVR::ETrackedControllerRole) -> u32;
            inst fn GetUint64TrackedDeviceProperty(unDeviceIndex: u32, prop: crate::OVR::OpenVR::ETrackedDeviceProperty, pError: __il::ByRefMut<crate::OVR::OpenVR::ETrackedPropertyError>) -> u64;
            inst fn IsDisplayOnDesktop() -> bool;
            inst fn IsInputAvailable() -> bool;
            inst fn IsSteamVRDrawingControllers() -> bool;
            inst fn IsTrackedDeviceConnected(unDeviceIndex: u32) -> bool;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn PerformFirmwareUpdate(unDeviceIndex: u32) -> crate::OVR::OpenVR::EVRFirmwareError;
            inst fn PollNextEvent(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, uncbVREvent: u32) -> bool;
            inst fn PollNextEventWithPose(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, uncbVREvent: u32, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>) -> bool;
            inst fn ResetSeatedZeroPose();
            inst fn SetDisplayVisibility(bIsVisibleOnDesktop: bool) -> bool;
            inst fn ShouldApplicationPause() -> bool;
            inst fn ShouldApplicationReduceRenderingWork() -> bool;
            inst fn TriggerHapticPulse(unControllerDeviceIndex: u32, unAxisId: u32, usDurationMicroSec: u16);
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSystem+GetControllerStateUnion")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSystem/GetControllerStateUnion", feature = "OVR+OpenVR+CVRSystem+GetControllerStateUnion")]
    struct CVRSystem_GetControllerStateUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            unsafe fn pGetControllerState, set_pGetControllerState: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetControllerState> = 0x0;
            unsafe fn pGetControllerStatePacked, set_pGetControllerStatePacked: __il::Gc<crate::OVR::OpenVR::CVRSystem__GetControllerStatePacked> = 0x0;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSystem+GetControllerStateWithPoseUnion")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSystem/GetControllerStateWithPoseUnion", feature = "OVR+OpenVR+CVRSystem+GetControllerStateWithPoseUnion")]
    struct CVRSystem_GetControllerStateWithPoseUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            unsafe fn pGetControllerStateWithPose, set_pGetControllerStateWithPose: __il::Gc<crate::OVR::OpenVR::IVRSystem__GetControllerStateWithPose> = 0x0;
            unsafe fn pGetControllerStateWithPosePacked, set_pGetControllerStateWithPosePacked: __il::Gc<crate::OVR::OpenVR::CVRSystem__GetControllerStateWithPosePacked> = 0x0;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSystem+PollNextEventUnion")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSystem/PollNextEventUnion", feature = "OVR+OpenVR+CVRSystem+PollNextEventUnion")]
    struct CVRSystem_PollNextEventUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            unsafe fn pPollNextEvent, set_pPollNextEvent: __il::Gc<crate::OVR::OpenVR::IVRSystem__PollNextEvent> = 0x0;
            unsafe fn pPollNextEventPacked, set_pPollNextEventPacked: __il::Gc<crate::OVR::OpenVR::CVRSystem__PollNextEventPacked> = 0x0;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSystem+_GetControllerStatePacked")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSystem/_GetControllerStatePacked", feature = "OVR+OpenVR+CVRSystem+_GetControllerStatePacked")]
    class CVRSystem__GetControllerStatePacked: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t_Packed>, unControllerStateSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t_Packed>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t_Packed>, unControllerStateSize: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSystem+_GetControllerStateWithPosePacked")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSystem/_GetControllerStateWithPosePacked", feature = "OVR+OpenVR+CVRSystem+_GetControllerStateWithPosePacked")]
    class CVRSystem__GetControllerStateWithPosePacked: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t_Packed>, unControllerStateSize: u32, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t_Packed>, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(eOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, unControllerDeviceIndex: u32, pControllerState: __il::ByRefMut<crate::OVR::OpenVR::VRControllerState_t_Packed>, unControllerStateSize: u32, pTrackedDevicePose: __il::ByRefMut<crate::OVR::OpenVR::TrackedDevicePose_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSystem+_PollNextEventPacked")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSystem/_PollNextEventPacked", feature = "OVR+OpenVR+CVRSystem+_PollNextEventPacked")]
    class CVRSystem__PollNextEventPacked: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t_Packed>, uncbVREvent: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t_Packed>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t_Packed>, uncbVREvent: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
