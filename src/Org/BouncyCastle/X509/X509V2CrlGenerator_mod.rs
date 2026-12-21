use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509V2CrlGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509V2CrlGenerator", feature = "Org+BouncyCastle+X509+X509V2CrlGenerator")]
    class X509V2CrlGenerator: __il::Il2CppObject {
        fields {
            pub extGenerator: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509ExtensionsGenerator>,
            pub tbsGen: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::V2TbsCertListGenerator>,
            pub sigOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub sigAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub signatureAlgorithm: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddCrl(other: __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>);
            inst fn AddCrlEntry_X509Extensions2(userCertificate: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, revocationDate: crate::System::DateTime, extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = "AddCrlEntry";
            inst fn AddCrlEntry_i32_0(userCertificate: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, revocationDate: crate::System::DateTime, reason: i32) = "AddCrlEntry";
            inst fn AddCrlEntry_i32_DateTime1(userCertificate: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, revocationDate: crate::System::DateTime, reason: i32, invalidityDate: crate::System::DateTime) = "AddCrlEntry";
            inst fn AddExtension_DerObjectIdentifier_Asn1Encodable1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, extensionValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddExtension";
            inst fn AddExtension_DerObjectIdentifier_Il2CppArray3(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, extensionValue: __il::Gc<__il::Il2CppArray<u8>>) = "AddExtension";
            inst fn AddExtension_Il2CppString_Asn1Encodable0(oid: __il::Gc<__il::Il2CppString>, critical: bool, extensionValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddExtension";
            inst fn AddExtension_Il2CppString_Il2CppArray2(oid: __il::Gc<__il::Il2CppString>, critical: bool, extensionValue: __il::Gc<__il::Il2CppArray<u8>>) = "AddExtension";
            inst fn GenerateCertList() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateList>;
            inst fn GenerateJcaObject(tbsCrl: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateList>, algId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signature: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>;
            inst fn Generate_AsymmetricKeyParameter0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl> = "Generate";
            inst fn Generate_AsymmetricKeyParameter_SecureRandom1(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl> = "Generate";
            inst fn Generate_ISignatureFactory2(signatureCalculatorFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>) -> __il::Gc<crate::Org::BouncyCastle::X509::X509Crl> = "Generate";
            ctor fn New();
            inst fn Reset();
            inst fn SetIssuerDN(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            inst fn SetNextUpdate(date: crate::System::DateTime);
            inst fn SetSignatureAlgorithm(signatureAlgorithm: __il::Gc<__il::Il2CppString>);
            inst fn SetThisUpdate(date: crate::System::DateTime);
            inst fn _ctor() = ".ctor";
            inst fn get_SignatureAlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
