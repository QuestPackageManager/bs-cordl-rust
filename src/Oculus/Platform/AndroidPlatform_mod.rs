use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+AndroidPlatform")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "AndroidPlatform", feature = "Oculus+Platform+AndroidPlatform")]
    class AndroidPlatform: __il::Il2CppObject {
        methods {
            inst fn AsyncInitialize(appId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>>>;
            inst fn Initialize(appId: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
