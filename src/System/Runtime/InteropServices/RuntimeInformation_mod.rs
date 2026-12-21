use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+RuntimeInformation")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "RuntimeInformation", feature = "System+Runtime+InteropServices+RuntimeInformation")]
    class RuntimeInformation: __il::Il2CppObject {
        methods {
            static fn GetOSName() -> __il::Gc<__il::Il2CppString>;
            static fn GetRuntimeArchitecture() -> __il::Gc<__il::Il2CppString>;
            static fn IsOSPlatform(osPlatform: crate::System::Runtime::InteropServices::OSPlatform) -> bool;
            static fn get_ProcessArchitecture() -> crate::System::Runtime::InteropServices::Architecture;
        }
    }
}
