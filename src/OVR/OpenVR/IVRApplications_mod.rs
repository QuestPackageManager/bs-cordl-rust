use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications", feature = "OVR+OpenVR+IVRApplications")]
    struct IVRApplications {
        fields {
            pub AddApplicationManifest: __il::Gc<crate::OVR::OpenVR::IVRApplications__AddApplicationManifest>,
            pub RemoveApplicationManifest: __il::Gc<crate::OVR::OpenVR::IVRApplications__RemoveApplicationManifest>,
            pub IsApplicationInstalled: __il::Gc<crate::OVR::OpenVR::IVRApplications__IsApplicationInstalled>,
            pub GetApplicationCount: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationCount>,
            pub GetApplicationKeyByIndex: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationKeyByIndex>,
            pub GetApplicationKeyByProcessId: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationKeyByProcessId>,
            pub LaunchApplication: __il::Gc<crate::OVR::OpenVR::IVRApplications__LaunchApplication>,
            pub LaunchTemplateApplication: __il::Gc<crate::OVR::OpenVR::IVRApplications__LaunchTemplateApplication>,
            pub LaunchApplicationFromMimeType: __il::Gc<crate::OVR::OpenVR::IVRApplications__LaunchApplicationFromMimeType>,
            pub LaunchDashboardOverlay: __il::Gc<crate::OVR::OpenVR::IVRApplications__LaunchDashboardOverlay>,
            pub CancelApplicationLaunch: __il::Gc<crate::OVR::OpenVR::IVRApplications__CancelApplicationLaunch>,
            pub IdentifyApplication: __il::Gc<crate::OVR::OpenVR::IVRApplications__IdentifyApplication>,
            pub GetApplicationProcessId: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationProcessId>,
            pub GetApplicationsErrorNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationsErrorNameFromEnum>,
            pub GetApplicationPropertyString: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationPropertyString>,
            pub GetApplicationPropertyBool: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationPropertyBool>,
            pub GetApplicationPropertyUint64: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationPropertyUint64>,
            pub SetApplicationAutoLaunch: __il::Gc<crate::OVR::OpenVR::IVRApplications__SetApplicationAutoLaunch>,
            pub GetApplicationAutoLaunch: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationAutoLaunch>,
            pub SetDefaultApplicationForMimeType: __il::Gc<crate::OVR::OpenVR::IVRApplications__SetDefaultApplicationForMimeType>,
            pub GetDefaultApplicationForMimeType: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetDefaultApplicationForMimeType>,
            pub GetApplicationSupportedMimeTypes: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationSupportedMimeTypes>,
            pub GetApplicationsThatSupportMimeType: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationsThatSupportMimeType>,
            pub GetApplicationLaunchArguments: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationLaunchArguments>,
            pub GetStartingApplication: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetStartingApplication>,
            pub GetTransitionState: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetTransitionState>,
            pub PerformApplicationPrelaunchCheck: __il::Gc<crate::OVR::OpenVR::IVRApplications__PerformApplicationPrelaunchCheck>,
            pub GetApplicationsTransitionStateNameFromEnum: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetApplicationsTransitionStateNameFromEnum>,
            pub IsQuitUserPromptRequested: __il::Gc<crate::OVR::OpenVR::IVRApplications__IsQuitUserPromptRequested>,
            pub LaunchInternalProcess: __il::Gc<crate::OVR::OpenVR::IVRApplications__LaunchInternalProcess>,
            pub GetCurrentSceneProcessId: __il::Gc<crate::OVR::OpenVR::IVRApplications__GetCurrentSceneProcessId>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_AddApplicationManifest")]
            pub _AddApplicationManifest = crate::OVR::OpenVR::IVRApplications__AddApplicationManifest;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_CancelApplicationLaunch")]
            pub _CancelApplicationLaunch = crate::OVR::OpenVR::IVRApplications__CancelApplicationLaunch;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationAutoLaunch")]
            pub _GetApplicationAutoLaunch = crate::OVR::OpenVR::IVRApplications__GetApplicationAutoLaunch;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationCount")]
            pub _GetApplicationCount = crate::OVR::OpenVR::IVRApplications__GetApplicationCount;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationKeyByIndex")]
            pub _GetApplicationKeyByIndex = crate::OVR::OpenVR::IVRApplications__GetApplicationKeyByIndex;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationKeyByProcessId")]
            pub _GetApplicationKeyByProcessId = crate::OVR::OpenVR::IVRApplications__GetApplicationKeyByProcessId;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationLaunchArguments")]
            pub _GetApplicationLaunchArguments = crate::OVR::OpenVR::IVRApplications__GetApplicationLaunchArguments;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationProcessId")]
            pub _GetApplicationProcessId = crate::OVR::OpenVR::IVRApplications__GetApplicationProcessId;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationPropertyBool")]
            pub _GetApplicationPropertyBool = crate::OVR::OpenVR::IVRApplications__GetApplicationPropertyBool;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationPropertyString")]
            pub _GetApplicationPropertyString = crate::OVR::OpenVR::IVRApplications__GetApplicationPropertyString;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationPropertyUint64")]
            pub _GetApplicationPropertyUint64 = crate::OVR::OpenVR::IVRApplications__GetApplicationPropertyUint64;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationSupportedMimeTypes")]
            pub _GetApplicationSupportedMimeTypes = crate::OVR::OpenVR::IVRApplications__GetApplicationSupportedMimeTypes;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationsErrorNameFromEnum")]
            pub _GetApplicationsErrorNameFromEnum = crate::OVR::OpenVR::IVRApplications__GetApplicationsErrorNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationsThatSupportMimeType")]
            pub _GetApplicationsThatSupportMimeType = crate::OVR::OpenVR::IVRApplications__GetApplicationsThatSupportMimeType;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetApplicationsTransitionStateNameFromEnum")]
            pub _GetApplicationsTransitionStateNameFromEnum = crate::OVR::OpenVR::IVRApplications__GetApplicationsTransitionStateNameFromEnum;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetCurrentSceneProcessId")]
            pub _GetCurrentSceneProcessId = crate::OVR::OpenVR::IVRApplications__GetCurrentSceneProcessId;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetDefaultApplicationForMimeType")]
            pub _GetDefaultApplicationForMimeType = crate::OVR::OpenVR::IVRApplications__GetDefaultApplicationForMimeType;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetStartingApplication")]
            pub _GetStartingApplication = crate::OVR::OpenVR::IVRApplications__GetStartingApplication;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_GetTransitionState")]
            pub _GetTransitionState = crate::OVR::OpenVR::IVRApplications__GetTransitionState;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_IdentifyApplication")]
            pub _IdentifyApplication = crate::OVR::OpenVR::IVRApplications__IdentifyApplication;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_IsApplicationInstalled")]
            pub _IsApplicationInstalled = crate::OVR::OpenVR::IVRApplications__IsApplicationInstalled;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_IsQuitUserPromptRequested")]
            pub _IsQuitUserPromptRequested = crate::OVR::OpenVR::IVRApplications__IsQuitUserPromptRequested;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_LaunchApplication")]
            pub _LaunchApplication = crate::OVR::OpenVR::IVRApplications__LaunchApplication;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_LaunchApplicationFromMimeType")]
            pub _LaunchApplicationFromMimeType = crate::OVR::OpenVR::IVRApplications__LaunchApplicationFromMimeType;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_LaunchDashboardOverlay")]
            pub _LaunchDashboardOverlay = crate::OVR::OpenVR::IVRApplications__LaunchDashboardOverlay;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_LaunchInternalProcess")]
            pub _LaunchInternalProcess = crate::OVR::OpenVR::IVRApplications__LaunchInternalProcess;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_LaunchTemplateApplication")]
            pub _LaunchTemplateApplication = crate::OVR::OpenVR::IVRApplications__LaunchTemplateApplication;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_PerformApplicationPrelaunchCheck")]
            pub _PerformApplicationPrelaunchCheck = crate::OVR::OpenVR::IVRApplications__PerformApplicationPrelaunchCheck;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_RemoveApplicationManifest")]
            pub _RemoveApplicationManifest = crate::OVR::OpenVR::IVRApplications__RemoveApplicationManifest;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_SetApplicationAutoLaunch")]
            pub _SetApplicationAutoLaunch = crate::OVR::OpenVR::IVRApplications__SetApplicationAutoLaunch;
            #[cfg(feature = "OVR+OpenVR+IVRApplications+_SetDefaultApplicationForMimeType")]
            pub _SetDefaultApplicationForMimeType = crate::OVR::OpenVR::IVRApplications__SetDefaultApplicationForMimeType;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_AddApplicationManifest")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_AddApplicationManifest", feature = "OVR+OpenVR+IVRApplications+_AddApplicationManifest")]
    class IVRApplications__AddApplicationManifest: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchApplicationManifestFullPath: __il::Gc<__il::Il2CppString>, bTemporary: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchApplicationManifestFullPath: __il::Gc<__il::Il2CppString>, bTemporary: bool) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_CancelApplicationLaunch")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_CancelApplicationLaunch", feature = "OVR+OpenVR+IVRApplications+_CancelApplicationLaunch")]
    class IVRApplications__CancelApplicationLaunch: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationAutoLaunch")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationAutoLaunch", feature = "OVR+OpenVR+IVRApplications+_GetApplicationAutoLaunch")]
    class IVRApplications__GetApplicationAutoLaunch: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationCount")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationCount", feature = "OVR+OpenVR+IVRApplications+_GetApplicationCount")]
    class IVRApplications__GetApplicationCount: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke() -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationKeyByIndex")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationKeyByIndex", feature = "OVR+OpenVR+IVRApplications+_GetApplicationKeyByIndex")]
    class IVRApplications__GetApplicationKeyByIndex: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unApplicationIndex: u32, pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(unApplicationIndex: u32, pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationKeyByProcessId")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationKeyByProcessId", feature = "OVR+OpenVR+IVRApplications+_GetApplicationKeyByProcessId")]
    class IVRApplications__GetApplicationKeyByProcessId: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unProcessId: u32, pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(unProcessId: u32, pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationLaunchArguments")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationLaunchArguments", feature = "OVR+OpenVR+IVRApplications+_GetApplicationLaunchArguments")]
    class IVRApplications__GetApplicationLaunchArguments: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unHandle: u32, pchArgs: __il::Gc<crate::System::Text::StringBuilder>, unArgs: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(unHandle: u32, pchArgs: __il::Gc<crate::System::Text::StringBuilder>, unArgs: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationProcessId")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationProcessId", feature = "OVR+OpenVR+IVRApplications+_GetApplicationProcessId")]
    class IVRApplications__GetApplicationProcessId: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationPropertyBool")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationPropertyBool", feature = "OVR+OpenVR+IVRApplications+_GetApplicationPropertyBool")]
    class IVRApplications__GetApplicationPropertyBool: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, eProperty: crate::OVR::OpenVR::EVRApplicationProperty, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>, result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>, eProperty: crate::OVR::OpenVR::EVRApplicationProperty, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationPropertyString")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationPropertyString", feature = "OVR+OpenVR+IVRApplications+_GetApplicationPropertyString")]
    class IVRApplications__GetApplicationPropertyString: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, eProperty: crate::OVR::OpenVR::EVRApplicationProperty, pchPropertyValueBuffer: __il::Gc<crate::System::Text::StringBuilder>, unPropertyValueBufferLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>, eProperty: crate::OVR::OpenVR::EVRApplicationProperty, pchPropertyValueBuffer: __il::Gc<crate::System::Text::StringBuilder>, unPropertyValueBufferLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationPropertyUint64")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationPropertyUint64", feature = "OVR+OpenVR+IVRApplications+_GetApplicationPropertyUint64")]
    class IVRApplications__GetApplicationPropertyUint64: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, eProperty: crate::OVR::OpenVR::EVRApplicationProperty, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>, result: __il::Gc<crate::System::IAsyncResult>) -> u64;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>, eProperty: crate::OVR::OpenVR::EVRApplicationProperty, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>) -> u64;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationSupportedMimeTypes")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationSupportedMimeTypes", feature = "OVR+OpenVR+IVRApplications+_GetApplicationSupportedMimeTypes")]
    class IVRApplications__GetApplicationSupportedMimeTypes: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, pchMimeTypesBuffer: __il::Gc<crate::System::Text::StringBuilder>, unMimeTypesBuffer: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>, pchMimeTypesBuffer: __il::Gc<crate::System::Text::StringBuilder>, unMimeTypesBuffer: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationsErrorNameFromEnum")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationsErrorNameFromEnum", feature = "OVR+OpenVR+IVRApplications+_GetApplicationsErrorNameFromEnum")]
    class IVRApplications__GetApplicationsErrorNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(error: crate::OVR::OpenVR::EVRApplicationError, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(error: crate::OVR::OpenVR::EVRApplicationError) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationsThatSupportMimeType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationsThatSupportMimeType", feature = "OVR+OpenVR+IVRApplications+_GetApplicationsThatSupportMimeType")]
    class IVRApplications__GetApplicationsThatSupportMimeType: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchMimeType: __il::Gc<__il::Il2CppString>, pchAppKeysThatSupportBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeysThatSupportBuffer: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchMimeType: __il::Gc<__il::Il2CppString>, pchAppKeysThatSupportBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeysThatSupportBuffer: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetApplicationsTransitionStateNameFromEnum"
)]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetApplicationsTransitionStateNameFromEnum", feature = "OVR+OpenVR+IVRApplications+_GetApplicationsTransitionStateNameFromEnum")]
    class IVRApplications__GetApplicationsTransitionStateNameFromEnum: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(state: crate::OVR::OpenVR::EVRApplicationTransitionState, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(state: crate::OVR::OpenVR::EVRApplicationTransitionState) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetCurrentSceneProcessId")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetCurrentSceneProcessId", feature = "OVR+OpenVR+IVRApplications+_GetCurrentSceneProcessId")]
    class IVRApplications__GetCurrentSceneProcessId: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke() -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetDefaultApplicationForMimeType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetDefaultApplicationForMimeType", feature = "OVR+OpenVR+IVRApplications+_GetDefaultApplicationForMimeType")]
    class IVRApplications__GetDefaultApplicationForMimeType: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchMimeType: __il::Gc<__il::Il2CppString>, pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchMimeType: __il::Gc<__il::Il2CppString>, pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetStartingApplication")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetStartingApplication", feature = "OVR+OpenVR+IVRApplications+_GetStartingApplication")]
    class IVRApplications__GetStartingApplication: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_GetTransitionState")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_GetTransitionState", feature = "OVR+OpenVR+IVRApplications+_GetTransitionState")]
    class IVRApplications__GetTransitionState: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationTransitionState;
            virtual(13) fn Invoke() -> crate::OVR::OpenVR::EVRApplicationTransitionState;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_IdentifyApplication")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_IdentifyApplication", feature = "OVR+OpenVR+IVRApplications+_IdentifyApplication")]
    class IVRApplications__IdentifyApplication: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(unProcessId: u32, pchAppKey: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(unProcessId: u32, pchAppKey: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_IsApplicationInstalled")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_IsApplicationInstalled", feature = "OVR+OpenVR+IVRApplications+_IsApplicationInstalled")]
    class IVRApplications__IsApplicationInstalled: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_IsQuitUserPromptRequested")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_IsQuitUserPromptRequested", feature = "OVR+OpenVR+IVRApplications+_IsQuitUserPromptRequested")]
    class IVRApplications__IsQuitUserPromptRequested: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_LaunchApplication")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_LaunchApplication", feature = "OVR+OpenVR+IVRApplications+_LaunchApplication")]
    class IVRApplications__LaunchApplication: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_LaunchApplicationFromMimeType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_LaunchApplicationFromMimeType", feature = "OVR+OpenVR+IVRApplications+_LaunchApplicationFromMimeType")]
    class IVRApplications__LaunchApplicationFromMimeType: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchMimeType: __il::Gc<__il::Il2CppString>, pchArgs: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchMimeType: __il::Gc<__il::Il2CppString>, pchArgs: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_LaunchDashboardOverlay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_LaunchDashboardOverlay", feature = "OVR+OpenVR+IVRApplications+_LaunchDashboardOverlay")]
    class IVRApplications__LaunchDashboardOverlay: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_LaunchInternalProcess")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_LaunchInternalProcess", feature = "OVR+OpenVR+IVRApplications+_LaunchInternalProcess")]
    class IVRApplications__LaunchInternalProcess: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchBinaryPath: __il::Gc<__il::Il2CppString>, pchArguments: __il::Gc<__il::Il2CppString>, pchWorkingDirectory: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchBinaryPath: __il::Gc<__il::Il2CppString>, pchArguments: __il::Gc<__il::Il2CppString>, pchWorkingDirectory: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_LaunchTemplateApplication")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_LaunchTemplateApplication", feature = "OVR+OpenVR+IVRApplications+_LaunchTemplateApplication")]
    class IVRApplications__LaunchTemplateApplication: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchTemplateAppKey: __il::Gc<__il::Il2CppString>, pchNewAppKey: __il::Gc<__il::Il2CppString>, pKeys: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::AppOverrideKeys_t>>, unKeys: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchTemplateAppKey: __il::Gc<__il::Il2CppString>, pchNewAppKey: __il::Gc<__il::Il2CppString>, pKeys: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::AppOverrideKeys_t>>, unKeys: u32) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_PerformApplicationPrelaunchCheck")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_PerformApplicationPrelaunchCheck", feature = "OVR+OpenVR+IVRApplications+_PerformApplicationPrelaunchCheck")]
    class IVRApplications__PerformApplicationPrelaunchCheck: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_RemoveApplicationManifest")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_RemoveApplicationManifest", feature = "OVR+OpenVR+IVRApplications+_RemoveApplicationManifest")]
    class IVRApplications__RemoveApplicationManifest: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchApplicationManifestFullPath: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchApplicationManifestFullPath: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_SetApplicationAutoLaunch")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_SetApplicationAutoLaunch", feature = "OVR+OpenVR+IVRApplications+_SetApplicationAutoLaunch")]
    class IVRApplications__SetApplicationAutoLaunch: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, bAutoLaunch: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>, bAutoLaunch: bool) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRApplications+_SetDefaultApplicationForMimeType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRApplications/_SetDefaultApplicationForMimeType", feature = "OVR+OpenVR+IVRApplications+_SetDefaultApplicationForMimeType")]
    class IVRApplications__SetDefaultApplicationForMimeType: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchAppKey: __il::Gc<__il::Il2CppString>, pchMimeType: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRApplicationError;
            virtual(13) fn Invoke(pchAppKey: __il::Gc<__il::Il2CppString>, pchMimeType: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
