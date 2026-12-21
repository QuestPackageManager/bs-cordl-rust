use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+StandalonePlatformSettings")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "StandalonePlatformSettings", feature = "Oculus+Platform+StandalonePlatformSettings")]
    class StandalonePlatformSettings: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_OculusPlatformTestUserAccessToken() -> __il::Gc<__il::Il2CppString>;
            static fn get_OculusPlatformTestUserEmail() -> __il::Gc<__il::Il2CppString>;
            static fn get_OculusPlatformTestUserPassword() -> __il::Gc<__il::Il2CppString>;
            static fn set_OculusPlatformTestUserAccessToken(value: __il::Gc<__il::Il2CppString>);
            static fn set_OculusPlatformTestUserEmail(value: __il::Gc<__il::Il2CppString>);
            static fn set_OculusPlatformTestUserPassword(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
