use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs8EncryptedPrivateKeyInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs8EncryptedPrivateKeyInfo", feature = "Org+BouncyCastle+Pkcs+Pkcs8EncryptedPrivateKeyInfo")]
    class Pkcs8EncryptedPrivateKeyInfo: __il::Il2CppObject {
        fields {
            pub encryptedPrivateKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo>,
        }
        methods {
            inst fn DecryptPrivateKeyInfo(inputDecryptorProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IDecryptorBuilderProvider>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetEncryptedData() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_EncryptedPrivateKeyInfo0(encryptedPrivateKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo>);
            ctor fn New_Il2CppArray1(encryptedPrivateKeyInfo: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn ToAsn1Structure() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo>;
            inst fn _ctor_EncryptedPrivateKeyInfo0(encryptedPrivateKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo>) = ".ctor";
            inst fn _ctor_Il2CppArray1(encryptedPrivateKeyInfo: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            static fn parseBytes(pkcs8Encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo>;
        }
    }
}
