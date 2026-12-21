use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRApplications")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRApplications", feature = "OVR+OpenVR+CVRApplications")]
    class CVRApplications: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRApplications,
        }
        methods {
            inst fn AddApplicationManifest(pchApplicationManifestFullPath: __il::Gc<__il::Il2CppString>, bTemporary: bool) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn CancelApplicationLaunch(pchAppKey: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetApplicationAutoLaunch(pchAppKey: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetApplicationCount() -> u32;
            inst fn GetApplicationKeyByIndex(unApplicationIndex: u32, pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn GetApplicationKeyByProcessId(unProcessId: u32, pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn GetApplicationLaunchArguments(unHandle: u32, pchArgs: __il::Gc<crate::System::Text::StringBuilder>, unArgs: u32) -> u32;
            inst fn GetApplicationProcessId(pchAppKey: __il::Gc<__il::Il2CppString>) -> u32;
            inst fn GetApplicationPropertyBool(pchAppKey: __il::Gc<__il::Il2CppString>, eProperty: crate::OVR::OpenVR::EVRApplicationProperty, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>) -> bool;
            inst fn GetApplicationPropertyString(pchAppKey: __il::Gc<__il::Il2CppString>, eProperty: crate::OVR::OpenVR::EVRApplicationProperty, pchPropertyValueBuffer: __il::Gc<crate::System::Text::StringBuilder>, unPropertyValueBufferLen: u32, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>) -> u32;
            inst fn GetApplicationPropertyUint64(pchAppKey: __il::Gc<__il::Il2CppString>, eProperty: crate::OVR::OpenVR::EVRApplicationProperty, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRApplicationError>) -> u64;
            inst fn GetApplicationSupportedMimeTypes(pchAppKey: __il::Gc<__il::Il2CppString>, pchMimeTypesBuffer: __il::Gc<crate::System::Text::StringBuilder>, unMimeTypesBuffer: u32) -> bool;
            inst fn GetApplicationsErrorNameFromEnum(error: crate::OVR::OpenVR::EVRApplicationError) -> __il::Gc<__il::Il2CppString>;
            inst fn GetApplicationsThatSupportMimeType(pchMimeType: __il::Gc<__il::Il2CppString>, pchAppKeysThatSupportBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeysThatSupportBuffer: u32) -> u32;
            inst fn GetApplicationsTransitionStateNameFromEnum(state: crate::OVR::OpenVR::EVRApplicationTransitionState) -> __il::Gc<__il::Il2CppString>;
            inst fn GetCurrentSceneProcessId() -> u32;
            inst fn GetDefaultApplicationForMimeType(pchMimeType: __il::Gc<__il::Il2CppString>, pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32) -> bool;
            inst fn GetStartingApplication(pchAppKeyBuffer: __il::Gc<crate::System::Text::StringBuilder>, unAppKeyBufferLen: u32) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn GetTransitionState() -> crate::OVR::OpenVR::EVRApplicationTransitionState;
            inst fn IdentifyApplication(unProcessId: u32, pchAppKey: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn IsApplicationInstalled(pchAppKey: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsQuitUserPromptRequested() -> bool;
            inst fn LaunchApplication(pchAppKey: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn LaunchApplicationFromMimeType(pchMimeType: __il::Gc<__il::Il2CppString>, pchArgs: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn LaunchDashboardOverlay(pchAppKey: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn LaunchInternalProcess(pchBinaryPath: __il::Gc<__il::Il2CppString>, pchArguments: __il::Gc<__il::Il2CppString>, pchWorkingDirectory: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn LaunchTemplateApplication(pchTemplateAppKey: __il::Gc<__il::Il2CppString>, pchNewAppKey: __il::Gc<__il::Il2CppString>, pKeys: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::AppOverrideKeys_t>>) -> crate::OVR::OpenVR::EVRApplicationError;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn PerformApplicationPrelaunchCheck(pchAppKey: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn RemoveApplicationManifest(pchApplicationManifestFullPath: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn SetApplicationAutoLaunch(pchAppKey: __il::Gc<__il::Il2CppString>, bAutoLaunch: bool) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn SetDefaultApplicationForMimeType(pchAppKey: __il::Gc<__il::Il2CppString>, pchMimeType: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRApplicationError;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
