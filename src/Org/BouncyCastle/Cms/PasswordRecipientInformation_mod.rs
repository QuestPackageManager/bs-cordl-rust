use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+PasswordRecipientInformation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "PasswordRecipientInformation", feature = "Org+BouncyCastle+Cms+PasswordRecipientInformation")]
    class PasswordRecipientInformation: crate::Org::BouncyCastle::Cms::RecipientInformation {
        fields {
            pub info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::PasswordRecipientInfo>,
        }
        methods {
            virtual(4) fn GetContentStream(key: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsTypedStream>;
            ctor fn New(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::PasswordRecipientInfo>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>);
            inst fn _ctor(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::PasswordRecipientInfo>, secureReadable: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSecureReadable>) = ".ctor";
            virtual(5) fn get_KeyDerivationAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
