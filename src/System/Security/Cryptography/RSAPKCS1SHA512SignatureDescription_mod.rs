use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RSAPKCS1SHA512SignatureDescription")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RSAPKCS1SHA512SignatureDescription", feature = "System+Security+Cryptography+RSAPKCS1SHA512SignatureDescription")]
    class RSAPKCS1SHA512SignatureDescription: crate::System::Security::Cryptography::RSAPKCS1SignatureDescription {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
