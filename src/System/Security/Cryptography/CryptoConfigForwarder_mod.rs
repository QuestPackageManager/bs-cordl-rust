use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+CryptoConfigForwarder")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "CryptoConfigForwarder", feature = "System+Security+Cryptography+CryptoConfigForwarder")]
    class CryptoConfigForwarder: __il::Il2CppObject {
        methods {
            static fn CreateFromName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
