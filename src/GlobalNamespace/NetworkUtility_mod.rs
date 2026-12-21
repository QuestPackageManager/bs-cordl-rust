use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkUtility")]
cordl_type! {
    #[il2cpp("", "NetworkUtility", feature = "NetworkUtility")]
    class NetworkUtility: __il::Il2CppObject {
        methods {
            static fn DecryptName(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn EncryptName(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GenerateId() -> __il::Gc<__il::Il2CppString>;
            static fn GetHashBase64(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn Init();
        }
    }
}
