use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+EncryptedPrivateKeyInfoFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "EncryptedPrivateKeyInfoFactory", feature = "Org+BouncyCastle+Pkcs+EncryptedPrivateKeyInfoFactory")]
    class EncryptedPrivateKeyInfoFactory: __il::Il2CppObject {
        methods {
            static fn CreateEncryptedPrivateKeyInfo_DerObjectIdentifier_DerObjectIdentifier_Il2CppArray_i32_SecureRandom_AsymmetricKeyParameter3(cipherAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, prfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo> = "CreateEncryptedPrivateKeyInfo";
            static fn CreateEncryptedPrivateKeyInfo_DerObjectIdentifier_DerObjectIdentifier_Il2CppArray_i32_SecureRandom_PrivateKeyInfo4(cipherAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, prfAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo> = "CreateEncryptedPrivateKeyInfo";
            static fn CreateEncryptedPrivateKeyInfo_DerObjectIdentifier_Il2CppArray_i32_AsymmetricKeyParameter0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo> = "CreateEncryptedPrivateKeyInfo";
            static fn CreateEncryptedPrivateKeyInfo_Il2CppString_Il2CppArray_i32_AsymmetricKeyParameter1(algorithm: __il::Gc<__il::Il2CppString>, passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo> = "CreateEncryptedPrivateKeyInfo";
            static fn CreateEncryptedPrivateKeyInfo_Il2CppString_Il2CppArray_i32_PrivateKeyInfo2(algorithm: __il::Gc<__il::Il2CppString>, passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo> = "CreateEncryptedPrivateKeyInfo";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
