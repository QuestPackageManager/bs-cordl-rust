use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+MD5")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "MD5", feature = "System+Security+Cryptography+MD5")]
    class MD5: crate::System::Security::Cryptography::HashAlgorithm, contract = MD5_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::MD5>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
