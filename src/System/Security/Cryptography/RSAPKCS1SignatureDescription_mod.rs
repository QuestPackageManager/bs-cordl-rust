use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RSAPKCS1SignatureDescription")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RSAPKCS1SignatureDescription", feature = "System+Security+Cryptography+RSAPKCS1SignatureDescription")]
    class RSAPKCS1SignatureDescription: crate::System::Security::Cryptography::SignatureDescription, contract = RSAPKCS1SignatureDescription_Methods {
        fields {
            pub _hashAlgorithm: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(hashAlgorithm: __il::Gc<__il::Il2CppString>, digestAlgorithm: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(hashAlgorithm: __il::Gc<__il::Il2CppString>, digestAlgorithm: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
