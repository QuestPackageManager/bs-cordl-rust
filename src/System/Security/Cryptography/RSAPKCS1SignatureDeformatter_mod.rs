use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RSAPKCS1SignatureDeformatter")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RSAPKCS1SignatureDeformatter", feature = "System+Security+Cryptography+RSAPKCS1SignatureDeformatter")]
    class RSAPKCS1SignatureDeformatter: crate::System::Security::Cryptography::AsymmetricSignatureDeformatter {
        fields {
            pub rsa: __il::Gc<crate::System::Security::Cryptography::RSA>,
            pub hashName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_AsymmetricAlgorithm1(key: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>);
            virtual(5) fn SetHashAlgorithm(strName: __il::Gc<__il::Il2CppString>);
            virtual(4) fn SetKey(key: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>);
            virtual(6) fn VerifySignature(rgbHash: __il::Gc<__il::Il2CppArray<u8>>, rgbSignature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AsymmetricAlgorithm1(key: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>) = ".ctor";
        }
    }
}
