use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509V3CertificateGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509V3CertificateGenerator", feature = "Org+BouncyCastle+X509+X509V3CertificateGenerator")]
    class X509V3CertificateGenerator: __il::Il2CppObject {
        fields {
            pub extGenerator: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509ExtensionsGenerator>,
            pub tbsGen: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::V3TbsCertificateGenerator>,
            pub sigOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub sigAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub signatureAlgorithm: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddExtension_DerObjectIdentifier_Asn1Encodable1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, extensionValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddExtension";
            inst fn AddExtension_DerObjectIdentifier_Il2CppArray3(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, extensionValue: __il::Gc<__il::Il2CppArray<u8>>) = "AddExtension";
            inst fn AddExtension_Il2CppString_Asn1Encodable0(oid: __il::Gc<__il::Il2CppString>, critical: bool, extensionValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddExtension";
            inst fn AddExtension_Il2CppString_Il2CppArray2(oid: __il::Gc<__il::Il2CppString>, critical: bool, extensionValue: __il::Gc<__il::Il2CppArray<u8>>) = "AddExtension";
            inst fn CopyAndAddExtension_DerObjectIdentifier1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) = "CopyAndAddExtension";
            inst fn CopyAndAddExtension_Il2CppString0(oid: __il::Gc<__il::Il2CppString>, critical: bool, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) = "CopyAndAddExtension";
            inst fn GenerateJcaObject(tbsCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure>, sigAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signature: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>;
            inst fn Generate_AsymmetricKeyParameter0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate> = "Generate";
            inst fn Generate_AsymmetricKeyParameter_SecureRandom1(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate> = "Generate";
            inst fn Generate_ISignatureFactory2(signatureCalculatorFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate> = "Generate";
            ctor fn New();
            inst fn Reset();
            inst fn SetIssuerDN(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn SetIssuerUniqueID(uniqueID: __il::Gc<__il::Il2CppArray<bool>>);
            inst fn SetNotAfter(date: crate::System::DateTime);
            inst fn SetNotBefore(date: crate::System::DateTime);
            inst fn SetPublicKey(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn SetSerialNumber(serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn SetSignatureAlgorithm(signatureAlgorithm: __il::Gc<__il::Il2CppString>);
            inst fn SetSubjectDN(subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn SetSubjectUniqueID(uniqueID: __il::Gc<__il::Il2CppArray<bool>>);
            inst fn _ctor() = ".ctor";
            inst fn booleanToBitString(id: __il::Gc<__il::Il2CppArray<bool>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_SignatureAlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
