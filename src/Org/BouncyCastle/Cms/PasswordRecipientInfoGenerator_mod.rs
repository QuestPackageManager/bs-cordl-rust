use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+PasswordRecipientInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "PasswordRecipientInfoGenerator", feature = "Org+BouncyCastle+Cms+PasswordRecipientInfoGenerator")]
    class PasswordRecipientInfoGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::RecipientInfoGenerator,
        }
        fields {
            pub keyDerivationAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub keyEncryptionKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
            pub keyEncryptionKeyOID: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Generate(contentEncryptionKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientInfo>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_KeyDerivationAlgorithm(value: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            inst fn set_KeyEncryptionKey(value: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>);
            inst fn set_KeyEncryptionKeyOID(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
