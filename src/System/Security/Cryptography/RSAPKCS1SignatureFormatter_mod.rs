use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RSAPKCS1SignatureFormatter")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RSAPKCS1SignatureFormatter", feature = "System+Security+Cryptography+RSAPKCS1SignatureFormatter")]
    class RSAPKCS1SignatureFormatter: crate::System::Security::Cryptography::AsymmetricSignatureFormatter {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
