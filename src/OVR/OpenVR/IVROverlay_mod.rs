use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay", feature = "OVR+OpenVR+IVROverlay")]
    struct IVROverlay {
        fields {
            pub FindOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__FindOverlay>,
            pub CreateOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__CreateOverlay>,
            pub DestroyOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__DestroyOverlay>,
            pub SetHighQualityOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetHighQualityOverlay>,
            pub GetHighQualityOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetHighQualityOverlay>,
            pub GetOverlayKey: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayKey>,
            pub GetOverlayName: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayName>,
            pub SetOverlayName: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayName>,
            pub GetOverlayImageData: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayImageData>,
            pub GetOverlayErrorNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayErrorNameFromEnum>,
            pub SetOverlayRenderingPid: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayRenderingPid>,
            pub GetOverlayRenderingPid: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayRenderingPid>,
            pub SetOverlayFlag: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayFlag>,
            pub GetOverlayFlag: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayFlag>,
            pub SetOverlayColor: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayColor>,
            pub GetOverlayColor: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayColor>,
            pub SetOverlayAlpha: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayAlpha>,
            pub GetOverlayAlpha: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayAlpha>,
            pub SetOverlayTexelAspect: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayTexelAspect>,
            pub GetOverlayTexelAspect: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTexelAspect>,
            pub SetOverlaySortOrder: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlaySortOrder>,
            pub GetOverlaySortOrder: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlaySortOrder>,
            pub SetOverlayWidthInMeters: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayWidthInMeters>,
            pub GetOverlayWidthInMeters: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayWidthInMeters>,
            pub SetOverlayAutoCurveDistanceRangeInMeters: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayAutoCurveDistanceRangeInMeters>,
            pub GetOverlayAutoCurveDistanceRangeInMeters: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayAutoCurveDistanceRangeInMeters>,
            pub SetOverlayTextureColorSpace: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayTextureColorSpace>,
            pub GetOverlayTextureColorSpace: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTextureColorSpace>,
            pub SetOverlayTextureBounds: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayTextureBounds>,
            pub GetOverlayTextureBounds: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTextureBounds>,
            pub GetOverlayRenderModel: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayRenderModel>,
            pub SetOverlayRenderModel: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayRenderModel>,
            pub GetOverlayTransformType: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTransformType>,
            pub SetOverlayTransformAbsolute: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayTransformAbsolute>,
            pub GetOverlayTransformAbsolute: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTransformAbsolute>,
            pub SetOverlayTransformTrackedDeviceRelative: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayTransformTrackedDeviceRelative>,
            pub GetOverlayTransformTrackedDeviceRelative: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTransformTrackedDeviceRelative>,
            pub SetOverlayTransformTrackedDeviceComponent: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayTransformTrackedDeviceComponent>,
            pub GetOverlayTransformTrackedDeviceComponent: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTransformTrackedDeviceComponent>,
            pub GetOverlayTransformOverlayRelative: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTransformOverlayRelative>,
            pub SetOverlayTransformOverlayRelative: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayTransformOverlayRelative>,
            pub ShowOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__ShowOverlay>,
            pub HideOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__HideOverlay>,
            pub IsOverlayVisible: __il::Gc<crate::OVR::OpenVR::IVROverlay__IsOverlayVisible>,
            pub GetTransformForOverlayCoordinates: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetTransformForOverlayCoordinates>,
            pub PollNextOverlayEvent: __il::Gc<crate::OVR::OpenVR::IVROverlay__PollNextOverlayEvent>,
            pub GetOverlayInputMethod: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayInputMethod>,
            pub SetOverlayInputMethod: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayInputMethod>,
            pub GetOverlayMouseScale: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayMouseScale>,
            pub SetOverlayMouseScale: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayMouseScale>,
            pub ComputeOverlayIntersection: __il::Gc<crate::OVR::OpenVR::IVROverlay__ComputeOverlayIntersection>,
            pub IsHoverTargetOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__IsHoverTargetOverlay>,
            pub GetGamepadFocusOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetGamepadFocusOverlay>,
            pub SetGamepadFocusOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetGamepadFocusOverlay>,
            pub SetOverlayNeighbor: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayNeighbor>,
            pub MoveGamepadFocusToNeighbor: __il::Gc<crate::OVR::OpenVR::IVROverlay__MoveGamepadFocusToNeighbor>,
            pub SetOverlayDualAnalogTransform: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayDualAnalogTransform>,
            pub GetOverlayDualAnalogTransform: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayDualAnalogTransform>,
            pub SetOverlayTexture: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayTexture>,
            pub ClearOverlayTexture: __il::Gc<crate::OVR::OpenVR::IVROverlay__ClearOverlayTexture>,
            pub SetOverlayRaw: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayRaw>,
            pub SetOverlayFromFile: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayFromFile>,
            pub GetOverlayTexture: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTexture>,
            pub ReleaseNativeOverlayHandle: __il::Gc<crate::OVR::OpenVR::IVROverlay__ReleaseNativeOverlayHandle>,
            pub GetOverlayTextureSize: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayTextureSize>,
            pub CreateDashboardOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__CreateDashboardOverlay>,
            pub IsDashboardVisible: __il::Gc<crate::OVR::OpenVR::IVROverlay__IsDashboardVisible>,
            pub IsActiveDashboardOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__IsActiveDashboardOverlay>,
            pub SetDashboardOverlaySceneProcess: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetDashboardOverlaySceneProcess>,
            pub GetDashboardOverlaySceneProcess: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetDashboardOverlaySceneProcess>,
            pub ShowDashboard: __il::Gc<crate::OVR::OpenVR::IVROverlay__ShowDashboard>,
            pub GetPrimaryDashboardDevice: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetPrimaryDashboardDevice>,
            pub ShowKeyboard: __il::Gc<crate::OVR::OpenVR::IVROverlay__ShowKeyboard>,
            pub ShowKeyboardForOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__ShowKeyboardForOverlay>,
            pub GetKeyboardText: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetKeyboardText>,
            pub HideKeyboard: __il::Gc<crate::OVR::OpenVR::IVROverlay__HideKeyboard>,
            pub SetKeyboardTransformAbsolute: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetKeyboardTransformAbsolute>,
            pub SetKeyboardPositionForOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetKeyboardPositionForOverlay>,
            pub SetOverlayIntersectionMask: __il::Gc<crate::OVR::OpenVR::IVROverlay__SetOverlayIntersectionMask>,
            pub GetOverlayFlags: __il::Gc<crate::OVR::OpenVR::IVROverlay__GetOverlayFlags>,
            pub ShowMessageOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__ShowMessageOverlay>,
            pub CloseMessageOverlay: __il::Gc<crate::OVR::OpenVR::IVROverlay__CloseMessageOverlay>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_ClearOverlayTexture")]
            pub _ClearOverlayTexture = crate::OVR::OpenVR::IVROverlay__ClearOverlayTexture;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_CloseMessageOverlay")]
            pub _CloseMessageOverlay = crate::OVR::OpenVR::IVROverlay__CloseMessageOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_ComputeOverlayIntersection")]
            pub _ComputeOverlayIntersection = crate::OVR::OpenVR::IVROverlay__ComputeOverlayIntersection;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_CreateDashboardOverlay")]
            pub _CreateDashboardOverlay = crate::OVR::OpenVR::IVROverlay__CreateDashboardOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_CreateOverlay")]
            pub _CreateOverlay = crate::OVR::OpenVR::IVROverlay__CreateOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_DestroyOverlay")]
            pub _DestroyOverlay = crate::OVR::OpenVR::IVROverlay__DestroyOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_FindOverlay")]
            pub _FindOverlay = crate::OVR::OpenVR::IVROverlay__FindOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetDashboardOverlaySceneProcess")]
            pub _GetDashboardOverlaySceneProcess = crate::OVR::OpenVR::IVROverlay__GetDashboardOverlaySceneProcess;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetGamepadFocusOverlay")]
            pub _GetGamepadFocusOverlay = crate::OVR::OpenVR::IVROverlay__GetGamepadFocusOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetHighQualityOverlay")]
            pub _GetHighQualityOverlay = crate::OVR::OpenVR::IVROverlay__GetHighQualityOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetKeyboardText")]
            pub _GetKeyboardText = crate::OVR::OpenVR::IVROverlay__GetKeyboardText;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayAlpha")]
            pub _GetOverlayAlpha = crate::OVR::OpenVR::IVROverlay__GetOverlayAlpha;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayAutoCurveDistanceRangeInMeters")]
            pub _GetOverlayAutoCurveDistanceRangeInMeters = crate::OVR::OpenVR::IVROverlay__GetOverlayAutoCurveDistanceRangeInMeters;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayColor")]
            pub _GetOverlayColor = crate::OVR::OpenVR::IVROverlay__GetOverlayColor;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayDualAnalogTransform")]
            pub _GetOverlayDualAnalogTransform = crate::OVR::OpenVR::IVROverlay__GetOverlayDualAnalogTransform;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayErrorNameFromEnum")]
            pub _GetOverlayErrorNameFromEnum = crate::OVR::OpenVR::IVROverlay__GetOverlayErrorNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayFlag")]
            pub _GetOverlayFlag = crate::OVR::OpenVR::IVROverlay__GetOverlayFlag;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayFlags")]
            pub _GetOverlayFlags = crate::OVR::OpenVR::IVROverlay__GetOverlayFlags;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayImageData")]
            pub _GetOverlayImageData = crate::OVR::OpenVR::IVROverlay__GetOverlayImageData;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayInputMethod")]
            pub _GetOverlayInputMethod = crate::OVR::OpenVR::IVROverlay__GetOverlayInputMethod;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayKey")]
            pub _GetOverlayKey = crate::OVR::OpenVR::IVROverlay__GetOverlayKey;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayMouseScale")]
            pub _GetOverlayMouseScale = crate::OVR::OpenVR::IVROverlay__GetOverlayMouseScale;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayName")]
            pub _GetOverlayName = crate::OVR::OpenVR::IVROverlay__GetOverlayName;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayRenderModel")]
            pub _GetOverlayRenderModel = crate::OVR::OpenVR::IVROverlay__GetOverlayRenderModel;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayRenderingPid")]
            pub _GetOverlayRenderingPid = crate::OVR::OpenVR::IVROverlay__GetOverlayRenderingPid;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlaySortOrder")]
            pub _GetOverlaySortOrder = crate::OVR::OpenVR::IVROverlay__GetOverlaySortOrder;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTexelAspect")]
            pub _GetOverlayTexelAspect = crate::OVR::OpenVR::IVROverlay__GetOverlayTexelAspect;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTexture")]
            pub _GetOverlayTexture = crate::OVR::OpenVR::IVROverlay__GetOverlayTexture;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTextureBounds")]
            pub _GetOverlayTextureBounds = crate::OVR::OpenVR::IVROverlay__GetOverlayTextureBounds;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTextureColorSpace")]
            pub _GetOverlayTextureColorSpace = crate::OVR::OpenVR::IVROverlay__GetOverlayTextureColorSpace;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTextureSize")]
            pub _GetOverlayTextureSize = crate::OVR::OpenVR::IVROverlay__GetOverlayTextureSize;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformAbsolute")]
            pub _GetOverlayTransformAbsolute = crate::OVR::OpenVR::IVROverlay__GetOverlayTransformAbsolute;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformOverlayRelative")]
            pub _GetOverlayTransformOverlayRelative = crate::OVR::OpenVR::IVROverlay__GetOverlayTransformOverlayRelative;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformTrackedDeviceComponent")]
            pub _GetOverlayTransformTrackedDeviceComponent = crate::OVR::OpenVR::IVROverlay__GetOverlayTransformTrackedDeviceComponent;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformTrackedDeviceRelative")]
            pub _GetOverlayTransformTrackedDeviceRelative = crate::OVR::OpenVR::IVROverlay__GetOverlayTransformTrackedDeviceRelative;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformType")]
            pub _GetOverlayTransformType = crate::OVR::OpenVR::IVROverlay__GetOverlayTransformType;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetOverlayWidthInMeters")]
            pub _GetOverlayWidthInMeters = crate::OVR::OpenVR::IVROverlay__GetOverlayWidthInMeters;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetPrimaryDashboardDevice")]
            pub _GetPrimaryDashboardDevice = crate::OVR::OpenVR::IVROverlay__GetPrimaryDashboardDevice;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_GetTransformForOverlayCoordinates")]
            pub _GetTransformForOverlayCoordinates = crate::OVR::OpenVR::IVROverlay__GetTransformForOverlayCoordinates;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_HideKeyboard")]
            pub _HideKeyboard = crate::OVR::OpenVR::IVROverlay__HideKeyboard;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_HideOverlay")]
            pub _HideOverlay = crate::OVR::OpenVR::IVROverlay__HideOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_IsActiveDashboardOverlay")]
            pub _IsActiveDashboardOverlay = crate::OVR::OpenVR::IVROverlay__IsActiveDashboardOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_IsDashboardVisible")]
            pub _IsDashboardVisible = crate::OVR::OpenVR::IVROverlay__IsDashboardVisible;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_IsHoverTargetOverlay")]
            pub _IsHoverTargetOverlay = crate::OVR::OpenVR::IVROverlay__IsHoverTargetOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_IsOverlayVisible")]
            pub _IsOverlayVisible = crate::OVR::OpenVR::IVROverlay__IsOverlayVisible;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_MoveGamepadFocusToNeighbor")]
            pub _MoveGamepadFocusToNeighbor = crate::OVR::OpenVR::IVROverlay__MoveGamepadFocusToNeighbor;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_PollNextOverlayEvent")]
            pub _PollNextOverlayEvent = crate::OVR::OpenVR::IVROverlay__PollNextOverlayEvent;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_ReleaseNativeOverlayHandle")]
            pub _ReleaseNativeOverlayHandle = crate::OVR::OpenVR::IVROverlay__ReleaseNativeOverlayHandle;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetDashboardOverlaySceneProcess")]
            pub _SetDashboardOverlaySceneProcess = crate::OVR::OpenVR::IVROverlay__SetDashboardOverlaySceneProcess;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetGamepadFocusOverlay")]
            pub _SetGamepadFocusOverlay = crate::OVR::OpenVR::IVROverlay__SetGamepadFocusOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetHighQualityOverlay")]
            pub _SetHighQualityOverlay = crate::OVR::OpenVR::IVROverlay__SetHighQualityOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetKeyboardPositionForOverlay")]
            pub _SetKeyboardPositionForOverlay = crate::OVR::OpenVR::IVROverlay__SetKeyboardPositionForOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetKeyboardTransformAbsolute")]
            pub _SetKeyboardTransformAbsolute = crate::OVR::OpenVR::IVROverlay__SetKeyboardTransformAbsolute;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayAlpha")]
            pub _SetOverlayAlpha = crate::OVR::OpenVR::IVROverlay__SetOverlayAlpha;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayAutoCurveDistanceRangeInMeters")]
            pub _SetOverlayAutoCurveDistanceRangeInMeters = crate::OVR::OpenVR::IVROverlay__SetOverlayAutoCurveDistanceRangeInMeters;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayColor")]
            pub _SetOverlayColor = crate::OVR::OpenVR::IVROverlay__SetOverlayColor;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayDualAnalogTransform")]
            pub _SetOverlayDualAnalogTransform = crate::OVR::OpenVR::IVROverlay__SetOverlayDualAnalogTransform;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayFlag")]
            pub _SetOverlayFlag = crate::OVR::OpenVR::IVROverlay__SetOverlayFlag;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayFromFile")]
            pub _SetOverlayFromFile = crate::OVR::OpenVR::IVROverlay__SetOverlayFromFile;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayInputMethod")]
            pub _SetOverlayInputMethod = crate::OVR::OpenVR::IVROverlay__SetOverlayInputMethod;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayIntersectionMask")]
            pub _SetOverlayIntersectionMask = crate::OVR::OpenVR::IVROverlay__SetOverlayIntersectionMask;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayMouseScale")]
            pub _SetOverlayMouseScale = crate::OVR::OpenVR::IVROverlay__SetOverlayMouseScale;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayName")]
            pub _SetOverlayName = crate::OVR::OpenVR::IVROverlay__SetOverlayName;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayNeighbor")]
            pub _SetOverlayNeighbor = crate::OVR::OpenVR::IVROverlay__SetOverlayNeighbor;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayRaw")]
            pub _SetOverlayRaw = crate::OVR::OpenVR::IVROverlay__SetOverlayRaw;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayRenderModel")]
            pub _SetOverlayRenderModel = crate::OVR::OpenVR::IVROverlay__SetOverlayRenderModel;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayRenderingPid")]
            pub _SetOverlayRenderingPid = crate::OVR::OpenVR::IVROverlay__SetOverlayRenderingPid;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlaySortOrder")]
            pub _SetOverlaySortOrder = crate::OVR::OpenVR::IVROverlay__SetOverlaySortOrder;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayTexelAspect")]
            pub _SetOverlayTexelAspect = crate::OVR::OpenVR::IVROverlay__SetOverlayTexelAspect;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayTexture")]
            pub _SetOverlayTexture = crate::OVR::OpenVR::IVROverlay__SetOverlayTexture;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayTextureBounds")]
            pub _SetOverlayTextureBounds = crate::OVR::OpenVR::IVROverlay__SetOverlayTextureBounds;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayTextureColorSpace")]
            pub _SetOverlayTextureColorSpace = crate::OVR::OpenVR::IVROverlay__SetOverlayTextureColorSpace;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayTransformAbsolute")]
            pub _SetOverlayTransformAbsolute = crate::OVR::OpenVR::IVROverlay__SetOverlayTransformAbsolute;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayTransformOverlayRelative")]
            pub _SetOverlayTransformOverlayRelative = crate::OVR::OpenVR::IVROverlay__SetOverlayTransformOverlayRelative;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayTransformTrackedDeviceComponent")]
            pub _SetOverlayTransformTrackedDeviceComponent = crate::OVR::OpenVR::IVROverlay__SetOverlayTransformTrackedDeviceComponent;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayTransformTrackedDeviceRelative")]
            pub _SetOverlayTransformTrackedDeviceRelative = crate::OVR::OpenVR::IVROverlay__SetOverlayTransformTrackedDeviceRelative;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_SetOverlayWidthInMeters")]
            pub _SetOverlayWidthInMeters = crate::OVR::OpenVR::IVROverlay__SetOverlayWidthInMeters;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_ShowDashboard")]
            pub _ShowDashboard = crate::OVR::OpenVR::IVROverlay__ShowDashboard;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_ShowKeyboard")]
            pub _ShowKeyboard = crate::OVR::OpenVR::IVROverlay__ShowKeyboard;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_ShowKeyboardForOverlay")]
            pub _ShowKeyboardForOverlay = crate::OVR::OpenVR::IVROverlay__ShowKeyboardForOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_ShowMessageOverlay")]
            pub _ShowMessageOverlay = crate::OVR::OpenVR::IVROverlay__ShowMessageOverlay;
            #[cfg(feature = "OVR+OpenVR+IVROverlay+_ShowOverlay")]
            pub _ShowOverlay = crate::OVR::OpenVR::IVROverlay__ShowOverlay;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_ClearOverlayTexture")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_ClearOverlayTexture", feature = "OVR+OpenVR+IVROverlay+_ClearOverlayTexture")]
    class IVROverlay__ClearOverlayTexture: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_CloseMessageOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_CloseMessageOverlay", feature = "OVR+OpenVR+IVROverlay+_CloseMessageOverlay")]
    class IVROverlay__CloseMessageOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_ComputeOverlayIntersection")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_ComputeOverlayIntersection", feature = "OVR+OpenVR+IVROverlay+_ComputeOverlayIntersection")]
    class IVROverlay__ComputeOverlayIntersection: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pParams: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionParams_t>, pResults: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionResults_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pParams: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionParams_t>, pResults: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionResults_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pParams: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionParams_t>, pResults: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionResults_t>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_CreateDashboardOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_CreateDashboardOverlay", feature = "OVR+OpenVR+IVROverlay+_CreateDashboardOverlay")]
    class IVROverlay__CreateDashboardOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchOverlayKey: __il::Gc<__il::Il2CppString>, pchOverlayFriendlyName: __il::Gc<__il::Il2CppString>, pMainHandle: __il::ByRefMut<u64>, pThumbnailHandle: __il::ByRefMut<u64>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pMainHandle: __il::ByRefMut<u64>, pThumbnailHandle: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(pchOverlayKey: __il::Gc<__il::Il2CppString>, pchOverlayFriendlyName: __il::Gc<__il::Il2CppString>, pMainHandle: __il::ByRefMut<u64>, pThumbnailHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_CreateOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_CreateOverlay", feature = "OVR+OpenVR+IVROverlay+_CreateOverlay")]
    class IVROverlay__CreateOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchOverlayKey: __il::Gc<__il::Il2CppString>, pchOverlayName: __il::Gc<__il::Il2CppString>, pOverlayHandle: __il::ByRefMut<u64>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOverlayHandle: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(pchOverlayKey: __il::Gc<__il::Il2CppString>, pchOverlayName: __il::Gc<__il::Il2CppString>, pOverlayHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_DestroyOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_DestroyOverlay", feature = "OVR+OpenVR+IVROverlay+_DestroyOverlay")]
    class IVROverlay__DestroyOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_FindOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_FindOverlay", feature = "OVR+OpenVR+IVROverlay+_FindOverlay")]
    class IVROverlay__FindOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchOverlayKey: __il::Gc<__il::Il2CppString>, pOverlayHandle: __il::ByRefMut<u64>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOverlayHandle: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(pchOverlayKey: __il::Gc<__il::Il2CppString>, pOverlayHandle: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetDashboardOverlaySceneProcess")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetDashboardOverlaySceneProcess", feature = "OVR+OpenVR+IVROverlay+_GetDashboardOverlaySceneProcess")]
    class IVROverlay__GetDashboardOverlaySceneProcess: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, punProcessId: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punProcessId: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, punProcessId: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetGamepadFocusOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetGamepadFocusOverlay", feature = "OVR+OpenVR+IVROverlay+_GetGamepadFocusOverlay")]
    class IVROverlay__GetGamepadFocusOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u64;
            virtual(13) fn Invoke() -> u64;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetHighQualityOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetHighQualityOverlay", feature = "OVR+OpenVR+IVROverlay+_GetHighQualityOverlay")]
    class IVROverlay__GetHighQualityOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u64;
            virtual(13) fn Invoke() -> u64;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetKeyboardText")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetKeyboardText", feature = "OVR+OpenVR+IVROverlay+_GetKeyboardText")]
    class IVROverlay__GetKeyboardText: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchText: __il::Gc<crate::System::Text::StringBuilder>, cchText: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchText: __il::Gc<crate::System::Text::StringBuilder>, cchText: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayAlpha")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayAlpha", feature = "OVR+OpenVR+IVROverlay+_GetOverlayAlpha")]
    class IVROverlay__GetOverlayAlpha: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pfAlpha: __il::ByRefMut<f32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pfAlpha: __il::ByRefMut<f32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pfAlpha: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayAutoCurveDistanceRangeInMeters")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayAutoCurveDistanceRangeInMeters", feature = "OVR+OpenVR+IVROverlay+_GetOverlayAutoCurveDistanceRangeInMeters")]
    class IVROverlay__GetOverlayAutoCurveDistanceRangeInMeters: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pfMinDistanceInMeters: __il::ByRefMut<f32>, pfMaxDistanceInMeters: __il::ByRefMut<f32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pfMinDistanceInMeters: __il::ByRefMut<f32>, pfMaxDistanceInMeters: __il::ByRefMut<f32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pfMinDistanceInMeters: __il::ByRefMut<f32>, pfMaxDistanceInMeters: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayColor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayColor", feature = "OVR+OpenVR+IVROverlay+_GetOverlayColor")]
    class IVROverlay__GetOverlayColor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pfRed: __il::ByRefMut<f32>, pfGreen: __il::ByRefMut<f32>, pfBlue: __il::ByRefMut<f32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pfRed: __il::ByRefMut<f32>, pfGreen: __il::ByRefMut<f32>, pfBlue: __il::ByRefMut<f32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pfRed: __il::ByRefMut<f32>, pfGreen: __il::ByRefMut<f32>, pfBlue: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayDualAnalogTransform")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayDualAnalogTransform", feature = "OVR+OpenVR+IVROverlay+_GetOverlayDualAnalogTransform")]
    class IVROverlay__GetOverlayDualAnalogTransform: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlay: u64, eWhich: crate::OVR::OpenVR::EDualAnalogWhich, pvCenter: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, pfRadius: __il::ByRefMut<f32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pvCenter: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, pfRadius: __il::ByRefMut<f32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlay: u64, eWhich: crate::OVR::OpenVR::EDualAnalogWhich, pvCenter: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, pfRadius: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayErrorNameFromEnum")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayErrorNameFromEnum", feature = "OVR+OpenVR+IVROverlay+_GetOverlayErrorNameFromEnum")]
    class IVROverlay__GetOverlayErrorNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(error: crate::OVR::OpenVR::EVROverlayError, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(error: crate::OVR::OpenVR::EVROverlayError) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayFlag")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayFlag", feature = "OVR+OpenVR+IVROverlay+_GetOverlayFlag")]
    class IVROverlay__GetOverlayFlag: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, eOverlayFlag: crate::OVR::OpenVR::VROverlayFlags, pbEnabled: __il::ByRefMut<bool>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pbEnabled: __il::ByRefMut<bool>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, eOverlayFlag: crate::OVR::OpenVR::VROverlayFlags, pbEnabled: __il::ByRefMut<bool>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayFlags")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayFlags", feature = "OVR+OpenVR+IVROverlay+_GetOverlayFlags")]
    class IVROverlay__GetOverlayFlags: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pFlags: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pFlags: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pFlags: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayImageData")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayImageData", feature = "OVR+OpenVR+IVROverlay+_GetOverlayImageData")]
    class IVROverlay__GetOverlayImageData: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pvBuffer: crate::System::IntPtr, unBufferSize: u32, punWidth: __il::ByRefMut<u32>, punHeight: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punWidth: __il::ByRefMut<u32>, punHeight: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pvBuffer: crate::System::IntPtr, unBufferSize: u32, punWidth: __il::ByRefMut<u32>, punHeight: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayInputMethod")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayInputMethod", feature = "OVR+OpenVR+IVROverlay+_GetOverlayInputMethod")]
    class IVROverlay__GetOverlayInputMethod: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, peInputMethod: __il::ByRefMut<crate::OVR::OpenVR::VROverlayInputMethod>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peInputMethod: __il::ByRefMut<crate::OVR::OpenVR::VROverlayInputMethod>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, peInputMethod: __il::ByRefMut<crate::OVR::OpenVR::VROverlayInputMethod>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayKey")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayKey", feature = "OVR+OpenVR+IVROverlay+_GetOverlayKey")]
    class IVROverlay__GetOverlayKey: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayMouseScale")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayMouseScale", feature = "OVR+OpenVR+IVROverlay+_GetOverlayMouseScale")]
    class IVROverlay__GetOverlayMouseScale: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pvecMouseScale: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pvecMouseScale: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pvecMouseScale: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayName")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayName", feature = "OVR+OpenVR+IVROverlay+_GetOverlayName")]
    class IVROverlay__GetOverlayName: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayRenderModel")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayRenderModel", feature = "OVR+OpenVR+IVROverlay+_GetOverlayRenderModel")]
    class IVROverlay__GetOverlayRenderModel: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, pColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, pError: __il::ByRefMut<crate::OVR::OpenVR::EVROverlayError>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayRenderingPid")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayRenderingPid", feature = "OVR+OpenVR+IVROverlay+_GetOverlayRenderingPid")]
    class IVROverlay__GetOverlayRenderingPid: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(ulOverlayHandle: u64) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlaySortOrder")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlaySortOrder", feature = "OVR+OpenVR+IVROverlay+_GetOverlaySortOrder")]
    class IVROverlay__GetOverlaySortOrder: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, punSortOrder: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punSortOrder: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, punSortOrder: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTexelAspect")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTexelAspect", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTexelAspect")]
    class IVROverlay__GetOverlayTexelAspect: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pfTexelAspect: __il::ByRefMut<f32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pfTexelAspect: __il::ByRefMut<f32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pfTexelAspect: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTexture")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTexture", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTexture")]
    class IVROverlay__GetOverlayTexture: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pNativeTextureHandle: __il::ByRefMut<crate::System::IntPtr>, pNativeTextureRef: crate::System::IntPtr, pWidth: __il::ByRefMut<u32>, pHeight: __il::ByRefMut<u32>, pNativeFormat: __il::ByRefMut<u32>, pAPIType: __il::ByRefMut<crate::OVR::OpenVR::ETextureType>, pColorSpace: __il::ByRefMut<crate::OVR::OpenVR::EColorSpace>, pTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pNativeTextureHandle: __il::ByRefMut<crate::System::IntPtr>, pWidth: __il::ByRefMut<u32>, pHeight: __il::ByRefMut<u32>, pNativeFormat: __il::ByRefMut<u32>, pAPIType: __il::ByRefMut<crate::OVR::OpenVR::ETextureType>, pColorSpace: __il::ByRefMut<crate::OVR::OpenVR::EColorSpace>, pTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pNativeTextureHandle: __il::ByRefMut<crate::System::IntPtr>, pNativeTextureRef: crate::System::IntPtr, pWidth: __il::ByRefMut<u32>, pHeight: __il::ByRefMut<u32>, pNativeFormat: __il::ByRefMut<u32>, pAPIType: __il::ByRefMut<crate::OVR::OpenVR::ETextureType>, pColorSpace: __il::ByRefMut<crate::OVR::OpenVR::EColorSpace>, pTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTextureBounds")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTextureBounds", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTextureBounds")]
    class IVROverlay__GetOverlayTextureBounds: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pOverlayTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOverlayTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pOverlayTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTextureColorSpace")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTextureColorSpace", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTextureColorSpace")]
    class IVROverlay__GetOverlayTextureColorSpace: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, peTextureColorSpace: __il::ByRefMut<crate::OVR::OpenVR::EColorSpace>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peTextureColorSpace: __il::ByRefMut<crate::OVR::OpenVR::EColorSpace>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, peTextureColorSpace: __il::ByRefMut<crate::OVR::OpenVR::EColorSpace>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTextureSize")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTextureSize", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTextureSize")]
    class IVROverlay__GetOverlayTextureSize: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pWidth: __il::ByRefMut<u32>, pHeight: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pWidth: __il::ByRefMut<u32>, pHeight: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pWidth: __il::ByRefMut<u32>, pHeight: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTransformAbsolute")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTransformAbsolute", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformAbsolute")]
    class IVROverlay__GetOverlayTransformAbsolute: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, peTrackingOrigin: __il::ByRefMut<crate::OVR::OpenVR::ETrackingUniverseOrigin>, pmatTrackingOriginToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peTrackingOrigin: __il::ByRefMut<crate::OVR::OpenVR::ETrackingUniverseOrigin>, pmatTrackingOriginToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, peTrackingOrigin: __il::ByRefMut<crate::OVR::OpenVR::ETrackingUniverseOrigin>, pmatTrackingOriginToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTransformOverlayRelative")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTransformOverlayRelative", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformOverlayRelative")]
    class IVROverlay__GetOverlayTransformOverlayRelative: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, ulOverlayHandleParent: __il::ByRefMut<u64>, pmatParentOverlayToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(ulOverlayHandleParent: __il::ByRefMut<u64>, pmatParentOverlayToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, ulOverlayHandleParent: __il::ByRefMut<u64>, pmatParentOverlayToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTransformTrackedDeviceComponent")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTransformTrackedDeviceComponent", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformTrackedDeviceComponent")]
    class IVROverlay__GetOverlayTransformTrackedDeviceComponent: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, punDeviceIndex: __il::ByRefMut<u32>, pchComponentName: __il::Gc<crate::System::Text::StringBuilder>, unComponentNameSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punDeviceIndex: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, punDeviceIndex: __il::ByRefMut<u32>, pchComponentName: __il::Gc<crate::System::Text::StringBuilder>, unComponentNameSize: u32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTransformTrackedDeviceRelative")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTransformTrackedDeviceRelative", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformTrackedDeviceRelative")]
    class IVROverlay__GetOverlayTransformTrackedDeviceRelative: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, punTrackedDevice: __il::ByRefMut<u32>, pmatTrackedDeviceToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punTrackedDevice: __il::ByRefMut<u32>, pmatTrackedDeviceToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, punTrackedDevice: __il::ByRefMut<u32>, pmatTrackedDeviceToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayTransformType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayTransformType", feature = "OVR+OpenVR+IVROverlay+_GetOverlayTransformType")]
    class IVROverlay__GetOverlayTransformType: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, peTransformType: __il::ByRefMut<crate::OVR::OpenVR::VROverlayTransformType>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peTransformType: __il::ByRefMut<crate::OVR::OpenVR::VROverlayTransformType>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, peTransformType: __il::ByRefMut<crate::OVR::OpenVR::VROverlayTransformType>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetOverlayWidthInMeters")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetOverlayWidthInMeters", feature = "OVR+OpenVR+IVROverlay+_GetOverlayWidthInMeters")]
    class IVROverlay__GetOverlayWidthInMeters: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pfWidthInMeters: __il::ByRefMut<f32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pfWidthInMeters: __il::ByRefMut<f32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pfWidthInMeters: __il::ByRefMut<f32>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetPrimaryDashboardDevice")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetPrimaryDashboardDevice", feature = "OVR+OpenVR+IVROverlay+_GetPrimaryDashboardDevice")]
    class IVROverlay__GetPrimaryDashboardDevice: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke() -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_GetTransformForOverlayCoordinates")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_GetTransformForOverlayCoordinates", feature = "OVR+OpenVR+IVROverlay+_GetTransformForOverlayCoordinates")]
    class IVROverlay__GetTransformForOverlayCoordinates: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, eTrackingOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, coordinatesInOverlay: crate::OVR::OpenVR::HmdVector2_t, pmatTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pmatTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, eTrackingOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, coordinatesInOverlay: crate::OVR::OpenVR::HmdVector2_t, pmatTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_HideKeyboard")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_HideKeyboard", feature = "OVR+OpenVR+IVROverlay+_HideKeyboard")]
    class IVROverlay__HideKeyboard: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_HideOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_HideOverlay", feature = "OVR+OpenVR+IVROverlay+_HideOverlay")]
    class IVROverlay__HideOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_IsActiveDashboardOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_IsActiveDashboardOverlay", feature = "OVR+OpenVR+IVROverlay+_IsActiveDashboardOverlay")]
    class IVROverlay__IsActiveDashboardOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(ulOverlayHandle: u64) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_IsDashboardVisible")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_IsDashboardVisible", feature = "OVR+OpenVR+IVROverlay+_IsDashboardVisible")]
    class IVROverlay__IsDashboardVisible: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_IsHoverTargetOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_IsHoverTargetOverlay", feature = "OVR+OpenVR+IVROverlay+_IsHoverTargetOverlay")]
    class IVROverlay__IsHoverTargetOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(ulOverlayHandle: u64) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_IsOverlayVisible")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_IsOverlayVisible", feature = "OVR+OpenVR+IVROverlay+_IsOverlayVisible")]
    class IVROverlay__IsOverlayVisible: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(ulOverlayHandle: u64) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_MoveGamepadFocusToNeighbor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_MoveGamepadFocusToNeighbor", feature = "OVR+OpenVR+IVROverlay+_MoveGamepadFocusToNeighbor")]
    class IVROverlay__MoveGamepadFocusToNeighbor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eDirection: crate::OVR::OpenVR::EOverlayDirection, ulFrom: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(eDirection: crate::OVR::OpenVR::EOverlayDirection, ulFrom: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_PollNextOverlayEvent")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_PollNextOverlayEvent", feature = "OVR+OpenVR+IVROverlay+_PollNextOverlayEvent")]
    class IVROverlay__PollNextOverlayEvent: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, uncbVREvent: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pEvent: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>, uncbVREvent: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_ReleaseNativeOverlayHandle")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_ReleaseNativeOverlayHandle", feature = "OVR+OpenVR+IVROverlay+_ReleaseNativeOverlayHandle")]
    class IVROverlay__ReleaseNativeOverlayHandle: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pNativeTextureHandle: crate::System::IntPtr, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pNativeTextureHandle: crate::System::IntPtr) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetDashboardOverlaySceneProcess")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetDashboardOverlaySceneProcess", feature = "OVR+OpenVR+IVROverlay+_SetDashboardOverlaySceneProcess")]
    class IVROverlay__SetDashboardOverlaySceneProcess: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, unProcessId: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, unProcessId: u32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetGamepadFocusOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetGamepadFocusOverlay", feature = "OVR+OpenVR+IVROverlay+_SetGamepadFocusOverlay")]
    class IVROverlay__SetGamepadFocusOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulNewFocusOverlay: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulNewFocusOverlay: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetHighQualityOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetHighQualityOverlay", feature = "OVR+OpenVR+IVROverlay+_SetHighQualityOverlay")]
    class IVROverlay__SetHighQualityOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetKeyboardPositionForOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetKeyboardPositionForOverlay", feature = "OVR+OpenVR+IVROverlay+_SetKeyboardPositionForOverlay")]
    class IVROverlay__SetKeyboardPositionForOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, avoidRect: crate::OVR::OpenVR::HmdRect2_t, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(ulOverlayHandle: u64, avoidRect: crate::OVR::OpenVR::HmdRect2_t);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetKeyboardTransformAbsolute")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetKeyboardTransformAbsolute", feature = "OVR+OpenVR+IVROverlay+_SetKeyboardTransformAbsolute")]
    class IVROverlay__SetKeyboardTransformAbsolute: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eTrackingOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pmatTrackingOriginToKeyboardTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pmatTrackingOriginToKeyboardTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(eTrackingOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pmatTrackingOriginToKeyboardTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayAlpha")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayAlpha", feature = "OVR+OpenVR+IVROverlay+_SetOverlayAlpha")]
    class IVROverlay__SetOverlayAlpha: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, fAlpha: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, fAlpha: f32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayAutoCurveDistanceRangeInMeters")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayAutoCurveDistanceRangeInMeters", feature = "OVR+OpenVR+IVROverlay+_SetOverlayAutoCurveDistanceRangeInMeters")]
    class IVROverlay__SetOverlayAutoCurveDistanceRangeInMeters: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, fMinDistanceInMeters: f32, fMaxDistanceInMeters: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, fMinDistanceInMeters: f32, fMaxDistanceInMeters: f32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayColor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayColor", feature = "OVR+OpenVR+IVROverlay+_SetOverlayColor")]
    class IVROverlay__SetOverlayColor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, fRed: f32, fGreen: f32, fBlue: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, fRed: f32, fGreen: f32, fBlue: f32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayDualAnalogTransform")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayDualAnalogTransform", feature = "OVR+OpenVR+IVROverlay+_SetOverlayDualAnalogTransform")]
    class IVROverlay__SetOverlayDualAnalogTransform: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlay: u64, eWhich: crate::OVR::OpenVR::EDualAnalogWhich, vCenter: crate::System::IntPtr, fRadius: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlay: u64, eWhich: crate::OVR::OpenVR::EDualAnalogWhich, vCenter: crate::System::IntPtr, fRadius: f32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayFlag")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayFlag", feature = "OVR+OpenVR+IVROverlay+_SetOverlayFlag")]
    class IVROverlay__SetOverlayFlag: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, eOverlayFlag: crate::OVR::OpenVR::VROverlayFlags, bEnabled: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, eOverlayFlag: crate::OVR::OpenVR::VROverlayFlags, bEnabled: bool) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayFromFile")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayFromFile", feature = "OVR+OpenVR+IVROverlay+_SetOverlayFromFile")]
    class IVROverlay__SetOverlayFromFile: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pchFilePath: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pchFilePath: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayInputMethod")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayInputMethod", feature = "OVR+OpenVR+IVROverlay+_SetOverlayInputMethod")]
    class IVROverlay__SetOverlayInputMethod: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, eInputMethod: crate::OVR::OpenVR::VROverlayInputMethod, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, eInputMethod: crate::OVR::OpenVR::VROverlayInputMethod) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayIntersectionMask")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayIntersectionMask", feature = "OVR+OpenVR+IVROverlay+_SetOverlayIntersectionMask")]
    class IVROverlay__SetOverlayIntersectionMask: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pMaskPrimitives: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t>, unNumMaskPrimitives: u32, unPrimitiveSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pMaskPrimitives: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pMaskPrimitives: __il::ByRefMut<crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_t>, unNumMaskPrimitives: u32, unPrimitiveSize: u32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayMouseScale")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayMouseScale", feature = "OVR+OpenVR+IVROverlay+_SetOverlayMouseScale")]
    class IVROverlay__SetOverlayMouseScale: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pvecMouseScale: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pvecMouseScale: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pvecMouseScale: __il::ByRefMut<crate::OVR::OpenVR::HmdVector2_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayName")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayName", feature = "OVR+OpenVR+IVROverlay+_SetOverlayName")]
    class IVROverlay__SetOverlayName: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pchName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pchName: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayNeighbor")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayNeighbor", feature = "OVR+OpenVR+IVROverlay+_SetOverlayNeighbor")]
    class IVROverlay__SetOverlayNeighbor: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eDirection: crate::OVR::OpenVR::EOverlayDirection, ulFrom: u64, ulTo: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(eDirection: crate::OVR::OpenVR::EOverlayDirection, ulFrom: u64, ulTo: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayRaw")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayRaw", feature = "OVR+OpenVR+IVROverlay+_SetOverlayRaw")]
    class IVROverlay__SetOverlayRaw: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pvBuffer: crate::System::IntPtr, unWidth: u32, unHeight: u32, unDepth: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pvBuffer: crate::System::IntPtr, unWidth: u32, unHeight: u32, unDepth: u32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayRenderModel")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayRenderModel", feature = "OVR+OpenVR+IVROverlay+_SetOverlayRenderModel")]
    class IVROverlay__SetOverlayRenderModel: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pchRenderModel: __il::Gc<__il::Il2CppString>, pColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pchRenderModel: __il::Gc<__il::Il2CppString>, pColor: __il::ByRefMut<crate::OVR::OpenVR::HmdColor_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayRenderingPid")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayRenderingPid", feature = "OVR+OpenVR+IVROverlay+_SetOverlayRenderingPid")]
    class IVROverlay__SetOverlayRenderingPid: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, unPID: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, unPID: u32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlaySortOrder")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlaySortOrder", feature = "OVR+OpenVR+IVROverlay+_SetOverlaySortOrder")]
    class IVROverlay__SetOverlaySortOrder: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, unSortOrder: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, unSortOrder: u32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayTexelAspect")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayTexelAspect", feature = "OVR+OpenVR+IVROverlay+_SetOverlayTexelAspect")]
    class IVROverlay__SetOverlayTexelAspect: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, fTexelAspect: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, fTexelAspect: f32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayTexture")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayTexture", feature = "OVR+OpenVR+IVROverlay+_SetOverlayTexture")]
    class IVROverlay__SetOverlayTexture: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pTexture: __il::ByRefMut<crate::OVR::OpenVR::Texture_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pTexture: __il::ByRefMut<crate::OVR::OpenVR::Texture_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pTexture: __il::ByRefMut<crate::OVR::OpenVR::Texture_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayTextureBounds")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayTextureBounds", feature = "OVR+OpenVR+IVROverlay+_SetOverlayTextureBounds")]
    class IVROverlay__SetOverlayTextureBounds: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, pOverlayTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOverlayTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, pOverlayTextureBounds: __il::ByRefMut<crate::OVR::OpenVR::VRTextureBounds_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayTextureColorSpace")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayTextureColorSpace", feature = "OVR+OpenVR+IVROverlay+_SetOverlayTextureColorSpace")]
    class IVROverlay__SetOverlayTextureColorSpace: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, eTextureColorSpace: crate::OVR::OpenVR::EColorSpace, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, eTextureColorSpace: crate::OVR::OpenVR::EColorSpace) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayTransformAbsolute")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayTransformAbsolute", feature = "OVR+OpenVR+IVROverlay+_SetOverlayTransformAbsolute")]
    class IVROverlay__SetOverlayTransformAbsolute: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, eTrackingOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pmatTrackingOriginToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pmatTrackingOriginToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, eTrackingOrigin: crate::OVR::OpenVR::ETrackingUniverseOrigin, pmatTrackingOriginToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayTransformOverlayRelative")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayTransformOverlayRelative", feature = "OVR+OpenVR+IVROverlay+_SetOverlayTransformOverlayRelative")]
    class IVROverlay__SetOverlayTransformOverlayRelative: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, ulOverlayHandleParent: u64, pmatParentOverlayToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pmatParentOverlayToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, ulOverlayHandleParent: u64, pmatParentOverlayToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayTransformTrackedDeviceComponent")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayTransformTrackedDeviceComponent", feature = "OVR+OpenVR+IVROverlay+_SetOverlayTransformTrackedDeviceComponent")]
    class IVROverlay__SetOverlayTransformTrackedDeviceComponent: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, unDeviceIndex: u32, pchComponentName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, unDeviceIndex: u32, pchComponentName: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayTransformTrackedDeviceRelative")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayTransformTrackedDeviceRelative", feature = "OVR+OpenVR+IVROverlay+_SetOverlayTransformTrackedDeviceRelative")]
    class IVROverlay__SetOverlayTransformTrackedDeviceRelative: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, unTrackedDevice: u32, pmatTrackedDeviceToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pmatTrackedDeviceToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, unTrackedDevice: u32, pmatTrackedDeviceToOverlayTransform: __il::ByRefMut<crate::OVR::OpenVR::HmdMatrix34_t>) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_SetOverlayWidthInMeters")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_SetOverlayWidthInMeters", feature = "OVR+OpenVR+IVROverlay+_SetOverlayWidthInMeters")]
    class IVROverlay__SetOverlayWidthInMeters: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, fWidthInMeters: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, fWidthInMeters: f32) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_ShowDashboard")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_ShowDashboard", feature = "OVR+OpenVR+IVROverlay+_ShowDashboard")]
    class IVROverlay__ShowDashboard: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchOverlayToShow: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pchOverlayToShow: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_ShowKeyboard")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_ShowKeyboard", feature = "OVR+OpenVR+IVROverlay+_ShowKeyboard")]
    class IVROverlay__ShowKeyboard: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eInputMode: i32, eLineInputMode: i32, pchDescription: __il::Gc<__il::Il2CppString>, unCharMax: u32, pchExistingText: __il::Gc<__il::Il2CppString>, bUseMinimalMode: bool, uUserValue: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(eInputMode: i32, eLineInputMode: i32, pchDescription: __il::Gc<__il::Il2CppString>, unCharMax: u32, pchExistingText: __il::Gc<__il::Il2CppString>, bUseMinimalMode: bool, uUserValue: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_ShowKeyboardForOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_ShowKeyboardForOverlay", feature = "OVR+OpenVR+IVROverlay+_ShowKeyboardForOverlay")]
    class IVROverlay__ShowKeyboardForOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, eInputMode: i32, eLineInputMode: i32, pchDescription: __il::Gc<__il::Il2CppString>, unCharMax: u32, pchExistingText: __il::Gc<__il::Il2CppString>, bUseMinimalMode: bool, uUserValue: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64, eInputMode: i32, eLineInputMode: i32, pchDescription: __il::Gc<__il::Il2CppString>, unCharMax: u32, pchExistingText: __il::Gc<__il::Il2CppString>, bUseMinimalMode: bool, uUserValue: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_ShowMessageOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_ShowMessageOverlay", feature = "OVR+OpenVR+IVROverlay+_ShowMessageOverlay")]
    class IVROverlay__ShowMessageOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchText: __il::Gc<__il::Il2CppString>, pchCaption: __il::Gc<__il::Il2CppString>, pchButton0Text: __il::Gc<__il::Il2CppString>, pchButton1Text: __il::Gc<__il::Il2CppString>, pchButton2Text: __il::Gc<__il::Il2CppString>, pchButton3Text: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::VRMessageOverlayResponse;
            virtual(13) fn Invoke(pchText: __il::Gc<__il::Il2CppString>, pchCaption: __il::Gc<__il::Il2CppString>, pchButton0Text: __il::Gc<__il::Il2CppString>, pchButton1Text: __il::Gc<__il::Il2CppString>, pchButton2Text: __il::Gc<__il::Il2CppString>, pchButton3Text: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::VRMessageOverlayResponse;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVROverlay+_ShowOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVROverlay/_ShowOverlay", feature = "OVR+OpenVR+IVROverlay+_ShowOverlay")]
    class IVROverlay__ShowOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulOverlayHandle: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVROverlayError;
            virtual(13) fn Invoke(ulOverlayHandle: u64) -> crate::OVR::OpenVR::EVROverlayError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
