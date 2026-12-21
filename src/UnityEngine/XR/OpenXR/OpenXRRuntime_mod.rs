use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRRuntime")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRRuntime", feature = "UnityEngine+XR+OpenXR+OpenXRRuntime")]
    class OpenXRRuntime: __il::Il2CppObject {
        consts {
            LibraryName: &'static str = "UnityOpenXR";
        }
        methods {
            static fn GetAvailableExtensions() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetEnabledExtensions() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetExtensionVersion(extensionName: __il::Gc<__il::Il2CppString>) -> u32;
            static fn GetLastError(error: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn Internal_GetAPIVersion(major: __il::ByRefMut<u16>, minor: __il::ByRefMut<u16>, patch: __il::ByRefMut<u32>) -> bool;
            static fn Internal_GetAvailableExtensionCount() -> u32;
            static fn Internal_GetAvailableExtensionName(index: u32, extensionName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn Internal_GetAvailableExtensionNamePtr(index: u32, extensionName: __il::ByRefMut<crate::System::IntPtr>) -> bool;
            static fn Internal_GetEnabledExtensionCount() -> u32;
            static fn Internal_GetEnabledExtensionName(index: u32, extensionName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn Internal_GetEnabledExtensionNamePtr(index: u32, outName: __il::ByRefMut<crate::System::IntPtr>) -> bool;
            static fn Internal_GetExtensionVersion(extensionName: __il::Gc<__il::Il2CppString>) -> u32;
            static fn Internal_GetLastError(error: __il::ByRefMut<crate::System::IntPtr>) -> bool;
            static fn Internal_GetPluginVersion(pluginVersionPtr: __il::ByRefMut<crate::System::IntPtr>) -> bool;
            static fn Internal_GetRuntimeName(runtimeNamePtr: __il::ByRefMut<crate::System::IntPtr>) -> bool;
            static fn Internal_GetRuntimeVersion(major: __il::ByRefMut<u16>, minor: __il::ByRefMut<u16>, patch: __il::ByRefMut<u32>) -> bool;
            static fn Internal_GetSoftRestartLoopAtInitialization() -> bool;
            static fn Internal_IsExtensionEnabled(extensionName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Internal_IsExtensionRequested(extensionName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Internal_SetSoftRestartLoopAtInitialization(value: bool);
            static fn InvokeEvent(func: __il::Gc<crate::System::Func_1<bool>>) -> bool;
            static fn IsExtensionEnabled_Il2CppString0(extensionName: __il::Gc<__il::Il2CppString>) -> bool = "IsExtensionEnabled";
            static fn IsExtensionEnabled_Il2CppString1(extension: __il::Gc<__il::Il2CppString>, featureName: __il::Gc<__il::Il2CppString>) -> bool = "IsExtensionEnabled";
            static fn IsExtensionRequested(extensionName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn LogLastError();
            static fn ShouldQuit() -> bool;
            static fn ShouldRestart() -> bool;
            static fn add_wantsToQuit(value: __il::Gc<crate::System::Func_1<bool>>);
            static fn add_wantsToRestart(value: __il::Gc<crate::System::Func_1<bool>>);
            static fn get_apiVersion() -> __il::Gc<__il::Il2CppString>;
            static fn get_name() -> __il::Gc<__il::Il2CppString>;
            static fn get_pluginVersion() -> __il::Gc<__il::Il2CppString>;
            static fn get_retryInitializationOnFormFactorErrors() -> bool;
            static fn get_version() -> __il::Gc<__il::Il2CppString>;
            static fn isRuntimeAPIVersionGreaterThan1_1() -> bool;
            static fn remove_wantsToQuit(value: __il::Gc<crate::System::Func_1<bool>>);
            static fn remove_wantsToRestart(value: __il::Gc<crate::System::Func_1<bool>>);
            static fn set_retryInitializationOnFormFactorErrors(value: bool);
        }
    }
}
