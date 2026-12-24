use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SHA384")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SHA384", feature = "System+Security+Cryptography+SHA384")]
    class SHA384: crate::System::Security::Cryptography::HashAlgorithm, contract = SHA384_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::SHA384>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
