use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SHA512")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SHA512", feature = "System+Security+Cryptography+SHA512")]
    class SHA512: crate::System::Security::Cryptography::HashAlgorithm, contract = SHA512_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::SHA512>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
