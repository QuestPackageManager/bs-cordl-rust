use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Core")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Core", feature = "Oculus+Platform+Core")]
    class Core: __il::Il2CppObject {
        methods {
            static fn AsyncInitialize_Dictionary_2_Il2CppString1(accessToken: __il::Gc<__il::Il2CppString>, initConfigOptions: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Oculus::Platform::InitConfigOptions, bool>>, appId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>>> = "AsyncInitialize";
            static fn AsyncInitialize_Il2CppString0(appId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PlatformInitialize>>> = "AsyncInitialize";
            static fn ForceInitialized();
            static fn GetAppIDFromConfig() -> __il::Gc<__il::Il2CppString>;
            static fn Initialize(appId: __il::Gc<__il::Il2CppString>);
            static fn IsInitialized() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn getAppID(appId: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
