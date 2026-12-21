use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+OpenVRInterop")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "OpenVRInterop", feature = "OVR+OpenVR+OpenVRInterop")]
    class OpenVRInterop: __il::Il2CppObject {
        methods {
            static fn GetGenericInterface(pchInterfaceVersion: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRInitError>) -> crate::System::IntPtr;
            static fn GetInitToken() -> u32;
            static fn GetStringForHmdError(error: crate::OVR::OpenVR::EVRInitError) -> crate::System::IntPtr;
            static fn InitInternal(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRInitError>, eApplicationType: crate::OVR::OpenVR::EVRApplicationType) -> u32;
            static fn InitInternal2(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRInitError>, eApplicationType: crate::OVR::OpenVR::EVRApplicationType, pStartupInfo: __il::Gc<__il::Il2CppString>) -> u32;
            static fn IsHmdPresent() -> bool;
            static fn IsInterfaceVersionValid(pchInterfaceVersion: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsRuntimeInstalled() -> bool;
            ctor fn New();
            static fn ShutdownInternal();
            inst fn _ctor() = ".ctor";
        }
    }
}
