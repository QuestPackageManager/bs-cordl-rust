use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509V2AttributeCertificateGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509V2AttributeCertificateGenerator", feature = "Org+BouncyCastle+X509+X509V2AttributeCertificateGenerator")]
    class X509V2AttributeCertificateGenerator: __il::Il2CppObject {
        fields {
            pub extGenerator: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509ExtensionsGenerator>,
            pub acInfoGen: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::V2AttributeCertificateInfoGenerator>,
            pub sigOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub sigAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub signatureAlgorithm: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddAttribute(attribute: __il::Gc<crate::Org::BouncyCastle::X509::X509Attribute>);
            inst fn AddExtension_Asn1Encodable0(oid: __il::Gc<__il::Il2CppString>, critical: bool, extensionValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddExtension";
            inst fn AddExtension_Il2CppArray1(oid: __il::Gc<__il::Il2CppString>, critical: bool, extensionValue: __il::Gc<__il::Il2CppArray<u8>>) = "AddExtension";
            inst fn Generate_AsymmetricKeyParameter0(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate> = "Generate";
            inst fn Generate_AsymmetricKeyParameter_SecureRandom1(privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate> = "Generate";
            inst fn Generate_ISignatureFactory2(signatureCalculatorFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>) -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate> = "Generate";
            ctor fn New();
            inst fn Reset();
            inst fn SetHolder(holder: __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateHolder>);
            inst fn SetIssuer(issuer: __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateIssuer>);
            inst fn SetIssuerUniqueId(iui: __il::Gc<__il::Il2CppArray<bool>>);
            inst fn SetNotAfter(date: crate::System::DateTime);
            inst fn SetNotBefore(date: crate::System::DateTime);
            inst fn SetSerialNumber(serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn SetSignatureAlgorithm(signatureAlgorithm: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_SignatureAlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
