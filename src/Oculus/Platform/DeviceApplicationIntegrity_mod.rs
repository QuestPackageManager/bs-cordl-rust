use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+DeviceApplicationIntegrity")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "DeviceApplicationIntegrity", feature = "Oculus+Platform+DeviceApplicationIntegrity")]
    class DeviceApplicationIntegrity: __il::Il2CppObject {
        methods {
            static fn GetIntegrityToken(challenge_nonce: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
