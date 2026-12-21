use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+KekRecipientInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "KekRecipientInfoGenerator", feature = "Org+BouncyCastle+Cms+KekRecipientInfoGenerator")]
    class KekRecipientInfoGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::RecipientInfoGenerator,
        }
        fields {
            pub keyEncryptionKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
            pub keyEncryptionKeyOID: __il::Gc<__il::Il2CppString>,
            pub kekIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekIdentifier>,
            pub keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
        }
        methods {
            static fn DetermineKeyEncAlg(algorithm: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn Generate(contentEncryptionKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientInfo>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_KekIdentifier(value: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekIdentifier>);
            inst fn set_KeyEncryptionKey(value: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>);
            inst fn set_KeyEncryptionKeyOID(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
