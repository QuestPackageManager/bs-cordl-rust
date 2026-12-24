use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+IPlatformLogger")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "IPlatformLogger", feature = "OculusStudios+Platform+Core+IPlatformLogger")]
    interface IPlatformLogger, contract = IPlatformLogger_Methods {
        methods {
            virtual(3) fn LogError(message: __il::Gc<__il::Il2CppString>);
            virtual(1) fn LogInfo(message: __il::Gc<__il::Il2CppString>);
            virtual(4) fn LogSensitive(message: __il::Gc<__il::Il2CppString>);
            virtual(0) fn LogVerbose(message: __il::Gc<__il::Il2CppString>);
            virtual(2) fn LogWarning(message: __il::Gc<__il::Il2CppString>);
        }
    }
}
