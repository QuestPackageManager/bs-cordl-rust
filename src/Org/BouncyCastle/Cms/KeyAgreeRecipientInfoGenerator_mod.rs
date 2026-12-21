use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+KeyAgreeRecipientInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "KeyAgreeRecipientInfoGenerator", feature = "Org+BouncyCastle+Cms+KeyAgreeRecipientInfoGenerator")]
    class KeyAgreeRecipientInfoGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::RecipientInfoGenerator,
        }
        fields {
            pub keyAgreementOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub keyEncryptionOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub recipientCerts: __il::Gc<crate::System::Collections::IList>,
            pub senderKeyPair: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>,
        }
        methods {
            static fn CreateOriginatorPublicKey(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>;
            inst fn Generate(contentEncryptionKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientInfo>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_KeyAgreementOID(value: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            inst fn set_KeyEncryptionOID(value: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            inst fn set_RecipientCerts(value: __il::Gc<crate::System::Collections::ICollection>);
            inst fn set_SenderKeyPair(value: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>);
        }
    }
}
