use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedDataGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedDataGenerator", feature = "Org+BouncyCastle+Cms+CmsSignedDataGenerator")]
    class CmsSignedDataGenerator: crate::Org::BouncyCastle::Cms::CmsSignedGenerator {
        fields {
            pub signerInfs: __il::Gc<crate::System::Collections::IList>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Cms+CmsSignedDataGenerator+SignerInf")]
            pub SignerInf = crate::Org::BouncyCastle::Cms::CmsSignedDataGenerator_SignerInf;
        }
        methods {
            inst fn AddSignerInfoGenerator(signerInfoGenerator: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInfoGenerator>);
            inst fn AddSigner_Il2CppArray2(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, digestOID: __il::Gc<__il::Il2CppString>) = "AddSigner";
            inst fn AddSigner_Il2CppArray_AttributeTable_AttributeTable6(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, digestOID: __il::Gc<__il::Il2CppString>, signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>, unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = "AddSigner";
            inst fn AddSigner_Il2CppArray_CmsAttributeTableGenerator_CmsAttributeTableGenerator10(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, digestOID: __il::Gc<__il::Il2CppString>, signedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = "AddSigner";
            inst fn AddSigner_Il2CppArray_Il2CppString3(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, encryptionOID: __il::Gc<__il::Il2CppString>, digestOID: __il::Gc<__il::Il2CppString>) = "AddSigner";
            inst fn AddSigner_Il2CppArray_Il2CppString_AttributeTable_AttributeTable7(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, encryptionOID: __il::Gc<__il::Il2CppString>, digestOID: __il::Gc<__il::Il2CppString>, signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>, unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = "AddSigner";
            inst fn AddSigner_Il2CppArray_Il2CppString_CmsAttributeTableGenerator_CmsAttributeTableGenerator11(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, subjectKeyID: __il::Gc<__il::Il2CppArray<u8>>, encryptionOID: __il::Gc<__il::Il2CppString>, digestOID: __il::Gc<__il::Il2CppString>, signedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = "AddSigner";
            inst fn AddSigner_X509Certificate0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOID: __il::Gc<__il::Il2CppString>) = "AddSigner";
            inst fn AddSigner_X509Certificate_AttributeTable_AttributeTable4(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOID: __il::Gc<__il::Il2CppString>, signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>, unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = "AddSigner";
            inst fn AddSigner_X509Certificate_CmsAttributeTableGenerator_CmsAttributeTableGenerator8(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOID: __il::Gc<__il::Il2CppString>, signedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = "AddSigner";
            inst fn AddSigner_X509Certificate_Il2CppString1(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, encryptionOID: __il::Gc<__il::Il2CppString>, digestOID: __il::Gc<__il::Il2CppString>) = "AddSigner";
            inst fn AddSigner_X509Certificate_Il2CppString_AttributeTable_AttributeTable5(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, encryptionOID: __il::Gc<__il::Il2CppString>, digestOID: __il::Gc<__il::Il2CppString>, signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>, unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = "AddSigner";
            inst fn AddSigner_X509Certificate_Il2CppString_CmsAttributeTableGenerator_CmsAttributeTableGenerator9(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, encryptionOID: __il::Gc<__il::Il2CppString>, digestOID: __il::Gc<__il::Il2CppString>, signedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>) = "AddSigner";
            inst fn GenerateCounterSigners(signer: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>;
            inst fn Generate_CmsProcessable0(content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData> = "Generate";
            inst fn Generate_CmsProcessable__cordl_bool2(content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, encapsulate: bool) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData> = "Generate";
            inst fn Generate_Il2CppString_CmsProcessable__cordl_bool1(signedContentType: __il::Gc<__il::Il2CppString>, content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, encapsulate: bool) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData> = "Generate";
            ctor fn New_0();
            ctor fn New_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn doAddSigner(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, encryptionOID: __il::Gc<__il::Il2CppString>, digestOID: __il::Gc<__il::Il2CppString>, signedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsignedAttrGen: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, baseSignedTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>);
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsSignedDataGenerator+SignerInf")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsSignedDataGenerator/SignerInf", feature = "Org+BouncyCastle+Cms+CmsSignedDataGenerator+SignerInf")]
    class CmsSignedDataGenerator_SignerInf: __il::Il2CppObject {
        fields {
            pub outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedGenerator>,
            pub sigCalc: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>,
            pub signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>,
            pub digestOID: __il::Gc<__il::Il2CppString>,
            pub encOID: __il::Gc<__il::Il2CppString>,
            pub sAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>,
            pub unsAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>,
            pub baseSignedTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>,
        }
        methods {
            ctor fn New_AsymmetricKeyParameter_Il2CppString_Il2CppString_CmsAttributeTableGenerator_CmsAttributeTableGenerator_AttributeTable0(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedGenerator>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, digestOID: __il::Gc<__il::Il2CppString>, encOID: __il::Gc<__il::Il2CppString>, sAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, baseSignedTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>);
            ctor fn New_ISignatureFactory_CmsAttributeTableGenerator_CmsAttributeTableGenerator_AttributeTable1(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedGenerator>, sigCalc: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, sAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, baseSignedTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>);
            inst fn ToSignerInfo(contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerInfo>;
            inst fn _ctor_AsymmetricKeyParameter_Il2CppString_Il2CppString_CmsAttributeTableGenerator_CmsAttributeTableGenerator_AttributeTable0(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedGenerator>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, digestOID: __il::Gc<__il::Il2CppString>, encOID: __il::Gc<__il::Il2CppString>, sAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, baseSignedTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = ".ctor";
            inst fn _ctor_ISignatureFactory_CmsAttributeTableGenerator_CmsAttributeTableGenerator_AttributeTable1(outer: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedGenerator>, sigCalc: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>, signerIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, sAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, unsAttr: __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>, baseSignedTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = ".ctor";
            inst fn get_DigestAlgorithmID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_SignedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>;
            inst fn get_UnsignedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsAttributeTableGenerator>;
        }
    }
}
