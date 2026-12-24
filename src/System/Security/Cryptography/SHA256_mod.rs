use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SHA256")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SHA256", feature = "System+Security+Cryptography+SHA256")]
    class SHA256: crate::System::Security::Cryptography::HashAlgorithm, contract = SHA256_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::SHA256>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
