use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TimeStampTokenGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TimeStampTokenGenerator", feature = "Org+BouncyCastle+Tsp+TimeStampTokenGenerator")]
    class TimeStampTokenGenerator: __il::Il2CppObject {
        fields {
            pub accuracySeconds: i32,
            pub accuracyMillis: i32,
            pub accuracyMicros: i32,
            pub ordering: bool,
            pub tsa: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub tsaPolicyOID: __il::Gc<__il::Il2CppString>,
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>,
            pub digestOID: __il::Gc<__il::Il2CppString>,
            pub signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>,
            pub unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>,
            pub x509Certs: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>,
            pub x509Crls: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>,
        }
        methods {
            inst fn Generate(request: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampRequest>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, genTime: crate::System::DateTime) -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampToken>;
            ctor fn New_AsymmetricKeyParameter_X509Certificate_Il2CppString_Il2CppString0(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOID: __il::Gc<__il::Il2CppString>, tsaPolicyOID: __il::Gc<__il::Il2CppString>);
            ctor fn New_AttributeTable_AttributeTable1(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOID: __il::Gc<__il::Il2CppString>, tsaPolicyOID: __il::Gc<__il::Il2CppString>, signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>, unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>);
            inst fn SetAccuracyMicros(accuracyMicros: i32);
            inst fn SetAccuracyMillis(accuracyMillis: i32);
            inst fn SetAccuracySeconds(accuracySeconds: i32);
            inst fn SetCertificates(certificates: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>);
            inst fn SetCrls(crls: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>);
            inst fn SetOrdering(ordering: bool);
            inst fn SetTsa(tsa: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            inst fn _ctor_AsymmetricKeyParameter_X509Certificate_Il2CppString_Il2CppString0(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOID: __il::Gc<__il::Il2CppString>, tsaPolicyOID: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_AttributeTable_AttributeTable1(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, digestOID: __il::Gc<__il::Il2CppString>, tsaPolicyOID: __il::Gc<__il::Il2CppString>, signedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>, unsignedAttr: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) = ".ctor";
        }
    }
}
