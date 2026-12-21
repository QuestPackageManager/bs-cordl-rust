use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+DSASignatureFormatter")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DSASignatureFormatter", feature = "System+Security+Cryptography+DSASignatureFormatter")]
    class DSASignatureFormatter: crate::System::Security::Cryptography::AsymmetricSignatureFormatter {
        fields {
            pub _oid: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
