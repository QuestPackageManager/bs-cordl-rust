use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsEnvelopedGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsEnvelopedGenerator", feature = "Org+BouncyCastle+Cms+CmsEnvelopedGenerator")]
    class CmsEnvelopedGenerator: __il::Il2CppObject {
        fields {
            pub recipientInfoGenerators: __il::Gc<crate::System::Collections::IList>,
            pub _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub unprotectedAttributeGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>,
        }
        consts {
            Cast5Cbc: &'static str = "1.2.840.113533.7.66.10";
            IdeaCbc: &'static str = "1.3.6.1.4.1.188.7.1.1.2";
        }
        methods {
            inst fn AddKekRecipient_Il2CppArray0(keyAlgorithm: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>) = "AddKekRecipient";
            inst fn AddKekRecipient_KekIdentifier1(keyAlgorithm: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, kekIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekIdentifier>) = "AddKekRecipient";
            inst fn AddKeyAgreementRecipient(agreementAlgorithm: __il::Gc<__il::Il2CppString>, senderPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, senderPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, recipientCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, cekWrapAlgorithm: __il::Gc<__il::Il2CppString>);
            inst fn AddKeyAgreementRecipients(agreementAlgorithm: __il::Gc<__il::Il2CppString>, senderPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, senderPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, recipientCerts: __il::Gc<crate::System::Collections::ICollection>, cekWrapAlgorithm: __il::Gc<__il::Il2CppString>);
            inst fn AddKeyTransRecipient_AsymmetricKeyParameter_Il2CppArray1(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subKeyId: __il::Gc<__il::Il2CppArray<u8>>) = "AddKeyTransRecipient";
            inst fn AddKeyTransRecipient_X509Certificate0(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) = "AddKeyTransRecipient";
            inst fn AddPasswordRecipient(pbeKey: __il::Gc<crate::Org::BouncyCastle::Cms::CmsPbeKey>, kekAlgorithmOid: __il::Gc<__il::Il2CppString>);
            inst fn AddRecipientInfoGenerator(recipientInfoGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::RecipientInfoGenerator>);
            virtual(5) fn GenerateAsn1Parameters(encryptionOid: __il::Gc<__il::Il2CppString>, encKeyBytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            virtual(4) fn GetAlgorithmIdentifier(encryptionOid: __il::Gc<__il::Il2CppString>, encKey: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, asn1Params: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>, cipherParameters: __il::ByRefMut<__il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            ctor fn New_0();
            ctor fn New_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn get_UnprotectedAttributeGenerator() -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>;
            inst fn set_UnprotectedAttributeGenerator(value: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>);
        }
    }
}
