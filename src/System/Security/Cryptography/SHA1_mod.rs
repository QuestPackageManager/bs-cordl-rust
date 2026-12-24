use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SHA1")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SHA1", feature = "System+Security+Cryptography+SHA1")]
    class SHA1: crate::System::Security::Cryptography::HashAlgorithm, contract = SHA1_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::SHA1>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
