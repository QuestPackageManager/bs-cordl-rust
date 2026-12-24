use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+RecipientInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "RecipientInfoGenerator", feature = "Org+BouncyCastle+Cms+RecipientInfoGenerator")]
    interface RecipientInfoGenerator, contract = RecipientInfoGenerator_Methods {
        methods {
            virtual(0) fn Generate(contentEncryptionKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientInfo>;
        }
    }
}
