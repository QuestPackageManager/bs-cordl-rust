use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RIPEMD160")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RIPEMD160", feature = "System+Security+Cryptography+RIPEMD160")]
    class RIPEMD160: crate::System::Security::Cryptography::HashAlgorithm, contract = RIPEMD160_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::RIPEMD160>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
