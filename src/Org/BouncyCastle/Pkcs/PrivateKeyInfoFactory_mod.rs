use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+PrivateKeyInfoFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "PrivateKeyInfoFactory", feature = "Org+BouncyCastle+Pkcs+PrivateKeyInfoFactory")]
    class PrivateKeyInfoFactory: __il::Il2CppObject {
        methods {
            static fn CreatePrivateKeyInfo_AsymmetricKeyParameter0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo> = "CreatePrivateKeyInfo";
            static fn CreatePrivateKeyInfo_AsymmetricKeyParameter_Asn1Set1(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo> = "CreatePrivateKeyInfo";
            static fn CreatePrivateKeyInfo_Il2CppArray_EncryptedPrivateKeyInfo2(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, encInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo> = "CreatePrivateKeyInfo";
            static fn CreatePrivateKeyInfo_Il2CppArray__cordl_bool_EncryptedPrivateKeyInfo3(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, wrongPkcs12Zero: bool, encInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::EncryptedPrivateKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo> = "CreatePrivateKeyInfo";
            static fn ExtractBytes(encKey: __il::Gc<__il::Il2CppArray<u8>>, _cordl_size: i32, offSet: i32, bI: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
