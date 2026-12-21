use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+KeyTransRecipientInformation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "KeyTransRecipientInformation", feature = "Org+BouncyCastle+Cms+KeyTransRecipientInformation")]
    class KeyTransRecipientInformation: crate::Org::BouncyCastle::Cms::RecipientInformation {
        fields {
            pub info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyTransRecipientInfo>,
        }
        methods {
            virtual(4) fn GetContentStream(key: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>;
            inst fn GetExchangeEncryptionAlgorithmName(algo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyTransRecipientInfo>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>);
            inst fn UnwrapKey(key: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            inst fn _ctor(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyTransRecipientInfo>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>) = ".ctor";
        }
    }
}
