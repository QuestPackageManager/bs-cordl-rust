use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RSAPKCS1SHA1SignatureDescription")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RSAPKCS1SHA1SignatureDescription", feature = "System+Security+Cryptography+RSAPKCS1SHA1SignatureDescription")]
    class RSAPKCS1SHA1SignatureDescription: crate::System::Security::Cryptography::RSAPKCS1SignatureDescription {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
