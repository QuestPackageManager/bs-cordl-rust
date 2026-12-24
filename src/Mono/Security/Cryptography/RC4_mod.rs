use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+RC4")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "RC4", feature = "Mono+Security+Cryptography+RC4")]
    class RC4: crate::System::Security::Cryptography::SymmetricAlgorithm, contract = RC4_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::Mono::Security::Cryptography::RC4>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_IV() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn set_IV(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
