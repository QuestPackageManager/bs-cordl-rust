use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+PrivateKeyFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "PrivateKeyFactory", feature = "Org+BouncyCastle+Security+PrivateKeyFactory")]
    class PrivateKeyFactory: __il::Il2CppObject {
        methods {
            static fn CreateKey_Il2CppArray0(privateKeyInfoData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "CreateKey";
            static fn CreateKey_PrivateKeyInfo2(keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "CreateKey";
            static fn CreateKey_Stream1(inStr: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "CreateKey";
            static fn DecryptKey_Asn1Object3(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "DecryptKey";
            static fn DecryptKey_EncryptedPrivateKeyInfo0(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, encInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "DecryptKey";
            static fn DecryptKey_Il2CppArray1(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, encryptedPrivateKeyInfoData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "DecryptKey";
            static fn DecryptKey_Stream2(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, encryptedPrivateKeyInfoStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "DecryptKey";
            static fn EncryptKey_DerObjectIdentifier0(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<__il::Il2CppArray<u8>> = "EncryptKey";
            static fn EncryptKey_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>, passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<__il::Il2CppArray<u8>> = "EncryptKey";
            static fn GetRawKey(keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>, expectedSize: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
