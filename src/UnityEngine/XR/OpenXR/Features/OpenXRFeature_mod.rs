use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRFeature", feature = "UnityEngine+XR+OpenXR+Features+OpenXRFeature")]
    class OpenXRFeature: crate::UnityEngine::ScriptableObject, contract = OpenXRFeature_Methods, marker = UnityObject {
        fields {
            pub m_enabled: bool,
            pub _failedInitialization_k__BackingField: bool,
            pub nameUi: __il::Gc<__il::Il2CppString>,
            pub version: __il::Gc<__il::Il2CppString>,
            pub featureIdInternal: __il::Gc<__il::Il2CppString>,
            pub openxrExtensionStrings: __il::Gc<__il::Il2CppString>,
            pub company: __il::Gc<__il::Il2CppString>,
            pub priority: i32,
            pub targetOpenXRApiVersion: __il::Gc<__il::Il2CppString>,
            pub required: bool,
            pub customRuntimeLoaderName: __il::Gc<__il::Il2CppString>,
            pub internalFieldsUpdated: bool,
        }
        consts {
            Library: &'static str = "UnityOpenXR";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRFeature+LoaderEvent")]
            pub LoaderEvent = crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_LoaderEvent;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRFeature+NativeEvent")]
            pub NativeEvent = crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_NativeEvent;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRFeature+StatFlags")]
            pub StatFlags = crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_StatFlags;
        }
        methods {
            virtual(27) fn Awake();
            inst fn CreateSubsystem<TDescriptor, TSubsystem>(descriptors: __il::Gc<crate::System::Collections::Generic::List_1<TDescriptor>>, id: __il::Gc<__il::Il2CppString>);
            inst fn DestroySubsystem<T>();
            inst fn GetAction_InputAction0(inputAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> u64 = "GetAction";
            inst fn GetAction_InputDevice_Il2CppString2(device: crate::UnityEngine::XR::InputDevice, usageName: __il::Gc<__il::Il2CppString>) -> u64 = "GetAction";
            inst fn GetAction_InputDevice_InputFeatureUsage1(device: crate::UnityEngine::XR::InputDevice, usage: crate::UnityEngine::XR::InputFeatureUsage) -> u64 = "GetAction";
            static fn GetCurrentAppSpace() -> u64;
            static fn GetCurrentInteractionProfile_Il2CppString1(userPath: __il::Gc<__il::Il2CppString>) -> u64 = "GetCurrentInteractionProfile";
            static fn GetCurrentInteractionProfile_u64_0(userPath: u64) -> u64 = "GetCurrentInteractionProfile";
            static fn GetEnvironmentBlendMode() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrEnvironmentBlendMode;
            static fn GetViewConfigurationTypeForRenderPass(renderPassIndex: i32) -> i32;
            static fn HookGetInstanceProcAddr_1() = "HookGetInstanceProcAddr";
            virtual(4) fn HookGetInstanceProcAddr_IntPtr0(func: crate::System::IntPtr) -> crate::System::IntPtr = "HookGetInstanceProcAddr";
            static fn Initialize();
            static fn Internal_GetAppSpace(appSpace: __il::ByRefMut<u64>) -> bool;
            static fn Internal_GetCurrentInteractionProfile(pathId: u64, interactionProfile: __il::ByRefMut<u64>) -> bool;
            static fn Internal_GetEnvironmentBlendMode() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrEnvironmentBlendMode;
            static fn Internal_GetFormFactor() -> i32;
            static fn Internal_GetProcAddressPtr(loaderDefault: bool) -> crate::System::IntPtr;
            static fn Internal_GetSessionState(oldState: __il::ByRefMut<i32>, newState: __il::ByRefMut<i32>);
            static fn Internal_GetViewConfigurationType() -> i32;
            static fn Internal_GetViewTypeFromRenderIndex(renderPassIndex: i32) -> i32;
            static fn Internal_GetXRSession(xrSession: __il::ByRefMut<u64>) -> bool;
            static fn Internal_PathToStringPtr(pathId: u64, path: __il::ByRefMut<crate::System::IntPtr>) -> bool;
            static fn Internal_SetEnvironmentBlendMode(xrEnvironmentBlendMode: crate::UnityEngine::XR::OpenXR::NativeTypes::XrEnvironmentBlendMode);
            static fn Internal_SetProcAddressPtrAndLoadStage1(func: crate::System::IntPtr);
            static fn Internal_StringToPath(str: __il::Gc<__il::Il2CppString>, pathId: __il::ByRefMut<u64>) -> bool;
            ctor fn New();
            virtual(12) fn OnAppSpaceChange(xrSpace: u64);
            virtual(26) fn OnDisable();
            virtual(25) fn OnEnable();
            virtual(24) fn OnEnabledChange();
            virtual(23) fn OnEnvironmentBlendModeChange(xrEnvironmentBlendMode: crate::UnityEngine::XR::OpenXR::NativeTypes::XrEnvironmentBlendMode);
            virtual(21) fn OnFormFactorChange(xrFormFactor: i32);
            virtual(9) fn OnInstanceCreate(xrInstance: u64) -> bool;
            virtual(18) fn OnInstanceDestroy(xrInstance: u64);
            virtual(20) fn OnInstanceLossPending(xrInstance: u64);
            virtual(14) fn OnSessionBegin(xrSession: u64);
            virtual(11) fn OnSessionCreate(xrSession: u64);
            virtual(17) fn OnSessionDestroy(xrSession: u64);
            virtual(15) fn OnSessionEnd(xrSession: u64);
            virtual(16) fn OnSessionExiting(xrSession: u64);
            virtual(19) fn OnSessionLossPending(xrSession: u64);
            virtual(13) fn OnSessionStateChange(oldState: i32, newState: i32);
            virtual(5) fn OnSubsystemCreate();
            virtual(8) fn OnSubsystemDestroy();
            virtual(6) fn OnSubsystemStart();
            virtual(7) fn OnSubsystemStop();
            virtual(10) fn OnSystemChange(xrSystem: u64);
            virtual(22) fn OnViewConfigurationTypeChange(xrViewConfigurationType: i32);
            static fn PathToString(path: u64) -> __il::Gc<__il::Il2CppString>;
            static fn ReceiveLoaderEvent(loader: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase>, e: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_LoaderEvent) -> bool;
            static fn ReceiveNativeEvent(e: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_NativeEvent, payload: u64);
            static fn RegisterStatsDescriptor(statName: __il::Gc<__il::Il2CppString>, statFlags: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_StatFlags) -> u64;
            static fn SetEnvironmentBlendMode(xrEnvironmentBlendMode: crate::UnityEngine::XR::OpenXR::NativeTypes::XrEnvironmentBlendMode);
            static fn SetStatAsFloat(statId: u64, value: f32);
            static fn SetStatAsUInt(statId: u64, value: u32);
            inst fn StartSubsystem<T>();
            inst fn StopSubsystem<T>();
            static fn StringToPath(str: __il::Gc<__il::Il2CppString>) -> u64;
            inst fn _ctor() = ".ctor";
            inst fn get_enabled() -> bool;
            inst fn get_failedInitialization() -> bool;
            static fn get_requiredFeatureFailed() -> bool;
            static fn get_xrGetInstanceProcAddr() -> crate::System::IntPtr;
            static fn runtime_RegisterStatsDescriptor(statName: __il::Gc<__il::Il2CppString>, statFlags: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_StatFlags) -> u64;
            static fn runtime_SetStatAsFloat(statId: u64, value: f32);
            static fn runtime_SetStatAsUInt(statId: u64, value: u32);
            inst fn set_enabled(value: bool);
            inst fn set_failedInitialization(value: bool);
            static fn set_requiredFeatureFailed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRFeature+LoaderEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRFeature/LoaderEvent")]
    enum OpenXRFeature_LoaderEvent: i32 {
        SubsystemCreate = 0i32,
        SubsystemDestroy = 1i32,
        SubsystemStart = 2i32,
        SubsystemStop = 3i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRFeature+NativeEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRFeature/NativeEvent")]
    enum OpenXRFeature_NativeEvent: i32 {
        XrSetupConfigValues = 0i32,
        XrSystemIdChanged = 1i32,
        XrInstanceChanged = 2i32,
        XrSessionChanged = 3i32,
        XrBeginSession = 4i32,
        XrSessionStateChanged = 5i32,
        XrChangedSpaceApp = 6i32,
        XrEndSession = 7i32,
        XrDestroySession = 8i32,
        XrDestroyInstance = 9i32,
        XrIdle = 10i32,
        XrReady = 11i32,
        XrSynchronized = 12i32,
        XrVisible = 13i32,
        XrFocused = 14i32,
        XrStopping = 15i32,
        XrExiting = 16i32,
        XrLossPending = 17i32,
        XrInstanceLossPending = 18i32,
        XrRestartRequested = 19i32,
        XrRequestRestartLoop = 20i32,
        XrRequestGetSystemLoop = 21i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRFeature+StatFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRFeature/StatFlags")]
    enum OpenXRFeature_StatFlags: i32 {
        StatOptionNone = 0i32,
        All = 1i32,
        ;
        ClearOnUpdate = All,
    }
}
