use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+EncryptedValueBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "EncryptedValueBuilder", feature = "Org+BouncyCastle+Crmf+EncryptedValueBuilder")]
    class EncryptedValueBuilder: __il::Il2CppObject {
        fields {
            pub wrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>,
            pub encryptor: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilderWithKey>,
            pub padder: __il::Gc<crate::Org::BouncyCastle::Crmf::IEncryptedValuePadder>,
        }
        methods {
            inst fn Build_Il2CppArray0(revocationPassphrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue> = "Build";
            inst fn Build_PrivateKeyInfo2(privateKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::PrivateKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue> = "Build";
            inst fn Build_X509Certificate1(holder: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue> = "Build";
            inst fn EncryptData(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::EncryptedValue>;
            ctor fn New_IEncryptedValuePadder1(wrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>, encryptor: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilderWithKey>, padder: __il::Gc<crate::Org::BouncyCastle::Crmf::IEncryptedValuePadder>);
            ctor fn New_IKeyWrapper_ICipherBuilderWithKey0(wrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>, encryptor: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilderWithKey>);
            inst fn PadData(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_IEncryptedValuePadder1(wrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>, encryptor: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilderWithKey>, padder: __il::Gc<crate::Org::BouncyCastle::Crmf::IEncryptedValuePadder>) = ".ctor";
            inst fn _ctor_IKeyWrapper_ICipherBuilderWithKey0(wrapper: __il::Gc<crate::Org::BouncyCastle::Crypto::IKeyWrapper>, encryptor: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilderWithKey>) = ".ctor";
        }
    }
}
