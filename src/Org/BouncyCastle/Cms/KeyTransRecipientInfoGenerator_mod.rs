use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+KeyTransRecipientInfoGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "KeyTransRecipientInfoGenerator", feature = "Org+BouncyCastle+Cms+KeyTransRecipientInfoGenerator")]
    class KeyTransRecipientInfoGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::RecipientInfoGenerator,
        }
        fields {
            pub recipientTbsCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure>,
            pub recipientPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub subjectKeyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub info: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
            pub issuerAndSerialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn Generate(contentEncryptionKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientInfo>;
            virtual(6) fn GenerateWrappedKey(contentEncryptionKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_Il2CppArray2(subjectKeyIdentifier: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_IssuerAndSerialNumber1(issuerAndSerialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray2(subjectKeyIdentifier: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_IssuerAndSerialNumber1(issuerAndSerialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>) = ".ctor";
            virtual(5) fn get_AlgorithmDetails() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn set_RecipientCert(value: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn set_RecipientPublicKey(value: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn set_SubjectKeyIdentifier(value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
        }
    }
}
