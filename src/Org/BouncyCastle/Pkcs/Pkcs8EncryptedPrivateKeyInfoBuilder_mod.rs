use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs8EncryptedPrivateKeyInfoBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs8EncryptedPrivateKeyInfoBuilder", feature = "Org+BouncyCastle+Pkcs+Pkcs8EncryptedPrivateKeyInfoBuilder")]
    class Pkcs8EncryptedPrivateKeyInfoBuilder: __il::Il2CppObject {
        fields {
            pub privateKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>,
        }
        methods {
            inst fn Build(encryptor: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilder>) -> __il::Gc<crate::Org::BouncyCastle::Pkcs::Pkcs8EncryptedPrivateKeyInfo>;
            ctor fn New_Il2CppArray0(privateKeyInfo: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_PrivateKeyInfo1(privateKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>);
            inst fn _ctor_Il2CppArray0(privateKeyInfo: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_PrivateKeyInfo1(privateKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>) = ".ctor";
        }
    }
}
