use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformLogger")]
cordl_type! {
    #[il2cpp("", "PlatformLogger", feature = "PlatformLogger")]
    class PlatformLogger: __il::Il2CppObject {
        implements {
            crate::OculusStudios::Platform::Core::IPlatformLogger,
        }
        fields {
            pub logPrefix: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn LogError(message: __il::Gc<__il::Il2CppString>);
            inst fn LogInfo(message: __il::Gc<__il::Il2CppString>);
            inst fn LogSensitive(message: __il::Gc<__il::Il2CppString>);
            inst fn LogVerbose(message: __il::Gc<__il::Il2CppString>);
            inst fn LogWarning(message: __il::Gc<__il::Il2CppString>);
            ctor fn New(logPrefix: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(logPrefix: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
