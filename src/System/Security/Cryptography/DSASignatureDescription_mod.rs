use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+DSASignatureDescription")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DSASignatureDescription", feature = "System+Security+Cryptography+DSASignatureDescription")]
    class DSASignatureDescription: crate::System::Security::Cryptography::SignatureDescription {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
