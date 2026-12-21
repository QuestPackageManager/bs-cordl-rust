use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+SignatureDescription")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "SignatureDescription", feature = "System+Security+Cryptography+SignatureDescription")]
    class SignatureDescription: __il::Il2CppObject {
        fields {
            pub _strKey: __il::Gc<__il::Il2CppString>,
            pub _strDigest: __il::Gc<__il::Il2CppString>,
            pub _strFormatter: __il::Gc<__il::Il2CppString>,
            pub _strDeformatter: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_DeformatterAlgorithm(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DigestAlgorithm(value: __il::Gc<__il::Il2CppString>);
            inst fn set_FormatterAlgorithm(value: __il::Gc<__il::Il2CppString>);
            inst fn set_KeyAlgorithm(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
