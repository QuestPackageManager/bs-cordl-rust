use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVROverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVROverlay", feature = "OVR+OpenVR+CVROverlay")]
    class CVROverlay: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVROverlay,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+CVROverlay+PollNextOverlayEventUnion")]
            pub PollNextOverlayEventUnion = crate::OVR::OpenVR::CVROverlay_PollNextOverlayEventUnion;
            #[cfg(feature = "OVR+OpenVR+CVROverlay+_PollNextOverlayEventPacked")]
            pub _PollNextOverlayEventPacked = crate::OVR::OpenVR::CVROverlay__PollNextOverlayEventPacked;
        }
        methods {
            inst fn ClearOverlayTexture(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn CloseMessageOverlay();
            inst fn ComputeOverlayIntersection(ulOverlayHandle: u64, pParams: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionParams_t>, pResults: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionResults_t>) -> bool;
            inst fn CreateDashboardOverlay(pchOverlayKey: __il::Gc<__il::Il2CppString>, pchOverlayFriendlyName: __il::Gc<__il::Il2CppString>, pMainHandle: __il::ByRefMut<u64>, pThumbnailHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn CreateOverlay(pchOverlayKey: __il::Gc<__il::Il2CppString>, pchOverlayName: __il::Gc<__il::Il2CppString>, pOverlayHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn DestroyOverlay(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn FindOverlay(pchOverlayKey: __il::Gc<__il::Il2CppString>, pOverlayHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetDashboardOverlaySceneProcess(ulOverlayHandle: u64, punProcessId: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetGamepadFocusOverlay() -> u64;
            inst fn GetHighQualityOverlay() -> u64;
            inst fn GetKeyboardText(pchText: __il::Gc<crate::System::Text::StringBuilder>, cchText: u32) -> u32;
            inst fn GetOverlayAlpha(ulOverlayHandle: u64, pfAlpha: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayAutoCurveDistanceRangeInMeters(ulOverlayHandle: u64, pfMinDistanceInMeters: __il::ByRefMut<f32>, pfMaxDistanceInMeters: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayColor(ulOverlayHandle: u64, pfRed: __il::ByRefMut<f32>, pfGreen: __il::ByRefMut<f32>, pfBlue: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayDualAnalogTransform(ulOverlay: u64, eWhich: crate::OVR::OpenVR::EDualAnalogWhich, pvCenter: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, pfRadius: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayErrorNameFromEnum(error: crate::OVR::OpenVR::EVROverlayError) -> __il::Gc<__il::Il2CppString>;
            inst fn GetOverlayFlag(ulOverlayHandle: u64, eOverlayFlag: crate::OVR::OpenVR::VROverlayFlags, pbEnabled: __il::ByRefMut<bool>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayFlags(ulOverlayHandle: u64, pFlags: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayImageData(ulOverlayHandle: u64, pvBuffer: crate::System::IntPtr, unBufferSize: u32, punWidth: __il::ByRefMut<u32>, punHeight: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayInputMethod(ulOverlayHandle: u64, peInputMethod: __il::ByRefMut<crate::OVR::OpenVR::VROverlayInputMethod>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayKey(ulOverlayHandle: u64, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>) -> u32;
            inst fn GetOverlayMouseScale(ulOverlayHandle: u64, pvecMouseScale: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayName(ulOverlayHandle: u64, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>) -> u32;
            inst fn GetOverlayRenderModel(ulOverlayHandle: u64, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>) -> u32;
            inst fn GetOverlayRenderingPid(ulOverlayHandle: u64) -> u32;
            inst fn GetOverlaySortOrder(ulOverlayHandle: u64, punSortOrder: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTexelAspect(ulOverlayHandle: u64, pfTexelAspect: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTexture(ulOverlayHandle: u64, pNativeTextureHandle: __il::ByRefMut<crate::System::IntPtr>, pNativeTextureRef: crate::System::IntPtr, pWidth: __il::ByRefMut<u32>, pHeight: __il::ByRefMut<u32>, pNativeFormat: __il::ByRefMut<u32>, pAPIType: __il::ByRefMut<crate::OVR::OpenVR::ETextureType>, pColorSpace: __il::ByRefMut<crate::OVR::OpenVR::EColorSpace>, pTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTextureBounds(ulOverlayHandle: u64, pOverlayTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTextureColorSpace(ulOverlayHandle: u64, peTextureColorSpace: __il::ByRefMut<crate::OVR::OpenVR::EColorSpace>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTextureSize(ulOverlayHandle: u64, pWidth: __il::ByRefMut<u32>, pHeight: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTransformAbsolute(ulOverlayHandle: u64, peTrackingOrigin: __il::ByRefMut<crate::OVR::OpenVR::ETrackingUniverseOrigin>, pmatTrackingOriginToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTransformOverlayRelative(ulOverlayHandle: u64, ulOverlayHandleParent: __il::ByRefMut<u64>, pmatParentOverlayToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTransformTrackedDeviceComponent(ulOverlayHandle: u64, punDeviceIndex: __il::ByRefMut<u32>, pchComponentName: __il::Gc<crate::System::Text::StringBuilder>, unComponentNameSize: u32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTransformTrackedDeviceRelative(ulOverlayHandle: u64, punTrackedDevice: __il::ByRefMut<u32>, pmatTrackedDeviceToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayTransformType(ulOverlayHandle: u64, peTransformType: __il::ByRefMut<crate::OVR::OpenVR::VROverlayTransformType>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetOverlayWidthInMeters(ulOverlayHandle: u64, pfWidthInMeters: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn GetPrimaryDashboardDevice() -> u32;
            inst fn GetTransformForOverlayCoordinates(ulOverlayHandle: u64, eTrackingOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, coordinatesInOverlay: crate::OVR::OpenVR::HmdVector2_t, pmatTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn HideKeyboard();
            inst fn HideOverlay(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn IsActiveDashboardOverlay(ulOverlayHandle: u64) -> bool;
            inst fn IsDashboardVisible() -> bool;
            inst fn IsHoverTargetOverlay(ulOverlayHandle: u64) -> bool;
            inst fn IsOverlayVisible(ulOverlayHandle: u64) -> bool;
            inst fn MoveGamepadFocusToNeighbor(eDirection: crate::OVR::OpenVR::EOverlayDirection, ulFrom: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn PollNextOverlayEvent(ulOverlayHandle: u64, pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, uncbVREvent: u32) -> bool;
            inst fn ReleaseNativeOverlayHandle(ulOverlayHandle: u64, pNativeTextureHandle: crate::System::IntPtr) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetDashboardOverlaySceneProcess(ulOverlayHandle: u64, unProcessId: u32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetGamepadFocusOverlay(ulNewFocusOverlay: u64) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetHighQualityOverlay(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetKeyboardPositionForOverlay(ulOverlayHandle: u64, avoidRect: crate::OVR::OpenVR::HmdRect2_t);
            inst fn SetKeyboardTransformAbsolute(eTrackingOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pmatTrackingOriginToKeyboardTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>);
            inst fn SetOverlayAlpha(ulOverlayHandle: u64, fAlpha: f32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayAutoCurveDistanceRangeInMeters(ulOverlayHandle: u64, fMinDistanceInMeters: f32, fMaxDistanceInMeters: f32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayColor(ulOverlayHandle: u64, fRed: f32, fGreen: f32, fBlue: f32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayDualAnalogTransform(ulOverlay: u64, eWhich: crate::OVR::OpenVR::EDualAnalogWhich, vCenter: crate::System::IntPtr, fRadius: f32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayFlag(ulOverlayHandle: u64, eOverlayFlag: crate::OVR::OpenVR::VROverlayFlags, bEnabled: bool) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayFromFile(ulOverlayHandle: u64, pchFilePath: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayInputMethod(ulOverlayHandle: u64, eInputMethod: crate::OVR::OpenVR::VROverlayInputMethod) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayIntersectionMask(ulOverlayHandle: u64, pMaskPrimitives: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t>, unNumMaskPrimitives: u32, unPrimitiveSize: u32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayMouseScale(ulOverlayHandle: u64, pvecMouseScale: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayName(ulOverlayHandle: u64, pchName: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayNeighbor(eDirection: crate::OVR::OpenVR::EOverlayDirection, ulFrom: u64, ulTo: u64) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayRaw(ulOverlayHandle: u64, pvBuffer: crate::System::IntPtr, unWidth: u32, unHeight: u32, unDepth: u32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayRenderModel(ulOverlayHandle: u64, pchRenderModel: __il::Gc<__il::Il2CppString>, pColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayRenderingPid(ulOverlayHandle: u64, unPID: u32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlaySortOrder(ulOverlayHandle: u64, unSortOrder: u32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayTexelAspect(ulOverlayHandle: u64, fTexelAspect: f32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayTexture(ulOverlayHandle: u64, pTexture: __il::ByRefMut<crate::OVR::OpenVR::Texture_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayTextureBounds(ulOverlayHandle: u64, pOverlayTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayTextureColorSpace(ulOverlayHandle: u64, eTextureColorSpace: crate::OVR::OpenVR::EColorSpace) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayTransformAbsolute(ulOverlayHandle: u64, eTrackingOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pmatTrackingOriginToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayTransformOverlayRelative(ulOverlayHandle: u64, ulOverlayHandleParent: u64, pmatParentOverlayToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayTransformTrackedDeviceComponent(ulOverlayHandle: u64, unDeviceIndex: u32, pchComponentName: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayTransformTrackedDeviceRelative(ulOverlayHandle: u64, unTrackedDevice: u32, pmatTrackedDeviceToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn SetOverlayWidthInMeters(ulOverlayHandle: u64, fWidthInMeters: f32) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn ShowDashboard(pchOverlayToShow: __il::Gc<__il::Il2CppString>);
            inst fn ShowKeyboard(eInputMode: i32, eLineInputMode: i32, pchDescription: __il::Gc<__il::Il2CppString>, unCharMax: u32, pchExistingText: __il::Gc<__il::Il2CppString>, bUseMinimalMode: bool, uUserValue: u64) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn ShowKeyboardForOverlay(ulOverlayHandle: u64, eInputMode: i32, eLineInputMode: i32, pchDescription: __il::Gc<__il::Il2CppString>, unCharMax: u32, pchExistingText: __il::Gc<__il::Il2CppString>, bUseMinimalMode: bool, uUserValue: u64) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn ShowMessageOverlay(pchText: __il::Gc<__il::Il2CppString>, pchCaption: __il::Gc<__il::Il2CppString>, pchButton0Text: __il::Gc<__il::Il2CppString>, pchButton1Text: __il::Gc<__il::Il2CppString>, pchButton2Text: __il::Gc<__il::Il2CppString>, pchButton3Text: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::VRMessageOverlayResponse;
            inst fn ShowOverlay(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVROverlay+PollNextOverlayEventUnion")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVROverlay/PollNextOverlayEventUnion", feature = "OVR+OpenVR+CVROverlay+PollNextOverlayEventUnion")]
    struct CVROverlay_PollNextOverlayEventUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            unsafe fn pPollNextOverlayEvent, set_pPollNextOverlayEvent: __il::Gc<crate::OVR::OpenVR::IVROverlay__PollNextOverlayEvent> = 0x0;
            unsafe fn pPollNextOverlayEventPacked, set_pPollNextOverlayEventPacked: __il::Gc<crate::OVR::OpenVR::CVROverlay__PollNextOverlayEventPacked> = 0x0;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+CVROverlay+_PollNextOverlayEventPacked")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVROverlay/_PollNextOverlayEventPacked", feature = "OVR+OpenVR+CVROverlay+_PollNextOverlayEventPacked")]
    class CVROverlay__PollNextOverlayEventPacked: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t_Packed>, uncbVREvent: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t_Packed>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t_Packed>, uncbVREvent: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
