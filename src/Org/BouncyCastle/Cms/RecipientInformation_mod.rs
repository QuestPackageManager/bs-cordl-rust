use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+RecipientInformation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "RecipientInformation", feature = "Org+BouncyCastle+Cms+RecipientInformation")]
    class RecipientInformation: __il::Il2CppObject, contract = RecipientInformation_Methods {
        fields {
            pub rid: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientID>,
            pub keyEncAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>,
            pub resultMac: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetContent(key: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetContentAlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn GetContentFromSessionKey(sKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>;
            abstract(4) fn GetContentStream(key: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>;
            inst fn GetMac() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(keyEncAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>);
            inst fn _ctor(keyEncAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>) = ".ctor";
            inst fn get_KeyEncryptionAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_KeyEncryptionAlgParams() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn get_KeyEncryptionAlgorithmID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_RecipientID() -> __il::Gc<crate::Org::BouncyCastle::Cms::RecipientID>;
        }
    }
}
