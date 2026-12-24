use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+MD4")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "MD4", feature = "Mono+Security+Cryptography+MD4")]
    class MD4: crate::System::Security::Cryptography::HashAlgorithm, contract = MD4_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::Mono::Security::Cryptography::MD4>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
