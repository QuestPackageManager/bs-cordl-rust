use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+Aes")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "Aes", feature = "System+Security+Cryptography+Aes")]
    class Aes: crate::System::Security::Cryptography::SymmetricAlgorithm, contract = Aes_Methods {
        methods {
            static fn Create_0() -> __il::Gc<crate::System::Security::Cryptography::Aes> = "Create";
            static fn Create_Il2CppString1(algorithmName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::Cryptography::Aes> = "Create";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
